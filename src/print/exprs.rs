//! Expressions without a printer of their own elsewhere.

use ra_ap_syntax::{NodeOrToken, SyntaxKind, SyntaxNode};

use super::{node, trivia};
use crate::printer::Printer;

/// `(expr)` is tight; if the author broke the line right after `(`, the
/// contents go one level in and `)` gets its own line.
pub(crate) fn paren(p: &mut Printer, n: &SyntaxNode) {
    let mut open = None;
    for el in n.children_with_tokens() {
        match &el {
            NodeOrToken::Node(child) => {
                if open.is_some() {
                    p.newline();
                }
                node(p, child);
            }
            NodeOrToken::Token(t) => match t.kind() {
                SyntaxKind::WHITESPACE => {}
                SyntaxKind::COMMENT => trivia::comment(p, t),
                SyntaxKind::L_PAREN => {
                    p.token("(");
                    // A break before the contents, possibly after a comment.
                    let broken = std::iter::successors(t.next_sibling_or_token(), |el| el.next_sibling_or_token())
                        .take_while(|el| el.kind().is_trivia())
                        .any(|el| el.kind() == SyntaxKind::WHITESPACE && el.to_string().contains('\n'));
                    if broken {
                        open = Some(p.open(p.line_indent()));
                    }
                }
                SyntaxKind::R_PAREN => match open.take() {
                    Some(o) => p.close(o, Some(")")),
                    None => p.token(")"),
                },
                _ => p.token(t.text()),
            },
        }
    }
}
