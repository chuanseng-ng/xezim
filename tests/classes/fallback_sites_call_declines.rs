//! IEEE 1800-2023 §13.5.2, §8.25, §13.4.1: `XEZIM_FALLBACK_SITES=1` names a
//! class method the compiled-method tier hands back to the interpreter on
//! each call, once per method and reason. A `ref` formal whose actual a
//! copy-in/copy-out body could tell from a true alias, and a type-parameter
//! result bound to a type with no width, used to leave no trace at all.

use std::path::Path;
use std::process::Command;

#[test]
fn fallback_sites_names_call_declines_once() {
    let test_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/classes/fallback_sites_call_declines.sv");
    let output = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .env("XEZIM_FALLBACK_SITES", "1")
        .arg("--no-cache")
        .arg(test_file.to_str().unwrap())
        .output()
        .expect("Failed to execute xezim");
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(combined.contains("TAG_PASS"), "no TAG_PASS:\n{combined}");
    for line in [
        "[FALLBACK] call-decline reason=ref-alias-inexact scope=cbs.get_first",
        "[FALLBACK] call-decline reason=type-param-result-unsized scope=box.get",
    ] {
        assert_eq!(
            combined.matches(line).count(),
            1,
            "expected `{line}` exactly once:\n{combined}"
        );
    }
}

#[test]
fn fallback_sites_call_declines_are_silent_by_default() {
    let test_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/classes/fallback_sites_call_declines.sv");
    let output = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .env_remove("XEZIM_FALLBACK_SITES")
        .arg("--no-cache")
        .arg(test_file.to_str().unwrap())
        .output()
        .expect("Failed to execute xezim");
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(combined.contains("TAG_PASS"), "no TAG_PASS:\n{combined}");
    assert!(!combined.contains("[FALLBACK]"), "{combined}");
}
