use std::env;
use std::fs::{canonicalize, metadata};
use std::path::Path;
use std::process::ExitCode;

fn format_path(path: &Path) -> String {
    // let path = Path::new(&path); // i need to fix what does this really accept, I can't pass the arg
    // in line 69
    if let Some(path_str) = path.to_str()
        && !path_str.chars().any(char::is_control)
    {
        format!("{}", path.display())
    } else {
        format!("{:?}", path)
    }
}

fn main() -> std::process::ExitCode {
    let arguments = env::args_os();
    let mut operands = arguments.skip(1);
    let argument = operands.next();

    match operands.next() {
        // the second or extra argument
        Some(_) => {
            eprintln!("Usage: file-explorer [directory]");
            return ExitCode::FAILURE;
        }
        None => {} // this confuses me, so if do nothing, continue on next existing match below
    }

    match argument {
        None => {
            let path = env::current_dir();
            match path {
                Ok(dir) => {
                    println!("{}", format_path(&dir));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Some(arg) => {
            if arg.is_empty() {
                eprintln!("Empty string is supplied");
                ExitCode::FAILURE
            } else {
                let meta = metadata(&arg);
                match meta {
                    // as for found entry, it metadata is available, it checks if its a dir, if not
                    // it prints usage
                    Ok(entry) => {
                        if entry.is_dir() {
                            match canonicalize(&arg) {
                                Ok(dir) => {
                                    // {:?} is debug formatting, while .display() print paths w/o ""
                                    println!("{}", format_path(&dir));
                                    ExitCode::SUCCESS
                                }
                                Err(e) => {
                                    eprintln!("{e}");
                                    ExitCode::FAILURE
                                }
                            }
                        } else {
                            eprintln!("{} is not a directory.", format_path(Path::new(&arg)));
                            ExitCode::FAILURE
                        }
                    }
                    // so basically, if I pass a broken or not existing dir, this runs
                    Err(e) => {
                        eprintln!("Cannot start in {}: {e}", format_path(Path::new(&arg)));
                        ExitCode::FAILURE
                    }
                }
            }
        }
    }
}
