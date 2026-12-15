//! Tests of the command line program

use std::fs::{self, File};
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

const QRCODE : &str = "tests/qrcode.png";

/// Command with English messages
fn command(args : &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_pngtotxt"));
    command.args(args).env("LC_ALL", "en_US.UTF-8").stdin(Stdio::null());
    command
}

fn run(args : &[&str]) -> Output {
    command(args).output().unwrap()
}

/// Expected text for QRCODE
fn qrcode_text() -> String {
    fs::read_to_string("tests/qrcode.txt").unwrap().replace("\r\n", "\n")
}

/// Path of a temporary file with given content
fn temp_file(name : &str, content : &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, content).unwrap();
    path
}

#[test]
fn output_replaces_existing_content() {
    let path = temp_file("replace.txt", &"old content\n".repeat(1000));
    assert!(run(&["-o", path.to_str().unwrap(), QRCODE]).status.success());
    assert_eq!(fs::read_to_string(path).unwrap(), qrcode_text());
}

#[test]
fn append_keeps_existing_content() {
    let path = temp_file("append.txt", "old content\n");
    assert!(run(&["-a", "-o", path.to_str().unwrap(), QRCODE]).status.success());
    assert_eq!(fs::read_to_string(path).unwrap(), format!("old content\n{}", qrcode_text()));
}

#[test]
fn invalid_image_keeps_output_file() {
    let path = temp_file("keep.txt", "old content\n");
    assert_eq!(run(&["-o", path.to_str().unwrap(), "Cargo.toml"]).status.code(), Some(1));
    assert_eq!(fs::read_to_string(path).unwrap(), "old content\n");
}

#[test]
fn threshold_option() {
    let output = run(&["--threshold", "100", QRCODE]);
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), qrcode_text());
}

#[test]
fn invalid_arguments() {
    for (args, message) in [([].as_slice(),                  "Missing input file"),
                            (["--unknown"].as_slice(),       "Unknown option '--unknown'"),
                            ([QRCODE, "-o"].as_slice(),      "Missing value for option '--output'"),
                            ([QRCODE, "x"].as_slice(),       "Not a supported content type 'tests/qrcode.png'"),
                            (["image/png", QRCODE, "x"].as_slice(), "Unexpected argument 'x'"),
                            (["-t", "300", QRCODE].as_slice(), "Not a valid threshold"),
                            (["-w", "0", QRCODE].as_slice(), "Not a valid width")] {
        let output = run(args);
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(2), "Arguments {args:?}");
        assert!(output.stdout.is_empty());
        assert_eq!(stderr.lines().last(), Some(message));
    }
}

#[test]
fn help_and_version_on_stdout() {
    for (arg, text) in [("--help", "Usage"), ("--version", env!("CARGO_PKG_VERSION"))] {
        let output = run(&[arg]);
        assert!(output.status.success());
        assert!(String::from_utf8(output.stdout).unwrap().contains(text));
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn read_from_stdin() {
    for arg in ["-", "stdin"] {
        let output = command(&[arg]).stdin(File::open(QRCODE).unwrap()).output().unwrap();
        assert!(output.status.success(), "Argument '{arg}'");
        assert_eq!(String::from_utf8(output.stdout).unwrap(), qrcode_text());
    }
}

// On other platforms the locale is not taken from the environment
#[cfg(target_os = "linux")]
#[test]
fn localized_help() {
    for (locale, text) in [("en_US.UTF-8", "Usage"), ("de_DE.UTF-8", "Verwendung"), ("uk_UA.UTF-8", "Спосіб застосування")] {
        let output = command(&["--help"]).env("LC_ALL", locale).output().unwrap();
        assert!(String::from_utf8(output.stdout).unwrap().contains(text), "Locale {locale}");
    }
}
