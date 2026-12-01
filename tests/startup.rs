use std::fs;
use std::process::Command;

#[test]
fn missing_starting_path_reports_failure() -> std::io::Result<()> {
    let tmp = std::env::temp_dir();
    // let fixture = tmp.join("somedirs");
    let mut number = 0;
    let fixture = loop {
        let candidate = tmp.join(format!("file-explorer-test-{number}"));

        match fs::create_dir(&candidate) {
            Ok(()) => break candidate,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                number += 1;
            }
            Err(e) => return Err(e),
        }
    };
    let output = Command::new(env!("CARGO_BIN_EXE_file-explorer"))
        .current_dir(&fixture) // sets the current dir, which is /tmp/file-explorer-test-0
        .arg("missing file")
        .output()?;

    fs::remove_dir(&fixture)?;

    println!("{:?}", output);
    assert!(!output.status.success()); // assert that it is not successful, if not then Ok
    Ok(())
}
