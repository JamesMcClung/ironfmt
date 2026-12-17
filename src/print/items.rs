//! Items and the file as a whole.

use ra_ap_syntax::{SyntaxKind, SyntaxNode};

use super::{node, spaced, trivia};
use crate::printer::Printer;

pub(crate) fn source_file(p: &mut Printer, file: &SyntaxNode) {
    for el in file.children_with_tokens() {
        match &el {
            ra_ap_syntax::NodeOrToken::Node(n) => {
                if !trivia::starts_with_trailing_comment(n) {
                    trivia::separator(p, &el);
                }
                node(p, n);
            }
            ra_ap_syntax::NodeOrToken::Token(t) => match t.kind() {
                SyntaxKind::WHITESPACE => {}
                SyntaxKind::COMMENT => trivia::comment(p, t),
                SyntaxKind::SHEBANG => {
                    // The shebang token includes its line break.
                    p.raw(t.text().trim_end());
                    p.newline();
                }
                _ => p.raw(t.text()),
            },
        }
    }
}

/// Attributes and doc comments on their own lines, then the signature with
/// single spaces (none before the parameter or generic parameter list).
pub(crate) fn fn_(p: &mut Printer, n: &SyntaxNode) {
    spaced(p, n, &[SyntaxKind::PARAM_LIST, SyntaxKind::GENERIC_PARAM_LIST, SyntaxKind::SEMICOLON]);
}

/// Items, fields and variants: single spaces, none before generic parameter
/// lists, tuple fields, `:` or `;` (`struct S<T>(u8);`, `const X: u8 = 1;`).
pub(crate) fn item(p: &mut Printer, n: &SyntaxNode) {
    spaced(
        p,
        n,
        &[SyntaxKind::GENERIC_PARAM_LIST, SyntaxKind::TUPLE_FIELD_LIST, SyntaxKind::COLON, SyntaxKind::SEMICOLON],
    );
}

/// `a::{b, c}`, `::x::*`: tight, except around `as` renames.
pub(crate) fn use_tree(p: &mut Printer, n: &SyntaxNode) {
    spaced(
        p,
        n,
        &[SyntaxKind::COLON2, SyntaxKind::PATH, SyntaxKind::USE_TREE_LIST, SyntaxKind::STAR],
    );
}
