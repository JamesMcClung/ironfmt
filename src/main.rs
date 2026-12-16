use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{fs, io};

fn main() -> ExitCode {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if args.is_empty() {
        eprintln!("usage: iron <files or directories>...");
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
        ok &= format_file(file);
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

/// Format one file in place. Returns false (after reporting) on any error.
fn format_file(path: &Path) -> bool {
    let src = match fs::read(path).map(String::from_utf8) {
        Ok(Ok(s)) => s,
        Ok(Err(_)) => {
            eprintln!("{}: not valid UTF-8", path.display());
            return false;
        }
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            return false;
        }
    };
    match iron::format(&src) {
        Ok(out) => {
            if out != src
                && let Err(e) = fs::write(path, out)
            {
                eprintln!("{}: {e}", path.display());
                return false;
            }
            true
        }
        Err(err) => {
            for (line, col, msg) in &err.errors {
                eprintln!("{}:{line}:{col}: {msg}", path.display());
            }
            false
        }
    }
}
