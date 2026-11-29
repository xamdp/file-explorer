use std::env;
use std::fs::{canonicalize, metadata};
use std::process::ExitCode;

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
                    println!("{}", dir.display());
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
                                    if let Some(dir_str) = dir.to_str()
                                        && !dir_str.chars().any(char::is_control)
                                    {
                                        println!("{}", dir.display());
                                        ExitCode::SUCCESS
                                    } else {
                                        println!("{:?}", dir);
                                        ExitCode::SUCCESS
                                    }
                                }
                                Err(e) => {
                                    eprintln!("{e}");
                                    ExitCode::FAILURE
                                }
                            }
                        } else {
                            eprintln!("{} is not a directory.", arg.display());
                            ExitCode::FAILURE
                        }
                    }
                    // so basically, if I pass a broken or not existing dir, this runs
                    Err(e) => {
                        eprintln!("Cannot start in {:?}: {e}", arg);
                        ExitCode::FAILURE
                    }
                }
            }
        }
    }
}
