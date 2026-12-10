#![forbid(unsafe_code)]

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ponta-cli"))
        .args(args)
        .output()
        .expect("start the CLI under test")
}

#[test]
fn renders_only_supported_clusters_without_adding_a_newline() {
    for (form, input, expected) in [
        (
            "nfc",
            "A\u{0323}\u{0302} n\u{0303} Đ 🧑‍💻\r\n",
            "Ậ n\u{0303} Đ 🧑‍💻\r\n",
        ),
        (
            "nfd",
            "Ậ n\u{0303} Đ 🧑‍💻",
            "A\u{0323}\u{0302} n\u{0303} Đ 🧑‍💻",
        ),
        ("nfc", "", ""),
        ("nfc", "--help", "--help"),
    ] {
        let output = run(&["unicode", form, input]);
        assert!(output.status.success());
        assert_eq!(output.stdout, expected.as_bytes());
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn rejects_missing_extra_and_unknown_arguments_without_echoing_input() {
    for args in [
        &[][..],
        &["unicode", "nfc"][..],
        &["convert", "nfc", "SYNTHETIC_INPUT"],
        &["unicode", "nfkc", "SYNTHETIC_INPUT"],
        &["unicode", "nfd", "SYNTHETIC_INPUT", "extra"],
    ] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8(output.stderr).expect("UTF-8 diagnostics");
        assert!(stderr.contains("Usage:"));
        assert!(!stderr.contains("SYNTHETIC_INPUT"));
    }
}

#[cfg(unix)]
#[test]
fn rejects_non_utf8_text_without_panicking() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let output = Command::new(env!("CARGO_BIN_EXE_ponta-cli"))
        .args(["unicode", "nfc"])
        .arg(OsStr::from_bytes(b"\xff"))
        .output()
        .expect("start the CLI under test");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, b"Error: text must be valid UTF-8.\n");
}

#[test]
fn help_describes_supported_commands() {
    let output = run(&["--help"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let help = String::from_utf8(output.stdout).unwrap();
    for command in [
        "unicode <nfc|nfd> <text>",
        "convert --method <telex|vni> <text>",
        "replay --fixture <path>",
    ] {
        assert!(help.contains(command), "missing {command}");
    }
}
