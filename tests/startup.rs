use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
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
    let missing = "missing file";
    let output = Command::new(env!("CARGO_BIN_EXE_file-explorer"))
        .current_dir(&fixture) // sets the current dir, which is /tmp/file-explorer-test-0
        .arg(missing)
        .output()?;

    fs::remove_dir(&fixture)?;

    let stderr = String::from_utf8_lossy(&output.stderr);
    dbg!(format!("{}", String::from_utf8_lossy(&output.stderr)));
    dbg!(format!("{}", String::from_utf8_lossy(&output.stdout)));
    assert!(!output.status.success()); // assert that it is not successful, if not then Ok
    assert!(output.stdout.is_empty()); // stdout should be empty
    assert!(stderr.contains(missing), "unexpeced stderr: {stderr}");
    Ok(())
}

#[test]
fn missing_non_utf8_starting_directory() -> std::io::Result<()> {
    let tmp = std::env::temp_dir();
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
        .current_dir(&fixture)
        .arg(OsStr::from_bytes(b"dir_\xff_name")) // actually i set the non-utf8 arg here, it seems i need to call
        .output()?;

    fs::remove_dir(&fixture)?;

    let stderr = String::from_utf8_lossy(&output.stderr);
    // dbg!(format!("{}", String::from_utf8_lossy(&output.stderr)));
    dbg!(format!("{}", String::from_utf8_lossy(&output.stdout)));
    assert!(!output.status.success()); // checks that the file-explorer should fail
    assert!(output.stdout.is_empty());
    assert!(
        stderr.contains(r"dir_\xFF_name"),
        "unexpected stderr: {stderr}"
    );
    Ok(())
}

#[test]
fn existing_non_utf8_starting_directory() -> std::io::Result<()> {
    let tmp = std::env::temp_dir();
    let mut number = 0;
    let fixture = loop {
        let candidate = tmp.join(format!("file-explorer-test-{number}"));

        match fs::create_dir(&candidate) {
            Ok(()) => break candidate,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                number += 1;
            }
            Err(e) => return Err(e),
        };
    };

    let name = OsStr::from_bytes(b"dir_\xff_name");
    let child = fixture.join(name);

    fs::create_dir(&child)?;

    let output = Command::new(env!("CARGO_BIN_EXE_file-explorer"))
        .current_dir(&fixture)
        .arg(name)
        .output()?;

    let expected = format!("{:?}\n", child.canonicalize()?);
    fs::remove_dir(child)?;
    fs::remove_dir(fixture)?;

    assert!(output.status.success());
    assert_eq!(output.stdout.as_slice(), expected.as_bytes());
    assert!(output.stderr.is_empty());

    dbg!(format!("{}", String::from_utf8_lossy(&output.stdout)));
    dbg!(format!("{}", String::from_utf8_lossy(&output.stderr)));

    Ok(())
}

#[test]
fn zero_argument() -> std::io::Result<()> {
    let tmp = std::env::temp_dir();
    let output = Command::new(env!("CARGO_BIN_EXE_file-explorer"))
        .current_dir(&tmp)
        .output()?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let working_dir = tmp.canonicalize()?;
    let expected = format!("{}\n", working_dir.display());
    assert!(output.status.success());
    assert_eq!(output.stdout.as_slice(), expected.as_bytes());
    assert!(output.stderr.is_empty());
    dbg!(stdout);

    Ok(())
}

// remaning tests: absolute path, name with spaces, and a symlink, regular file, dangling symlink,
// and empty argument "", and two arguments should report diagnostic
