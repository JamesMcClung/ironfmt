//! Invariants every formatting result must satisfy. Shared by test targets.
#![allow(dead_code)]

use ra_ap_syntax::{AstNode, Edition, SourceFile, SyntaxKind, SyntaxToken};

fn tokens(src: &str) -> Vec<SyntaxToken> {
    SourceFile::parse(src, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants_with_tokens()
        .filter_map(|e| e.into_token())
        .collect()
}

/// All non-trivia tokens, minus commas directly before a closing delimiter
/// (the comma rule adds and removes those).
/// Trailing newlines are trimmed from token text, which only affects the
/// shebang token.
pub fn token_stream(src: &str) -> Vec<(SyntaxKind, String)> {
    let toks: Vec<_> = tokens(src)
        .into_iter()
        .filter(|t| !t.kind().is_trivia())
        .collect();
    toks.iter()
        .enumerate()
        .filter(|(i, t)| {
            !(t.kind() == SyntaxKind::COMMA
                && toks.get(i + 1).is_some_and(|n| {
                    matches!(
                        n.kind(),
                        SyntaxKind::R_PAREN | SyntaxKind::R_BRACK | SyntaxKind::R_CURLY | SyntaxKind::R_ANGLE
                    )
                }))
        })
        // The shebang token includes its line break, if the file has one.
        .map(|(_, t)| (t.kind(), t.text().trim_end_matches('\n').to_string()))
        .collect()
}

/// Comment texts with each line's leading whitespace stripped, sorted.
pub fn comments(src: &str) -> Vec<String> {
    let mut out: Vec<String> = tokens(src)
        .into_iter()
        .filter(|t| t.kind() == SyntaxKind::COMMENT)
        .map(|t| t.text().lines().map(str::trim_start).collect::<Vec<_>>().join("\n"))
        .collect();
    out.sort();
    out
}

pub fn diff(expected: &str, actual: &str) -> String {
    similar::TextDiff::from_lines(expected, actual)
        .unified_diff()
        .header("expected", "actual")
        .to_string()
}

pub fn check_invariants(input: &str, output: &str) -> Result<(), String> {
    // Like rustc, `format` reads CRLF as LF; compare against that reading.
    let input = &input.replace("\r\n", "\n");
    let (a, b) = (token_stream(input), token_stream(output));
    if a != b {
        let show = |v: &[(SyntaxKind, String)]| v.iter().map(|(_, s)| s.as_str()).collect::<Vec<_>>().join("\n") + "\n";
        return Err(format!("token stream changed\n{}", diff(&show(&a), &show(&b))));
    }
    let (a, b) = (comments(input), comments(output));
    if a != b {
        return Err(format!("comments changed\n{}", diff(&(a.join("\n") + "\n"), &(b.join("\n") + "\n"))));
    }
    match iron::format(output) {
        Ok(again) if again == output => Ok(()),
        Ok(again) => Err(format!("not idempotent\n{}", diff(output, &again))),
        Err(e) => Err(format!("output does not parse\n{e}")),
    }
}
