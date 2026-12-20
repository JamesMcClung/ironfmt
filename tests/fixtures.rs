mod support;

use std::path::{Path, PathBuf};

#[test]
fn token_stream_ignores_whitespace_only() {
    assert_eq!(support::token_stream("f(a, b,\n)"), support::token_stream("f(a,b,)"));
    assert_ne!(support::token_stream("f(a, b)"), support::token_stream("f(a)"));
    // Iron changes no code, so trailing commas count: `(a,)` is not `(a)`.
    assert_ne!(support::token_stream("(a,)"), support::token_stream("(a)"));
}

#[test]
fn token_stream_ignores_newline_inside_shebang() {
    assert_eq!(support::token_stream("#!/x"), support::token_stream("#!/x\n"));
}

#[test]
fn invariants_treat_crlf_input_as_lf() {
    assert_eq!(support::check_invariants("/// c\r\nfn f() {}\r\n", "/// c\nfn f() {}\n"), Ok(()));
}

#[test]
fn comments_ignore_reindentation() {
    assert_eq!(
        support::comments("/* a\n    b */ fn f() {}"),
        support::comments("/* a\nb */\nfn f() {}")
    );
}

#[test]
fn fixtures() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let bless = std::env::var_os("IRON_BLESS").is_some();
    let mut files = Vec::new();
    collect(&root, &mut files);
    files.sort();
    let mut failures = Vec::new();
    let mut count = 0;
    for path in files {
        let name = path.file_name().unwrap().to_str().unwrap();
        if name.ends_with(".out.rs") {
            continue;
        }
        count += 1;
        let rel = path.strip_prefix(&root).unwrap().display().to_string();
        let input = std::fs::read_to_string(&path).unwrap();
        let out_path = name
            .strip_suffix(".in.rs")
            .map(|stem| path.with_file_name(format!("{stem}.out.rs")));
        let expected = match &out_path {
            Some(p) => std::fs::read_to_string(p).unwrap_or_default(),
            None => input.clone(),
        };
        let actual = match ironfmt::format(&input) {
            Ok(s) => s,
            Err(e) => {
                failures.push(format!("{rel}: parse error\n{e}"));
                continue;
            }
        };
        if actual != expected {
            match (&out_path, bless) {
                (Some(p), true) => std::fs::write(p, &actual).unwrap(),
                _ => failures.push(format!("{rel}: output mismatch\n{}", support::diff(&expected, &actual))),
            }
        }
        if let Err(e) = support::check_invariants(&input, &actual) {
            failures.push(format!("{rel}: {e}"));
        }
    }
    assert!(count > 0, "no fixtures found");
    if !failures.is_empty() {
        panic!("{} fixture failure(s):\n\n{}", failures.len(), failures.join("\n\n"));
    }
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn crlf_becomes_lf() {
    assert_eq!(
        ironfmt::format("fn a() {}\r\n\r\n\r\nfn b() {}\r\n").unwrap(),
        "fn a() {}\n\nfn b() {}\n"
    );
}
