use std::env;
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
                println!("{:?}", arg);
                ExitCode::SUCCESS
            }
        }
    }
}
