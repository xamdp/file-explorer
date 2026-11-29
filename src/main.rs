use std::{env, process::ExitCode};

fn main() -> std::process::ExitCode {
    let arguments = env::args_os();
    let argument = arguments.skip(1).next();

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
