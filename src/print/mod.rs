//! Tree walk: dispatches each syntax node to its printer. Kinds without a
//! printer are emitted verbatim (re-indented only).

mod blocks;
mod items;
mod lists;
mod trivia;
mod verbatim;

use ra_ap_syntax::{AstNode, NodeOrToken, SourceFile, SyntaxKind, SyntaxNode};

use crate::printer::Printer;

pub(crate) fn print_file(file: &SourceFile) -> String {
    let mut p = Printer::new();
    items::source_file(&mut p, file.syntax());
    p.finish()
}

pub(crate) fn node(p: &mut Printer, n: &SyntaxNode) {
    match n.kind() {
        SyntaxKind::FN => items::fn_(p, n),
        SyntaxKind::BLOCK_EXPR | SyntaxKind::RET_TYPE => spaced(p, n, &[]),
        SyntaxKind::ARG_LIST | SyntaxKind::PARAM_LIST => lists::comma_list(p, n),
        SyntaxKind::CALL_EXPR => spaced(p, n, &[SyntaxKind::ARG_LIST]),
        SyntaxKind::STMT_LIST => blocks::stmt_list(p, n),
        SyntaxKind::LET_STMT => blocks::let_stmt(p, n),
        SyntaxKind::EXPR_STMT => blocks::expr_stmt(p, n),
        _ => verbatim::node(p, n),
    }
}

/// Kinds where the author's line break before them is kept (e.g. `else` of a
/// let-else after a multi-line initializer).
const KEEP_BREAK_BEFORE: &[SyntaxKind] = &[SyntaxKind::LET_ELSE];

/// Print children separated by single spaces, except before the kinds in
/// `tight`. Attributes and doc comments go on their own lines; comments stay
/// where the author put them.
fn spaced(p: &mut Printer, n: &SyntaxNode, tight: &[SyntaxKind]) {
    let mut first = true;
    for el in n.children_with_tokens() {
        let kind = el.kind();
        match &el {
            NodeOrToken::Token(t) if kind == SyntaxKind::WHITESPACE => continue,
            NodeOrToken::Token(t) if kind == SyntaxKind::COMMENT => {
                trivia::comment(p, t);
                continue;
            }
            _ => {}
        }
        if !first && KEEP_BREAK_BEFORE.contains(&kind) && trivia::newlines_before(&el) > 0 {
            p.newline();
        } else if !first && !tight.contains(&kind) {
            p.space();
        }
        first = false;
        match &el {
            NodeOrToken::Node(child) => node(p, child),
            NodeOrToken::Token(t) => p.token(t.text()),
        }
        if matches!(kind, SyntaxKind::ATTR | SyntaxKind::DOC_COMMENT) {
            p.newline();
        }
    }
}
