//! Files in tests/fixtures/rustfmt/ are common ground: rustfmt and Iron must
//! both leave them unchanged (the fixture runner checks Iron's side).

use std::path::Path;
use std::process::Command;

#[test]
fn rustfmt_leaves_canonical_fixtures_unchanged() {
    if Command::new("rustfmt").arg("--version").output().is_err() {
        eprintln!("rustfmt not on PATH; skipping");
        return;
    }
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rustfmt");
    let mut failures = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let out = Command::new("rustfmt")
            .args(["--edition", "2024", "--check"])
            .arg(&path)
            .output()
            .unwrap();
        if !out.status.success() {
            failures.push(format!("{}\n{}", path.display(), String::from_utf8_lossy(&out.stdout)));
        }
    }
    assert!(failures.is_empty(), "rustfmt disagrees:\n{}", failures.join("\n"));
}
