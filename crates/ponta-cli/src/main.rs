#![forbid(unsafe_code)]

use std::{env, io, io::Write, process::ExitCode};

use ponta_core::unicode::{Normalization, normalize_vietnamese};

const USAGE: &str = "Usage: ponta-cli unicode <nfc|nfd> <text>\n\
    Normalize recognized Vietnamese glyphs only. Other text is unchanged.\n";

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if matches!(args.as_slice(), [flag] if flag == "--help" || flag == "-h") {
        return write_output(USAGE);
    }
    let [command, form, text] = args.as_slice() else {
        return usage_error();
    };
    if command != "unicode" {
        return usage_error();
    }
    let form = match form.to_str() {
        Some("nfc") => Normalization::Nfc,
        Some("nfd") => Normalization::Nfd,
        _ => return usage_error(),
    };
    let Some(text) = text.to_str() else {
        eprintln!("Error: text must be valid UTF-8.");
        return ExitCode::from(2);
    };
    write_output(&normalize_vietnamese(text, form))
}

fn usage_error() -> ExitCode {
    eprint!("{USAGE}");
    ExitCode::from(2)
}

fn write_output(text: &str) -> ExitCode {
    let mut stdout = io::stdout().lock();
    if stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
        .is_err()
    {
        eprintln!("Error: could not write output.");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
