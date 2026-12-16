//! Blocks and statements.

use ra_ap_syntax::{AstNode, NodeOrToken, SyntaxElement, SyntaxKind, SyntaxNode};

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
    if let Some(expr) = one_line_closure_body(n).filter(prints_on_one_line) {
        p.token("{");
        p.space();
        node(p, &expr);
        p.space();
        p.token("}");
        return;
    }
    let mut first = true;
    let mut open = None;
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
                    open = Some(p.open(p.line_indent()));
                }
                SyntaxKind::R_CURLY => p.close(open.take().expect("{ before }"), Some("}")),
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

/// A closure body the author wrote on one line holding a single expression
/// (`|x| { x + 1 }`) stays on one line; returns that expression.
fn one_line_closure_body(n: &SyntaxNode) -> Option<SyntaxNode> {
    let block = n.parent().filter(|b| b.kind() == SyntaxKind::BLOCK_EXPR)?;
    block.parent().filter(|c| c.kind() == SyntaxKind::CLOSURE_EXPR)?;
    if n.text().contains_char('\n') {
        return None;
    }
    let mut inner = n.children_with_tokens().filter(|el| {
        !matches!(el.kind(), SyntaxKind::WHITESPACE | SyntaxKind::L_CURLY | SyntaxKind::R_CURLY)
    });
    let only = inner.next()?.into_node()?;
    let is_statement = matches!(only.kind(), SyntaxKind::LET_STMT | SyntaxKind::EXPR_STMT)
        || ra_ap_syntax::ast::Item::can_cast(only.kind());
    (inner.next().is_none() && !is_statement).then_some(only)
}

/// Whether Iron itself keeps `n` on one line (a trailing comma, statement
/// block or attribute inside would break it, and the block must explode
/// too, or the next run would see the break and explode it then).
fn prints_on_one_line(n: &SyntaxNode) -> bool {
    let mut scratch = Printer::new();
    node(&mut scratch, n);
    !scratch.finish().trim_end().contains('\n')
}
