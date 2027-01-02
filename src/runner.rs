use std::{
    collections::HashSet,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use ignore::WalkBuilder;

use crate::{
    error::{RecogError, Result},
    options::RecogOptions,
};

/// # Errors
/// Returns I/O errors.
pub fn run(options: &RecogOptions) -> Result<()> {
    let stdin_path = PathBuf::from("-");
    let paths =
        if options.files.is_empty() { std::slice::from_ref(&stdin_path) } else { &options.files };

    let has_stdin = paths.iter().any(|path: &PathBuf| path.as_os_str() == "-");

    let file_paths = paths
        .iter()
        .map(PathBuf::as_path)
        .filter(|path| path.as_os_str() != "-")
        .collect::<Vec<_>>();

    for &path in &file_paths {
        if !path.exists() {
            return Err(RecogError::from_io_error(
                io::Error::new(io::ErrorKind::NotFound, "path not found"),
                path.to_path_buf(),
            ));
        }
    }

    if options.output.is_some() {
        if paths.len() > 1 {
            return Err(RecogError::InvalidOption(
                "-o/--output can only be used with a single input file or stdin".to_owned(),
            ));
        }
        if file_paths.iter().any(|path| path.is_dir()) {
            return Err(RecogError::InvalidOption(
                "-o/--output cannot be used with directory inputs".to_owned(),
            ));
        }
    }
    let targets = has_stdin
        .then_some(Ok(InputTarget::Stdin))
        .into_iter()
        .chain(walk_files(&file_paths, options));

    for target in targets {
        process_target(&target?, options)?;
    }

    Ok(())
}

#[derive(Debug)]
enum InputTarget {
    Stdin,
    File { path: PathBuf, from_dir: bool },
}

fn walk_files<'a>(
    paths: &'a [&'a Path],
    options: &'a RecogOptions,
) -> impl Iterator<Item = Result<InputTarget>> + Send + 'a {
    // Only deduplicate when multiple paths are passed; a single non-symlink walk is unique.
    let mut seen = (paths.len() > 1).then(HashSet::new);
    let walk = paths.split_first().map(|(&first, rest)| {
        let mut builder = WalkBuilder::new(first);
        for &path in rest {
            builder.add(path);
        }
        builder
            .hidden(!options.hidden)
            .ignore(!options.no_ignore)
            .git_ignore(!options.no_ignore)
            .git_global(!options.no_ignore)
            .git_exclude(!options.no_ignore)
            // In case `no_ignore` is true
            .filter_entry(|entry| entry.file_name() != ".git");
        builder.build()
    });

    walk.into_iter().flatten().filter_map(move |entry| {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                return Some(Err(RecogError::from_io_error(
                    io::Error::other(err),
                    PathBuf::from("."),
                )));
            }
        };
        if !entry.file_type().is_some_and(|file_type| file_type.is_file()) {
            return None;
        }
        let path = entry.into_path();

        if let Some(ref mut seen) = seen
            && !seen.insert(std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone()))
        {
            return None;
        }
        let from_dir = !paths.iter().any(|&p| p == path);
        Some(Ok(InputTarget::File { path, from_dir }))
    })
}

fn read_target(target: &InputTarget) -> Result<Option<String>> {
    match target {
        InputTarget::Stdin => {
            let mut buf = String::new();
            io::stdin()
                .read_to_string(&mut buf)
                .map_err(|source| RecogError::from_io_error(source, PathBuf::from("<stdin>")))?;
            Ok(Some(buf))
        }
        InputTarget::File { path, from_dir } => {
            let bytes = std::fs::read(path)
                .map_err(|source| RecogError::from_io_error(source, path.clone()))?;
            match String::from_utf8(bytes) {
                Ok(text) => Ok(Some(text)),
                Err(_) if *from_dir => Ok(None), // File in directory couldn't be read; ignore.
                Err(err) => Err(RecogError::from_io_error(
                    io::Error::new(io::ErrorKind::InvalidData, err),
                    path.clone(),
                )),
            }
        }
    }
}

/// Process [`InputTarget`] as a recog input target.
fn process_target(target: &InputTarget, options: &RecogOptions) -> Result<()> {
    let Some(input) = read_target(target)? else {
        // File in directory failed to be read, ignore.
        return Ok(());
    };
    write_output(options.output.as_deref(), &input)?;

    Ok(())
}

/// Write `content` to `output_path`, or stdout if `None`.
fn write_output(path: Option<&Path>, content: &str) -> Result<()> {
    match path {
        Some(path) => write_atomic(path, content)
            .map_err(|source| RecogError::from_io_error(source, path.to_path_buf())),
        None => io::stdout()
            .write_all(content.as_bytes())
            .map_err(|source| RecogError::from_io_error(source, PathBuf::from("<stdout>"))),
    }
}

/// Write `content` to `path`, preserving file permissions.
fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    let parent =
        path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let prev_permissions = std::fs::metadata(path).ok().map(|meta| meta.permissions());
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    if let Some(permissions) = prev_permissions {
        tmp.as_file().set_permissions(permissions)?;
    }
    tmp.write_all(content.as_bytes())?;
    tmp.persist(path).map_err(|err| err.error)?;
    Ok(())
}
