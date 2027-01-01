use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use crate::{cli::Opts, error::RecogError, error::Result};

/// # Errors
/// Returns I/O errors.
pub fn run(options: &Opts) -> Result<()> {
    if options.output.is_some() && options.files.len() > 1 {
        return Err(RecogError::InvalidOption(
            "-o/--output can only be used with a single input file or stdin".to_owned(),
        ));
    }

    let stdin_path = PathBuf::from("-");
    let paths =
        if options.files.is_empty() { std::slice::from_ref(&stdin_path) } else { &options.files };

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

    if options.output.is_some() && (paths.len() > 1 || file_paths.iter().any(|path| path.is_dir()))
    {
        return Err(RecogError::InvalidOption(
            "-o/--output can only be used with a single input file or stdin".to_owned(),
        ));
    }

    for path in paths {
        process_target(path).map_err(|error| RecogError::from_io_error(error, path.clone()))?;
    }

    Ok(())
}

fn process_target(target: &Path) -> std::io::Result<()> {
    if target.as_os_str() == "-" {
        let mut input = String::new();
        io::stdin().read_to_string(&mut input)?;
        io::stdout().write_all(&input.into_bytes())?;
    } else {
        let input = fs::read_to_string(target)?;
        io::stdout().write_all(&input.into_bytes())?;
    }
    Ok(())
}
