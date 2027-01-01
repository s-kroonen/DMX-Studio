//! The output process refuses to start with a wrong command line or a taken port or file.

#![cfg(test)]

mod common;

use std::ffi::OsString;
use std::time::Duration;

use common::*;
use output_process::args::{Args, ArgsError};

fn parse(arguments: &[&str]) -> Result<Args, ArgsError> {
    Args::parse(arguments.iter().map(OsString::from))
}

#[test]
fn arguments_are_checked() {
    let args = parse(&["--simulator", "x"]).unwrap();
    assert_eq!((args.port, args.slow_frames), (link::DEFAULT_PORT, None));
    let args = parse(&["--port", "1024", "--simulator", "x"]).unwrap();
    assert_eq!(args.port, 1_024);
    for port in ["0", "80", "1023", "65536", "-1", "", "x"] {
        let result = parse(&["--port", port, "--simulator", "x"]);
        assert!(matches!(result, Err(ArgsError::Wrong { .. })), "{port}");
    }
    let slow = parse(&["--simulator", "x", "--slow-frames", "8:30"]).unwrap();
    assert_eq!(slow.slow_frames, Some((8, Duration::from_millis(30))));
    for slow in ["", "8", "8:", ":30", "8:1001", "x:1"] {
        let result = parse(&["--simulator", "x", "--slow-frames", slow]);
        assert!(matches!(result, Err(ArgsError::Wrong { .. })), "{slow}");
    }
    assert_eq!(parse(&[]), Err(ArgsError::NoSimulator));
    assert_eq!(parse(&["--port"]), Err(ArgsError::NoValue("--port")));
    let unknown = Err(ArgsError::Unknown("--serial".into()));
    assert_eq!(parse(&["--serial", "COM3"]), unknown);
}

/// The error of a start that must fail.
fn error_of(folder: &std::path::Path, arguments: &[&str]) -> String {
    let result = command(folder, arguments).output().unwrap();
    assert!(!result.status.success(), "{arguments:?}");
    String::from_utf8(result.stderr).unwrap()
}

#[test]
fn a_taken_port_is_named_and_the_running_secret_stays() {
    let output = OutputProcess::start();
    let place = output.secret_folder().join(link::FILE_NAME);
    let secret = std::fs::read(&place).unwrap();
    let folder = output.secret_folder().parent().unwrap().to_owned();
    let port = output.port.to_string();
    let records = folder.join("second.txt");
    let records = records.to_str().unwrap();
    let error = error_of(&folder, &["--port", &port, "--simulator", records]);
    assert!(error.contains(&port), "{error}");
    assert_eq!(std::fs::read(&place).unwrap(), secret);
}

#[test]
fn a_missing_argument_and_an_existing_records_file_are_refused() {
    let folder = new_folder();
    assert!(error_of(&folder, &[]).contains("--simulator is missing"));
    let port = free_port().to_string();
    let records = folder.join("records.txt");
    std::fs::write(&records, "mine").unwrap();
    let path = records.to_str().unwrap();
    let error = error_of(&folder, &["--port", &port, "--simulator", path]);
    assert!(error.contains("records.txt"), "{error}");
    assert_eq!(std::fs::read_to_string(&records).unwrap(), "mine");
}

#[cfg(unix)]
#[test]
fn safety_wide_secret_folder_stops_the_start() {
    use std::os::unix::fs::PermissionsExt;
    let folder = new_folder();
    let secret = folder.join("dmx-studio");
    std::fs::create_dir(&secret).unwrap();
    std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o755)).unwrap();
    let port = free_port().to_string();
    let records = folder.join("records.txt");
    let path = records.to_str().unwrap();
    let error = error_of(&folder, &["--port", &port, "--simulator", path]);
    assert!(error.contains("open to others"), "{error}");
}
