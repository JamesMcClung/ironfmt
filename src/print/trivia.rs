//! Comments and the layout signals read from source whitespace.

use ra_ap_syntax::{SyntaxElement, SyntaxKind, SyntaxToken};

use crate::printer::Printer;

/// Number of line breaks in the whitespace immediately before `el`.
pub(crate) fn newlines_before(el: &SyntaxElement) -> usize {
    let first = match el {
        SyntaxElement::Node(n) => n.first_token(),
        SyntaxElement::Token(t) => Some(t.clone()),
    };
    match first.and_then(|t| t.prev_token()) {
        Some(ws) if ws.kind() == SyntaxKind::WHITESPACE => ws.text().matches('\n').count(),
        _ => 0,
    }
}

/// Emit a comment where the author put it: on its own line if it started
/// one, otherwise after a space; likewise after it. A line comment always
/// ends its line.
pub(crate) fn comment(p: &mut Printer, tok: &SyntaxToken) {
    match newlines_before(&tok.clone().into()) {
        0 => p.space(),
        1 => p.newline(),
        _ => p.blank_line(),
    }
    p.raw(tok.text());
    let line_break_after = tok
        .next_token()
        .is_some_and(|t| t.kind() == SyntaxKind::WHITESPACE && t.text().contains('\n'));
    if tok.text().starts_with("//") || line_break_after {
        p.newline();
    } else {
        p.space();
    }
}

/// Line break before an item or statement: keep at most one blank line.
pub(crate) fn separator(p: &mut Printer, el: &SyntaxElement) {
    if newlines_before(el) >= 2 {
        p.blank_line();
    } else {
        p.newline();
    }
}
