use std::env;

fn main() {
    let arguments = env::args_os();
    let argument = arguments.skip(1).next();

    match argument {
        None => {
            let path = env::current_dir();
            match path {
                Ok(dir) => println!("{}", dir.display()),
                Err(_) => {}
            }
        }
        Some(arg) => {
            if arg.is_empty() {
                println!("Empty string is supplied");
            } else {
                println!("{:?}", arg);
            }
        }
    }
}
