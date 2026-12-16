mod print;
mod printer;

use std::fmt;

use ra_ap_syntax::{Edition, SourceFile};

/// The source failed to parse. Each entry is (1-based line, 1-based column, message).
#[derive(Debug)]
pub struct FormatError {
    pub errors: Vec<(usize, usize, String)>,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, (line, col, msg)) in self.errors.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{line}:{col}: {msg}")?;
        }
        Ok(())
    }
}

impl std::error::Error for FormatError {}

pub fn format(src: &str) -> Result<String, FormatError> {
    // rustc normalizes CRLF before lexing, so a `\r\n` inside a string literal
    // means `\n`; doing the same keeps such files parseable and the output LF.
    let src = &src.replace("\r\n", "\n");
    let parse = SourceFile::parse(src, Edition::Edition2024);
    let errors = parse.errors();
    if !errors.is_empty() {
        let errors = errors
            .iter()
            .map(|e| {
                let (line, col) = line_col(src, e.range().start().into());
                (line, col, e.to_string())
            })
            .collect();
        return Err(FormatError { errors });
    }
    Ok(print::print_file(&parse.tree()))
}

fn line_col(src: &str, offset: usize) -> (usize, usize) {
    let before = &src[..offset];
    let line = before.matches('\n').count() + 1;
    let col = before.len() - before.rfind('\n').map_or(0, |i| i + 1) + 1;
    (line, col)
}
