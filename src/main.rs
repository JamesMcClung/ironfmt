use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{fs, io};

const USAGE: &str = "\
usage: iron [--check] <files or directories>...
       iron [--check] -

Formats .rs files in place. Directories are searched recursively, skipping
`target` and hidden directories. `-` formats stdin to stdout.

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
                println!("iron {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            Some(flag) if flag.starts_with('-') && flag != "-" => {
                eprint!("iron: unknown option {flag}\n\n{USAGE}");
                return ExitCode::from(2);
            }
            _ => args.push(PathBuf::from(arg)),
        }
    }
    if args.is_empty() {
        eprint!("{USAGE}");
        return ExitCode::from(2);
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
    for file in &files {
        ok &= format_file(file, check);
    }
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

/// Format one file in place (`-`: stdin to stdout), or with `check`, print
/// its name if formatting would change it. Returns false (after reporting)
/// on any error, or on a change found by `check`.
fn format_file(path: &Path, check: bool) -> bool {
    let stdin = path == Path::new("-");
    let name = if stdin { "<stdin>".into() } else { path.display().to_string() };
    let bytes = if stdin { io::read_to_string(io::stdin()).map(String::into_bytes) } else { fs::read(path) };
    let src = match bytes.map(String::from_utf8) {
        Ok(Ok(s)) => s,
        Ok(Err(_)) => {
            eprintln!("{name}: not valid UTF-8");
            return false;
        }
        Err(e) => {
            eprintln!("{name}: {e}");
            return false;
        }
    };
    let out = match iron::format(&src) {
        Ok(out) => out,
        Err(err) => {
            for (line, col, msg) in &err.errors {
                eprintln!("{name}:{line}:{col}: {msg}");
            }
            return false;
        }
    };
    if check {
        if out != src {
            println!("{name}");
        }
        return out == src;
    }
    let written = if stdin {
        io::stdout().write_all(out.as_bytes())
    } else if out != src {
        write_atomic(path, &out)
    } else {
        Ok(())
    };
    match written {
        Ok(()) => true,
        Err(e) => {
            eprintln!("{name}: {e}");
            false
        }
    }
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
