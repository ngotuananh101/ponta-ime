#![forbid(unsafe_code)]

mod replay;

use std::{env, ffi::OsStr, fs, io, io::Write, process::ExitCode};

use ponta_core::{
    CoreError, Decision, Engine, Event, InputMethod, Options,
    unicode::{Normalization, normalize_vietnamese},
};
use unicode_segmentation::UnicodeSegmentation;

const USAGE: &str = "Usage: ponta-cli unicode <nfc|nfd> <text>\n\
    \x20      ponta-cli convert --method <telex|vni> <text>\n\
    \x20      ponta-cli replay --fixture <path>\n";

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--help" || flag == "-h" => write_output(USAGE),
        [command, form, text] if command == "unicode" => {
            let form = match form.to_str() {
                Some("nfc") => Normalization::Nfc,
                Some("nfd") => Normalization::Nfd,
                _ => return usage_error(),
            };
            with_text(text, |text| write_output(&normalize_vietnamese(text, form)))
        }
        [command, flag, method, text] if command == "convert" && flag == "--method" => {
            let method = match method.to_str() {
                Some("telex") => InputMethod::Telex,
                Some("vni") => InputMethod::Vni,
                _ => return usage_error(),
            };
            with_text(text, |text| match convert(method, text) {
                Ok(output) => write_output(&output),
                Err(error) => {
                    eprintln!("Error: {error}.");
                    ExitCode::FAILURE
                }
            })
        }
        [command, flag, path] if command == "replay" && flag == "--fixture" => {
            let Ok(input) = fs::read_to_string(path) else {
                eprintln!("Error: could not read UTF-8 fixture.");
                return ExitCode::FAILURE;
            };
            match replay::run(&input) {
                Ok(report) => write_output(&format!(
                    "Passed {} cases ({} events).\n",
                    report.cases, report.events
                )),
                Err(error) => {
                    eprintln!("Error: {error}.");
                    ExitCode::FAILURE
                }
            }
        }
        _ => usage_error(),
    }
}

fn with_text(text: &OsStr, action: impl FnOnce(&str) -> ExitCode) -> ExitCode {
    if let Some(text) = text.to_str() {
        action(text)
    } else {
        eprintln!("Error: text must be valid UTF-8.");
        ExitCode::from(2)
    }
}

fn convert(input_method: InputMethod, text: &str) -> Result<String, CoreError> {
    let mut engine = Engine::new(Options {
        input_method,
        ..Options::default()
    });
    let mut output = String::with_capacity(text.len());
    for cluster in text.graphemes(true) {
        let transition = engine.handle(Event::Text(cluster))?;
        if let Some(committed) = transition.committed {
            output.push_str(&committed);
        }
        if transition.decision == Decision::PassThrough {
            output.push_str(cluster);
        }
    }
    if let Some(committed) = engine.handle(Event::Commit)?.committed {
        output.push_str(&committed);
    }
    Ok(output)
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
