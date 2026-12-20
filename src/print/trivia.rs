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

/// Whether `el` is whitespace holding a line break.
pub(crate) fn is_break(el: &SyntaxElement) -> bool {
    el.as_token().is_some_and(|t| t.kind() == SyntaxKind::WHITESPACE && t.text().contains('\n'))
}

/// Emit a comment where the author put it: on its own line if it started
/// one, otherwise after a space; likewise after it. A line comment always
/// ends its line. A block comment hugs the delimiters Iron prints tight
/// (`(/* c */ a`, `a /* c */,`, `!/* c */ x`; see `hugs_before`/`hugs_after`).
/// A blank line after a comment is kept only when the comment leads an item
/// or field (then it separates the two).
pub(crate) fn comment(p: &mut Printer, tok: &SyntaxToken) {
    let block = tok.text().starts_with("/*");
    match newlines_before(&tok.clone().into()) {
        0 if block && non_whitespace(tok, SyntaxToken::prev_token).is_some_and(|t| hugs_before(&t)) => {}
        0 => p.space(),
        1 => p.newline(),
        _ => p.blank_line(),
    }
    p.raw(tok.text());
    let newlines_after = newlines_after(tok);
    if newlines_after > 1 && is_leading(tok) {
        p.blank_line();
    } else if !block || newlines_after > 0 {
        p.newline();
    } else if !non_whitespace(tok, SyntaxToken::next_token).is_some_and(|t| hugs_after(&t)) {
        p.space();
    }
}

/// Whether a block comment right after `t` follows it without a space:
/// openers, path and field separators, and prefix operators.
fn hugs_before(t: &SyntaxToken) -> bool {
    let parent = t.parent().map(|n| n.kind());
    match t.kind() {
        SyntaxKind::L_PAREN | SyntaxKind::L_BRACK | SyntaxKind::COLON2 | SyntaxKind::DOT => true,
        SyntaxKind::L_ANGLE => parent != Some(SyntaxKind::BIN_EXPR),
        SyntaxKind::BANG | SyntaxKind::AMP | SyntaxKind::STAR | SyntaxKind::MINUS => {
            matches!(parent, Some(SyntaxKind::PREFIX_EXPR | SyntaxKind::REF_EXPR))
        }
        _ => false,
    }
}

/// Whether a block comment right before `t` precedes it without a space:
/// closers, separators and `?`.
fn hugs_after(t: &SyntaxToken) -> bool {
    match t.kind() {
        SyntaxKind::COMMA | SyntaxKind::SEMICOLON | SyntaxKind::R_PAREN | SyntaxKind::R_BRACK | SyntaxKind::QUESTION => true,
        SyntaxKind::R_ANGLE => t.parent().is_none_or(|n| n.kind() != SyntaxKind::BIN_EXPR),
        _ => false,
    }
}

/// The nearest token in one direction that isn't whitespace.
fn non_whitespace(tok: &SyntaxToken, step: fn(&SyntaxToken) -> Option<SyntaxToken>) -> Option<SyntaxToken> {
    std::iter::successors(step(tok), step).find(|t| t.kind() != SyntaxKind::WHITESPACE)
}

fn newlines_after(tok: &SyntaxToken) -> usize {
    tok.next_token().filter(|t| t.kind() == SyntaxKind::WHITESPACE).map_or(0, |t| t.text().matches('\n').count())
}

/// Whether a comment ends its line: a line comment, or a block comment the
/// author followed with a line break.
pub(crate) fn ends_line(tok: &SyntaxToken) -> bool {
    !tok.text().starts_with("/*") || newlines_after(tok) > 0
}

/// Whether a comment sits inline (`a /* c */ b`): a block comment with no
/// line break on either side.
pub(crate) fn is_inline(tok: &SyntaxToken) -> bool {
    !ends_line(tok) && newlines_before(&tok.clone().into()) == 0
}

/// Whether a comment trailing `el`'s line follows it (`#[a] // c`), so the
/// line break comes after the comment, not before.
pub(crate) fn trailing_comment_after(el: &SyntaxElement) -> bool {
    match std::iter::successors(el.next_sibling_or_token(), |el| el.next_sibling_or_token())
        .find(|el| el.kind() != SyntaxKind::WHITESPACE)
    {
        Some(SyntaxElement::Token(t)) => is_trailing(&t),
        // The parser may attach the comment to the next node (`#[a] // c` / `m!();`).
        Some(SyntaxElement::Node(n)) => starts_with_trailing_comment(&n),
        None => false,
    }
}

/// Whether a comment leads the node after it on its line (`/* c */ b`).
pub(crate) fn leads_node(tok: &SyntaxToken) -> bool {
    !ends_line(tok) && sibling(&tok.clone().into(), SyntaxElement::next_sibling_or_token).is_some_and(|el| el.as_node().is_some())
}

/// The nearest sibling in one direction that isn't trivia.
pub(crate) fn sibling(el: &SyntaxElement, step: fn(&SyntaxElement) -> Option<SyntaxElement>) -> Option<SyntaxElement> {
    std::iter::successors(step(el), step).find(|el| !el.kind().is_trivia())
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
/// (`a, // c` or `x; // c`, attached by the parser to the next node). A
/// block comment that doesn't end its line (`a, /* c */ b`) leads the node.
pub(crate) fn starts_with_trailing_comment(n: &SyntaxNode) -> bool {
    n.first_token().is_some_and(|t| is_trailing(&t))
}

/// A comment that ends the line some earlier token is on.
fn is_trailing(t: &SyntaxToken) -> bool {
    t.kind() == SyntaxKind::COMMENT && t.prev_token().is_some() && ends_line(t) && newlines_before(&t.clone().into()) == 0
}
