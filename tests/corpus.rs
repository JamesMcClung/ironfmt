//! Run Iron over every .rs file in the cargo registry and check the
//! invariants. Slow; run with `cargo test --test corpus -- --ignored --nocapture`.

mod support;

use std::path::{Path, PathBuf};

#[test]
#[ignore]
fn corpus() {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap()).join(".cargo"));
    let root = home.join("registry/src");
    let mut files = Vec::new();
    collect(&root, &mut files);
    let (mut checked, mut failures) = (0, Vec::new());
    for path in &files {
        let Ok(input) = std::fs::read_to_string(path) else { continue };
        let Ok(output) = ironfmt::format(&input) else { continue };
        checked += 1;
        if let Err(e) = support::check_invariants(&input, &output) {
            failures.push(format!("{}: {e}", path.display()));
        }
    }
    println!("corpus: {checked} files formatted, {} failures", failures.len());
    for f in failures.iter().take(20) {
        println!("\n{f}");
    }
    assert!(failures.is_empty());
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}
