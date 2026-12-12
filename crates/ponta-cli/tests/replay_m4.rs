//! Independent ordered-output checks through the actual executable.
#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::{fs, path::PathBuf, process::Command};

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.0.join("fixture.json"));
        let _ = fs::remove_dir(&self.0);
    }
}

#[test]
fn replay_checks_boundary_order_and_raw_byte_expectations_before_reporting_success() {
    let dir = std::env::temp_dir().join(format!("ponta-m4-replay-{}", std::process::id()));
    // Tolerate a directory left behind by an earlier crashed run with the same
    // recycled PID; the fixture is rewritten below and removed by `Drop`.
    fs::create_dir_all(&dir).unwrap();
    let scratch = Scratch(dir);
    let path = scratch.0.join("fixture.json");
    let mut fixture: Value = json!({
        "schema_version": 2, "fixture": "telex",
        "cases": [{
            "id": "SYNTHETIC_M4_ORDER", "mode": "Vietnamese", "input_method": "telex",
            "options": {
                "validation": "FreeMarking", "tone_policy": "first_on_open_oa_oe_uy",
                "output_normalization": "nfc"
            },
            "events": [
                {"kind":"text", "text":"a"}, {"kind":"text", "text":"s"},
                {"kind":"text", "text":"👩‍🔬"},
                {"kind":"text", "text":"e\u{301}"},
                {"kind":"control", "control":"restore_raw"}
            ],
            "expected_steps": [
                {"revision":1, "composition":"a", "commit":null, "consumed":true, "raw":"a"},
                {"revision":2, "composition":"á", "commit":null, "consumed":true, "raw":"as"},
                {"revision":3, "composition":"", "commit":"á", "consumed":false, "raw":""},
                {"revision":4, "composition":"é", "commit":null, "consumed":true, "raw":"e\u{301}"},
                {"revision":5, "composition":"", "commit":"e\u{301}", "consumed":true, "raw":""}
            ],
            "expected_final": {"preedit":"", "delivered":[
                {"kind":"commit", "text":"á"}, {"kind":"pass", "text":"👩‍🔬"},
                {"kind":"commit", "text":"e\u{301}"}
            ]}
        }]
    });
    let run = |fixture: &Value| {
        fs::write(&path, fixture.to_string()).unwrap();
        Command::new(env!("CARGO_BIN_EXE_ponta-cli"))
            .args(["replay", "--fixture"])
            .arg(&path)
            .output()
            .unwrap()
    };
    let first = run(&fixture);
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let second = run(&fixture);
    assert_eq!(second.status.code(), Some(0));
    assert_eq!(first.stdout, b"Passed 1 cases (5 events).\n");
    assert_eq!(first.stdout, second.stdout);
    assert!(first.stderr.is_empty() && second.stderr.is_empty());
    let mut wrong_raw = fixture.clone();
    wrong_raw["cases"][0]["expected_steps"][3]["raw"] = "é".into();
    fixture["cases"][0]["expected_final"]["delivered"]
        .as_array_mut()
        .unwrap()
        .swap(0, 1);
    for (input, reason) in [
        (wrong_raw, "success expectation mismatch"),
        (fixture, "ordered commit mismatch"),
    ] {
        let output = run(&input);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let diagnostic = String::from_utf8(output.stderr).unwrap();
        assert!(diagnostic.contains(reason), "{diagnostic}");
        assert!(!diagnostic.contains("SYNTHETIC_M4_ORDER"));
        assert!(!diagnostic.contains("👩‍🔬"));
    }
}

#[test]
fn replay_rejects_invalid_json_and_schema_without_echoing_fixture_bytes() {
    let dir = std::env::temp_dir().join(format!("ponta-m4-invalid-json-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let scratch = Scratch(dir);
    let path = scratch.0.join("fixture.json");
    let unknown_format = json!({"schema_version": 99, "fixture": "SYNTHETIC_JSON", "cases": []});
    let invalid_json = "invalid fixture JSON or fields";
    let cases: [(&[u8], &str); 5] = [
        (b"{\"fixture\":\"SYNTHETIC_JSON\",", invalid_json),
        (
            br#"{"schema_version":"2","fixture":"SYNTHETIC_JSON","cases":[]}"#,
            invalid_json,
        ),
        (
            br#"{"schema_version":2,"fixture":"SYNTHETIC_JSON","cases":{}}"#,
            invalid_json,
        ),
        (
            br#"{"schema_version":2,"fixture":"telex","cases":[]} trailing"#,
            invalid_json,
        ),
        (b"SYNTHETIC_JSON\xff", "could not read UTF-8 fixture"),
    ];
    let serialized = serde_json::to_vec(&unknown_format).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&serialized).unwrap(),
        unknown_format
    );
    for (input, diagnostic) in cases
        .into_iter()
        .chain([(serialized.as_slice(), "unsupported fixture format")])
    {
        fs::write(&path, input).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_ponta-cli"))
            .args(["replay", "--fixture"])
            .arg(&path)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert_eq!(output.stderr, format!("Error: {diagnostic}.\n").as_bytes());
    }
}
