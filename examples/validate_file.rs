use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use reviewers::{detect_format, parse_format, validate};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: validate_file <path> [format]");
        return ExitCode::from(2);
    };
    let explicit_format = args.next();
    let path = Path::new(&path);

    let format = match explicit_format.as_deref() {
        Some(name) => match parse_format(name) {
            Some(format) => Some(format),
            None => {
                eprintln!("unknown format: {name}");
                return ExitCode::from(2);
            }
        },
        None => detect_format(path),
    };
    let Some(format) = format else {
        eprintln!("could not detect format for {}", path.display());
        return ExitCode::from(2);
    };

    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("failed to read {}: {error}", path.display());
            return ExitCode::from(2);
        }
    };

    let errors = validate(format, &text);
    if errors.is_empty() {
        println!("{} ({}) is valid", path.display(), format.as_str());
        ExitCode::SUCCESS
    } else {
        for error in &errors {
            eprintln!("{}: {error}", path.display());
        }
        ExitCode::FAILURE
    }
}
