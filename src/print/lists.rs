//! Comma-separated lists: the trailing comma decides the layout.
//!
//! - trailing comma (or a comment inside) → one item per line, each followed
//!   by a comma, delimiters on their own lines;
//! - otherwise → all on one line, no trailing comma.
//!
//! Items lay themselves out with the printer's current indent, so an
//! exploded item inside a one-line list "hugs" the enclosing delimiters.

use ra_ap_syntax::{NodeOrToken, SyntaxKind, SyntaxNode};

use super::{node, trivia};
use crate::printer::Printer;

pub(crate) fn comma_list(p: &mut Printer, n: &SyntaxNode) {
    let explode = explodes(n);
    let mut first_token = true;
    let mut open = None;
    for el in n.children_with_tokens() {
        match &el {
            NodeOrToken::Node(item) => {
                if explode {
                    p.newline();
                }
                node(p, item);
                if explode {
                    p.token(",");
                }
            }
            NodeOrToken::Token(t) => match t.kind() {
                SyntaxKind::WHITESPACE => {}
                SyntaxKind::COMMENT => trivia::comment(p, t),
                SyntaxKind::COMMA => {
                    if !explode {
                        p.token(",");
                        p.space();
                    }
                }
                _ if first_token => {
                    p.token(t.text());
                    if explode {
                        open = Some(p.open(p.line_indent()));
                    }
                }
                _ => match open.take() {
                    Some(o) => p.close(o, Some(t.text())),
                    None => p.token(t.text()),
                },
            },
        }
        if el.as_token().is_some_and(|t| !t.kind().is_trivia()) {
            first_token = false;
        }
    }
}

fn explodes(n: &SyntaxNode) -> bool {
    let has_comment = n.children_with_tokens().any(|el| el.kind() == SyntaxKind::COMMENT);
    let significant: Vec<_> = n
        .children_with_tokens()
        .map(|el| el.kind())
        .filter(|k| !k.is_trivia())
        .collect();
    // The element before the closing delimiter.
    let trailing_comma = significant.len() >= 2 && significant[significant.len() - 2] == SyntaxKind::COMMA;
    has_comment || trailing_comma
}
