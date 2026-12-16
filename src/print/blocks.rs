//! Blocks and statements.

use ra_ap_syntax::{NodeOrToken, SyntaxKind, SyntaxNode};

use super::{node, spaced, trivia};
use crate::printer::Printer;

/// `{ stmts }`: empty → `{}`, otherwise one statement per line, at most one
/// blank line between statements, none after `{` or before `}`.
pub(crate) fn stmt_list(p: &mut Printer, n: &SyntaxNode) {
    let has_content = n
        .children_with_tokens()
        .any(|el| el.as_node().is_some() || el.kind() == SyntaxKind::COMMENT);
    if !has_content {
        p.token("{}");
        return;
    }
    let mut first = true;
    for el in n.children_with_tokens() {
        match &el {
            NodeOrToken::Node(child) => {
                if first {
                    p.newline();
                } else {
                    trivia::separator(p, &el);
                }
                first = false;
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
                _ => p.token(t.text()),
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
