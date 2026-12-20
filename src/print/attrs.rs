//! Attributes: `#[…]` is tight, `key = value` spaced, and the contents of
//! `name(…)` follow the comma rule when they parse as call arguments
//! (`derive(A, B)`), as do `cfg(…)` and `cfg_attr(…)`, which the parser
//! gives structure of their own; anything else, or an attribute holding a
//! comment or a parse error, stays as written. `#[rustfmt::skip]` (or the legacy
//! `#[cfg_attr(rustfmt, rustfmt::skip)]`), outer on a node or inner in a
//! body, leaves that node exactly as written, as rustfmt does.

use ra_ap_syntax::{NodeOrToken, SyntaxKind, SyntaxNode};

use super::{macros, node, verbatim, with_tree};
use crate::printer::Printer;

/// An attribute, `#[meta]` or `#![meta]`, or a meta nested in `unsafe(…)`:
/// tokens and nodes with nothing between them.
pub(crate) fn attr(p: &mut Printer, n: &SyntaxNode) {
    if n.descendants_with_tokens().any(|el| matches!(el.kind(), SyntaxKind::COMMENT | SyntaxKind::ERROR)) {
        return verbatim::node(p, n);
    }
    for el in n.children_with_tokens() {
        match el {
            NodeOrToken::Token(t) if t.kind() == SyntaxKind::WHITESPACE => {}
            NodeOrToken::Token(t) => p.token(t.text()),
            NodeOrToken::Node(child) => node(p, &child),
        }
    }
}

/// `name(…)`: the path, then the token tree printed as an argument list if
/// it parses as one.
pub(crate) fn token_tree_meta(p: &mut Printer, n: &SyntaxNode) {
    let parsed = macros::cached(n, |n| {
        let tt = n.children().find(|c| c.kind() == SyntaxKind::TOKEN_TREE)?;
        (tt.first_token()?.kind() == SyntaxKind::L_PAREN)
            .then(|| macros::reparse(&tt, "fn f() { __iron", SyntaxKind::ARG_LIST))?
    });
    for child in n.children() {
        match (&parsed, child.kind()) {
            (Some((id, args)), SyntaxKind::TOKEN_TREE) => with_tree(*id, || node(p, args)),
            (None, SyntaxKind::TOKEN_TREE) => verbatim::node(p, &child),
            _ => node(p, &child),
        }
    }
}

/// Whether `n` carries a skip attribute as a direct child: an outer
/// attribute on an item, field or statement, or an inner one in a body.
pub(crate) fn skipped(n: &SyntaxNode) -> bool {
    n.children().filter(|c| c.kind() == SyntaxKind::ATTR).any(|attr| {
        // Cheap first: this runs for every node printed.
        let last_ident = attr.descendants_with_tokens().filter(|el| el.kind() == SyntaxKind::IDENT).last();
        if last_ident.and_then(|el| el.into_token()).is_none_or(|t| t.text() != "skip") {
            return false;
        }
        let text: String = attr.text().to_string().chars().filter(|c| !c.is_whitespace()).collect();
        let meta = text.trim_start_matches('#').trim_start_matches('!');
        matches!(meta, "[rustfmt::skip]" | "[cfg_attr(rustfmt,rustfmt::skip)]")
    })
}
