//! Blocks and statements.

use ra_ap_syntax::{NodeOrToken, SyntaxElement, SyntaxKind, SyntaxNode};

use super::{node, spaced, trivia};
use crate::printer::Printer;

/// `{ stmts }`: empty → `{}`, otherwise one statement per line, at most one
/// blank line between statements, none after `{` or before `}`.
pub(crate) fn stmt_list(p: &mut Printer, n: &SyntaxNode) {
    let has_content = n.children_with_tokens().any(|el| {
        !matches!(el.kind(), SyntaxKind::WHITESPACE | SyntaxKind::L_CURLY | SyntaxKind::R_CURLY)
    });
    if !has_content {
        p.token("{}");
        return;
    }
    let mut first = true;
    for el in n.children_with_tokens() {
        match &el {
            NodeOrToken::Node(child) => {
                line_before(p, &el, &mut first);
                node(p, child);
            }
            NodeOrToken::Token(t) => match t.kind() {
                SyntaxKind::WHITESPACE => {}
                SyntaxKind::COMMENT => {
                    trivia::comment(p, t);
                    first = false;
                }
                SyntaxKind::L_CURLY => {
                    p.token("{");
                    p.indent();
                }
                SyntaxKind::R_CURLY => {
                    p.dedent();
                    p.newline();
                    p.token("}");
                }
                // An empty statement (lone `;`).
                _ => {
                    line_before(p, &el, &mut first);
                    p.token(t.text());
                }
            },
        }
    }
}

pub(crate) fn let_stmt(p: &mut Printer, n: &SyntaxNode) {
    spaced(p, n, &[SyntaxKind::COLON, SyntaxKind::SEMICOLON]);
}

pub(crate) fn expr_stmt(p: &mut Printer, n: &SyntaxNode) {
    spaced(p, n, &[SyntaxKind::SEMICOLON]);
}

/// Line break before a statement: no blank line directly after `{`.
fn line_before(p: &mut Printer, el: &SyntaxElement, first: &mut bool) {
    if *first {
        p.newline();
    } else {
        trivia::separator(p, el);
    }
    *first = false;
}
