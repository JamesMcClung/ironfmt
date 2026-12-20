use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{IsTerminal as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::{fs, io, thread};

const USAGE: &str = "\
usage: ironfmt [--check] [files or directories]...

Formats .rs files in place. Directories are searched recursively, skipping
`target` and hidden directories. With no paths, formats stdin to stdout.

  --check        write nothing; list the files that would change, and exit
                 with status 1 if there are any
  -h, --help     print this message
  -V, --version  print the version
  --             treat every later argument as a path
";

fn main() -> ExitCode {
    let mut args = Vec::new();
    let mut paths_only = false;
    let mut check = false;
    for arg in std::env::args_os().skip(1) {
        match arg.to_str() {
            _ if paths_only => args.push(PathBuf::from(arg)),
            Some("--") => paths_only = true,
            Some("--check") => check = true,
            Some("-h" | "--help") => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            Some("-V" | "--version") => {
                println!("ironfmt {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            Some(flag) if flag.starts_with('-') => {
                eprint!("ironfmt: unknown option {flag}\n\n{USAGE}");
                return ExitCode::from(2);
            }
            _ => args.push(PathBuf::from(arg)),
        }
    }
    if args.is_empty() {
        // Rather than wait silently on a terminal, explain.
        if io::stdin().is_terminal() {
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
        let report = format_file(None, check);
        let written = io::stdout().write_all(report.stdout.as_bytes()).is_ok();
        eprint!("{}", report.stderr);
        return if report.ok && written { ExitCode::SUCCESS } else { ExitCode::FAILURE };
    }
    let mut files = Vec::new();
    let mut ok = true;
    for arg in &args {
        if arg.is_dir() {
            ok &= walk(arg, &mut files);
        } else {
            files.push(arg.clone());
        }
    }
    format_all(&files, check, |report| {
        let written = io::stdout().write_all(report.stdout.as_bytes()).is_ok();
        ok &= report.ok && written;
        eprint!("{}", report.stderr);
    });
    if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// Collect `.rs` files under `dir`, skipping `target` and dot-directories
/// and not following symlinks. Unreadable directories are reported and
/// skipped; returns false if there were any.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> bool {
    let mut entries = match fs::read_dir(dir).and_then(|rd| rd.collect::<io::Result<Vec<_>>>()) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("{}: {e}", dir.display());
            return false;
        }
    };
    let mut ok = true;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let Ok(ty) = entry.file_type() else {
            eprintln!("{}: cannot read file type", path.display());
            ok = false;
            continue;
        };
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if ty.is_dir() {
            if name != "target" && !name.starts_with('.') {
                ok &= walk(&path, out);
            }
        } else if ty.is_file() && path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    ok
}

/// What formatting one file printed, and whether it succeeded.
#[derive(Default)]
struct Report {
    ok: bool,
    stdout: String,
    stderr: String,
}

/// Format files on all cores, passing their reports to `each` in file order
/// as they become ready.
fn format_all(files: &[PathBuf], check: bool, mut each: impl FnMut(Report)) {
    let next = AtomicUsize::new(0);
    let (tx, rx) = mpsc::channel();
    let workers = thread::available_parallelism().map_or(1, |n| n.get()).min(files.len());
    thread::scope(|s| {
        for _ in 0..workers {
            let (tx, next) = (tx.clone(), &next);
            // Deeply nested code recurses deeply: match the main thread's stack.
            thread::Builder::new()
                .stack_size(8 << 20)
                .spawn_scoped(s, move || {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(file) = files.get(i) else { break };
                        let _ = tx.send((i, format_file(Some(file), check)));
                    }
                })
                .expect("spawn a formatting thread");
        }
        drop(tx);
        let mut pending = HashMap::new();
        let mut want = 0;
        for (i, report) in rx {
            pending.insert(i, report);
            while let Some(report) = pending.remove(&want) {
                each(report);
                want += 1;
            }
        }
    });
}

/// Format one file in place (`None`: stdin to stdout), or with `check`,
/// list it if formatting would change it. Fails on any error, or on a
/// change found by `check`.
fn format_file(path: Option<&Path>, check: bool) -> Report {
    let mut r = Report::default();
    let name = path.map_or("<stdin>".into(), |p| p.display().to_string());
    let bytes = match path {
        Some(path) => fs::read(path),
        None => io::read_to_string(io::stdin()).map(String::into_bytes),
    };
    let src = match bytes.map(String::from_utf8) {
        Ok(Ok(s)) => s,
        Ok(Err(_)) => {
            let _ = writeln!(r.stderr, "{name}: not valid UTF-8");
            return r;
        }
        Err(e) => {
            let _ = writeln!(r.stderr, "{name}: {e}");
            return r;
        }
    };
    let out = match ironfmt::format(&src) {
        Ok(out) => out,
        Err(err) => {
            for (line, col, msg) in &err.errors {
                let _ = writeln!(r.stderr, "{name}:{line}:{col}: {msg}");
            }
            return r;
        }
    };
    if check {
        if out != src {
            let _ = writeln!(r.stdout, "{name}");
        }
        r.ok = out == src;
    } else if let Some(path) = path {
        if out != src
            && let Err(e) = write_atomic(path, &out)
        {
            let _ = writeln!(r.stderr, "{name}: {e}");
        } else {
            r.ok = true;
        }
    } else {
        r.stdout = out;
        r.ok = true;
    }
    r
}

/// Replace a file's contents without ever leaving it truncated or half
/// written: write a temporary file beside it, then rename it over. A
/// symlink is followed (the link stays, its target changes); permissions
/// are kept.
fn write_atomic(path: &Path, contents: &str) -> io::Result<()> {
    let target = fs::canonicalize(path)?;
    let dir = target.parent().expect("a canonical file path has a parent");
    let name = target.file_name().expect("a canonical file path has a name").to_string_lossy();
    let permissions = fs::metadata(&target)?.permissions();
    let mut attempt = 0;
    let (tmp, mut file) = loop {
        let tmp = dir.join(format!(".{name}.iron-{attempt}.tmp"));
        match fs::OpenOptions::new().write(true).create_new(true).open(&tmp) {
            Ok(file) => break (tmp, file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists && attempt < 100 => attempt += 1,
            Err(e) => return Err(e),
        }
    };
    let result = file
        .write_all(contents.as_bytes())
        .and_then(|()| fs::set_permissions(&tmp, permissions))
        .and_then(|()| fs::rename(&tmp, &target));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}
