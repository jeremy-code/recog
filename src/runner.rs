use std::{
    fs,
    io::{self, Read, Write},
    path::PathBuf,
};

use crate::cli::Opts;

pub fn run(options: &Opts) -> std::io::Result<()> {
    let stdin_path = PathBuf::from("-");
    let paths = if options.files.is_empty() {
        std::slice::from_ref(&stdin_path)
    } else {
        &options.files[..]
    };

    for path in paths {
        if path.as_os_str() == "-" {
            let mut input = String::new();
            io::stdin().read_to_string(&mut input)?;
            io::stdout().write_all(&input.into_bytes())?;
        } else {
            let input = fs::read_to_string(path)?;
            io::stdout().write_all(&input.into_bytes())?;
        }
    }

    Ok(())
}
