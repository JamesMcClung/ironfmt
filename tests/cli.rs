use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn iron(args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ironfmt")).args(args).output().unwrap()
}

#[test]
fn dash_is_an_unknown_option() {
    assert_eq!(iron(&[Path::new("-")]).status.code(), Some(2));
}

#[test]
fn unknown_option_exits_2() {
    let out = iron(&[Path::new("--frobnicate")]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("--frobnicate"));
}

#[test]
fn help_and_version_exit_0() {
    for flag in ["--help", "-h", "--version", "-V"] {
        let out = iron(&[Path::new(flag)]);
        assert_eq!(out.status.code(), Some(0), "{flag}");
        assert!(!out.stdout.is_empty(), "{flag}");
    }
}

#[test]
fn double_dash_ends_options() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("-x.rs");
    fs::write(&f, "fn f(){}").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ironfmt")).current_dir(dir.path()).args(["--", "-x.rs"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(fs::read_to_string(&f).unwrap(), "fn f() {}\n");
}

#[test]
fn formats_files_recursively_and_skips_target() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    for sub in ["sub", "target", ".git"] {
        fs::create_dir(d.join(sub)).unwrap();
    }
    fs::write(d.join("a.rs"), "fn a() {}\n").unwrap();
    fs::write(d.join("sub/b.rs"), "fn b() {}\n").unwrap();
    fs::write(d.join("notes.txt"), "fn f( {").unwrap();
    // Unparseable files in skipped dirs must not cause errors.
    fs::write(d.join("target/bad.rs"), "fn f( {").unwrap();
    fs::write(d.join(".git/bad.rs"), "fn f( {").unwrap();
    let out = iron(&[d]);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn walk_reaches_nested_files() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    fs::write(dir.path().join("sub/bad.rs"), "fn f( {").unwrap();
    let out = iron(&[dir.path()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("bad.rs:1:6:"));
}

#[test]
fn parse_error_leaves_file_untouched_and_continues() {
    let dir = tempfile::tempdir().unwrap();
    let bad = dir.path().join("bad.rs");
    let good = dir.path().join("good.rs");
    fs::write(&bad, "fn f( {").unwrap();
    fs::write(&good, "fn g() {}\n").unwrap();
    let out = iron(&[&bad, &good]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(fs::read(&bad).unwrap(), b"fn f( {");
    assert!(String::from_utf8_lossy(&out.stderr).contains("bad.rs:1:6:"));
}

#[test]
fn non_utf8_file_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("x.rs");
    fs::write(&f, [0xff, 0xfe]).unwrap();
    let out = iron(&[&f]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(fs::read(&f).unwrap(), [0xff, 0xfe]);
}

#[cfg(unix)]
#[test]
fn unreadable_subdirectory_does_not_stop_the_walk() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    for sub in ["a", "b", "c"] {
        fs::create_dir(d.join(sub)).unwrap();
    }
    fs::write(d.join("c/bad.rs"), "fn f( {").unwrap();
    fs::set_permissions(d.join("b"), fs::Permissions::from_mode(0o000)).unwrap();
    let out = iron(&[d]);
    fs::set_permissions(d.join("b"), fs::Permissions::from_mode(0o755)).unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1));
    // `c` is still visited after `b` fails, and the error names `b`.
    assert!(stderr.contains("bad.rs:1:6:"), "{stderr}");
    assert!(stderr.contains(&format!("{}", d.join("b").display())), "{stderr}");
}

#[cfg(unix)]
#[test]
fn rewrite_keeps_permissions_and_symlinks() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real.rs");
    let link = dir.path().join("link.rs");
    fs::write(&real, "fn f(){}").unwrap();
    fs::set_permissions(&real, fs::Permissions::from_mode(0o751)).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let out = iron(&[&link]);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_to_string(&real).unwrap(), "fn f() {}\n");
    assert_eq!(fs::metadata(&real).unwrap().permissions().mode() & 0o777, 0o751);
    // No temporary file is left behind.
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[test]
fn check_lists_files_that_would_change_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let ugly = dir.path().join("ugly.rs");
    let tidy = dir.path().join("tidy.rs");
    fs::write(&ugly, "fn f(){}").unwrap();
    fs::write(&tidy, "fn f() {}\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ironfmt")).arg("--check").arg(dir.path()).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&out.stdout), format!("{}\n", ugly.display()));
    assert_eq!(fs::read_to_string(&ugly).unwrap(), "fn f(){}");

    let out = Command::new(env!("CARGO_BIN_EXE_ironfmt")).arg("--check").arg(&tidy).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty());
}

fn iron_stdin(args: &[&str], input: &[u8]) -> Output {
    use std::io::Write;
    let mut child = Command::new(env!("CARGO_BIN_EXE_ironfmt"))
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn no_args_formats_stdin_to_stdout() {
    let out = iron_stdin(&[], b"fn f(){}");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, b"fn f() {}\n");
    // Already formatted input is echoed.
    assert_eq!(iron_stdin(&[], b"fn f() {}\n").stdout, b"fn f() {}\n");

    let out = iron_stdin(&[], b"fn f( {");
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("<stdin>:1:6:"));
}

#[test]
fn check_on_stdin_prints_only_the_name() {
    let out = iron_stdin(&["--check"], b"fn f(){}");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stdout, b"<stdin>\n");
    let out = iron_stdin(&["--check"], b"fn f() {}\n");
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty());
}
