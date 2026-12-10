#![forbid(unsafe_code)]

use std::{
    fs,
    path::Path,
    process::{self, Command, Output},
};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ponta-cli"))
        .args(args)
        .output()
        .expect("start CLI")
}

#[test]
fn convert_uses_core_and_delivers_each_boundary_once() {
    for (method, text, expected) in [
        ("telex", "tieengs Vieetj", "tiếng Việt"),
        ("vni", "tie6ng1", "tiếng"),
        ("telex", "as,🧑‍💻\r\nA\u{0301} Ж", "á,🧑‍💻\r\nÁ Ж"),
        ("vni", "", ""),
    ] {
        let output = run(&["convert", "--method", method, text]);
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(output.stdout, expected.as_bytes());
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn replay_runs_baseline_and_m3_fixtures() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/golden");
    for (name, expected) in [
        ("m0_contract.json", "Passed 41 cases (233 events).\n"),
        ("telex.json", "Passed 36 cases (148 events).\n"),
        ("engine_errors.json", "Passed 7 cases (23 events).\n"),
    ] {
        let path = root.join(name);
        let output = run(&["replay", "--fixture", path.to_str().unwrap()]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        assert_eq!(output.stdout, expected.as_bytes(), "{name}");
    }
}

#[test]
fn replay_rejects_syntax_errors_and_actual_expectation_mismatches() {
    let directory = std::env::temp_dir().join(format!("ponta-cli-replay-test-{}", process::id()));
    fs::create_dir(&directory).expect("create test fixture directory");
    let path = directory.join("fixture.json");
    let baseline = include_str!("../../../tests/fixtures/golden/m0_contract.json");
    let mismatch = baseline.replacen(
        "\"composition\": \"t\"",
        "\"composition\": \"SYNTHETIC_EXPECTATION\"",
        1,
    );
    assert_ne!(baseline, mismatch);
    let original: serde_json::Value = serde_json::from_str(baseline).unwrap();
    let mut duplicate = original.clone();
    duplicate["cases"][1]["id"] = duplicate["cases"][0]["id"].clone();
    let mut unknown_field = original.clone();
    unknown_field["cases"][0]["events"][0]["SYNTHETIC_FIELD"] = true.into();
    let mut v1_null_raw = original.clone();
    v1_null_raw["cases"][0]["expected_steps"][0]["raw"] = serde_json::Value::Null;
    let mut partial = original;
    partial["cases"][0]["expected_steps"]
        .as_array_mut()
        .unwrap()
        .pop();
    let outputs: Vec<_> = [
        ("{\"SYNTHETIC_PAYLOAD\":".into(), "invalid fixture JSON"),
        (mismatch, "success expectation mismatch"),
        (duplicate.to_string(), "empty or duplicate case ID"),
        (unknown_field.to_string(), "invalid fixture JSON"),
        (v1_null_raw.to_string(), "invalid fixture JSON"),
        (partial.to_string(), "mismatched event expectations"),
    ]
    .into_iter()
    .map(|(fixture, expected_error)| {
        fs::write(&path, fixture).expect("write synthetic fixture");
        (
            run(&["replay", "--fixture", path.to_str().unwrap()]),
            expected_error,
        )
    })
    .collect();
    fs::remove_file(&path).expect("remove synthetic fixture");
    fs::remove_dir(&directory).expect("remove test fixture directory");
    for (output, expected_error) in outputs {
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains(expected_error));
        assert!(!error.contains("SYNTHETIC_"));
    }
}

#[test]
fn replay_failures_are_nonzero_and_diagnostics_do_not_echo_payloads() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
    for name in ["golden/nonexistent-fixture.json", "unicode/glyphs.json"] {
        let path = root.join(name);
        let output = run(&["replay", "--fixture", path.to_str().unwrap()]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&output.stderr).contains(path.to_str().unwrap()));
    }
}
