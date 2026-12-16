//! Items and the file as a whole.

use ra_ap_syntax::{SyntaxKind, SyntaxNode};

use super::{node, spaced, trivia};
use crate::printer::Printer;

pub(crate) fn source_file(p: &mut Printer, file: &SyntaxNode) {
    for el in file.children_with_tokens() {
        match &el {
            ra_ap_syntax::NodeOrToken::Node(n) => {
                trivia::separator(p, &el);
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
    spaced(p, n, &[SyntaxKind::PARAM_LIST, SyntaxKind::GENERIC_PARAM_LIST]);
}
