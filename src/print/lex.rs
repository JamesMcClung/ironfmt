//! Token boundaries: whether removing whitespace between two tokens would
//! change how the text lexes.

use ra_ap_parser::LexedStr;
use ra_ap_syntax::{Edition, NodeOrToken, SyntaxElement, SyntaxKind, SyntaxToken};

/// Whether gluing two elements the author spaced would merge or re-split
/// their boundary tokens (`& &x` → `&&x`, `0. .0`, `a.. =b`).
pub(crate) fn would_merge(prev: &SyntaxElement, next: &SyntaxElement) -> bool {
    let (Some(last), Some(first)) = (last_token(prev), first_token(next)) else { return false };
    let spaced = first.prev_token().is_some_and(|t| t.kind() == SyntaxKind::WHITESPACE);
    spaced && !lexes_apart(last.text(), first.text())
}

/// Multi-character punctuation tokens. The lexer emits punctuation one
/// character at a time and the parser joins adjacent ones, so these merges
/// are invisible to `LexedStr`.
const COMPOUND: &[&str] = &[
    "::", "->", "=>", "==", "!=", "<=", ">=", "<<", ">>", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|=", "<<=",
    ">>=", "&&", "||", "..", "...", "..=", "//", "/*", "*/",
];

/// Whether `a` and `b` written together still read as exactly `a`, `b`.
pub(crate) fn lexes_apart(a: &str, b: &str) -> bool {
    let forms_compound = COMPOUND
        .iter()
        .any(|c| (1..c.len()).any(|i| a.ends_with(&c[..i]) && b.starts_with(&c[i..])));
    if forms_compound {
        return false;
    }
    let mut apart = lex(a);
    apart.extend(lex(b));
    apart == lex(&format!("{a}{b}"))
}

fn lex(text: &str) -> Vec<(SyntaxKind, String)> {
    let lexed = LexedStr::new(Edition::Edition2024, text);
    (0..lexed.len()).map(|i| (lexed.kind(i), lexed.text(i).to_string())).collect()
}

fn first_token(el: &SyntaxElement) -> Option<SyntaxToken> {
    match el {
        NodeOrToken::Node(n) => n.first_token(),
        NodeOrToken::Token(t) => Some(t.clone()),
    }
}

fn last_token(el: &SyntaxElement) -> Option<SyntaxToken> {
    match el {
        NodeOrToken::Node(n) => n.last_token(),
        NodeOrToken::Token(t) => Some(t.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::lexes_apart;

    #[test]
    fn merges_are_detected() {
        assert!(!lexes_apart("&", "&"));
        assert!(!lexes_apart("..", "="));
        assert!(!lexes_apart("0", "."));
        assert!(!lexes_apart("a", "b"));
        assert!(!lexes_apart("'a", "mut"));
        assert!(!lexes_apart("/", "*"));
    }

    #[test]
    fn safe_joins_are_allowed() {
        assert!(lexes_apart("a", "::"));
        assert!(lexes_apart("&", "x"));
        assert!(lexes_apart("-", "1"));
        assert!(lexes_apart("&", "'a"));
        assert!(lexes_apart("(", "&"));
        assert!(lexes_apart("x", ".0"));
    }
}
