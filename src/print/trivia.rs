//! Comments and the layout signals read from source whitespace.

use ra_ap_syntax::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken};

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
/// ends its line. A blank line after a comment is kept only when the comment
/// leads an item or field (then it separates the two).
pub(crate) fn comment(p: &mut Printer, tok: &SyntaxToken) {
    match newlines_before(&tok.clone().into()) {
        0 => p.space(),
        1 => p.newline(),
        _ => p.blank_line(),
    }
    p.raw(tok.text());
    let newlines_after = tok
        .next_token()
        .filter(|t| t.kind() == SyntaxKind::WHITESPACE)
        .map_or(0, |t| t.text().matches('\n').count());
    if newlines_after > 1 && is_leading(tok) {
        p.blank_line();
    } else if tok.text().starts_with("//") || newlines_after == 1 {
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

/// Whether a comment is leading trivia of its parent node (the parser
/// attaches `x, // c` and comments above items to the next item).
fn is_leading(tok: &SyntaxToken) -> bool {
    let before_is_trivia = std::iter::successors(tok.prev_sibling_or_token(), |el| el.prev_sibling_or_token())
        .all(|el| el.kind().is_trivia());
    let something_after = std::iter::successors(tok.next_sibling_or_token(), |el| el.next_sibling_or_token())
        .any(|el| !el.kind().is_trivia());
    before_is_trivia && something_after
}

/// Whether a node's first token is a comment on the previous line's end
/// (`a, // c` or `x; // c`, attached by the parser to the next node).
pub(crate) fn starts_with_trailing_comment(n: &SyntaxNode) -> bool {
    n.first_token().is_some_and(|t| {
        t.kind() == SyntaxKind::COMMENT && t.prev_token().is_some() && newlines_before(&t.into()) == 0
    })
}
