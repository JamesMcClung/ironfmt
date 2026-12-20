//! Blocks and statements.

use ra_ap_syntax::{AstNode, NodeOrToken, SyntaxElement, SyntaxKind, SyntaxNode, TextRange};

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
    if let Some(only) = one_line_body(n) {
        p.token("{");
        p.space();
        match &only {
            NodeOrToken::Node(expr) => node(p, expr),
            NodeOrToken::Token(comment) => p.token(comment.text()),
        }
        p.space();
        p.token("}");
        return;
    }
    let mut first = true;
    let mut open = None;
    // A `/* c */` right before a statement, on the same line, starts its
    // line; so does one right after `{`.
    let mut comment_leads = false;
    for el in n.children_with_tokens() {
        match &el {
            NodeOrToken::Node(child) => {
                if !std::mem::take(&mut comment_leads) {
                    line_before(p, &el, &mut first);
                }
                node(p, child);
            }
            NodeOrToken::Token(t) => match t.kind() {
                SyntaxKind::WHITESPACE => {}
                SyntaxKind::COMMENT => {
                    let el = SyntaxElement::from(t.clone());
                    let next = trivia::sibling(&el, SyntaxElement::next_sibling_or_token);
                    let prev = trivia::sibling(&el, SyntaxElement::prev_sibling_or_token);
                    let after_open = prev.is_some_and(|el| el.kind() == SyntaxKind::L_CURLY);
                    if !trivia::ends_line(t) && (after_open || next.is_some_and(|el| el.as_node().is_some())) {
                        p.newline();
                        comment_leads = true;
                    }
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

/// Line break before a statement: no blank line directly after `{`, none
/// before a comment that trails the previous line.
fn line_before(p: &mut Printer, el: &SyntaxElement, first: &mut bool) {
    if el.as_node().is_some_and(trivia::starts_with_trailing_comment) {
        // `x; // c` is attached to the next item; the comment stays put.
    } else if *first {
        p.newline();
    } else {
        trivia::separator(p, el);
    }
    *first = false;
}

/// A block the author wrote on one line holding a single expression (or only
/// a block comment) stays on one line (`|x| { x + 1 }`, `A => { /* no op */ }`,
/// `if a { 1 } else { 2 }`); returns that expression or comment. Function and loop bodies and statement blocks never
/// qualify; an if/else chain qualifies only as a whole.
fn one_line_body(n: &SyntaxNode) -> Option<SyntaxElement> {
    let block = n.parent().filter(|b| b.kind() == SyntaxKind::BLOCK_EXPR)?;
    let owner = block.parent()?;
    match owner.kind() {
        SyntaxKind::CLOSURE_EXPR | SyntaxKind::MATCH_ARM | SyntaxKind::LET_ELSE => {
            if n.text().contains_char('\n') {
                return None;
            }
        }
        SyntaxKind::IF_EXPR => {
            let top = owner
                .ancestors()
                .take_while(|a| a.kind() == SyntaxKind::IF_EXPR)
                .last()
                .unwrap_or(owner);
            if top.text().contains_char('\n') || !if_chain_blocks(&top).all(|b| single_expr(&b).is_some()) {
                return None;
            }
        }
        // Bodies of functions and loops, and blocks standing as statements
        // (or a block's tail), always explode.
        SyntaxKind::FN
        | SyntaxKind::LOOP_EXPR
        | SyntaxKind::WHILE_EXPR
        | SyntaxKind::FOR_EXPR
        | SyntaxKind::STMT_LIST
        | SyntaxKind::EXPR_STMT => return None,
        // Any other block is an operand (`let a = unsafe { *p };`,
        // `Foo<{ N + 1 }>`, `f(async { x })`): the one-line rule applies.
        _ => {
            if n.text().contains_char('\n') {
                return None;
            }
        }
    }
    single_expr(n)
}

/// The statement lists of every block in an if/else chain.
fn if_chain_blocks(top: &SyntaxNode) -> impl Iterator<Item = SyntaxNode> {
    std::iter::successors(Some(top.clone()), |i| i.children().find(|c| c.kind() == SyntaxKind::IF_EXPR))
        .flat_map(|i| i.children().filter(|c| c.kind() == SyntaxKind::BLOCK_EXPR).collect::<Vec<_>>())
        .filter_map(|b| b.children().find(|c| c.kind() == SyntaxKind::STMT_LIST))
}

/// The single expression of a statement list, if that's all it holds and
/// Iron prints it on one line, or its only element, a block comment.
fn single_expr(stmts: &SyntaxNode) -> Option<SyntaxElement> {
    let mut inner = stmts.children_with_tokens().filter(|el| {
        !matches!(el.kind(), SyntaxKind::WHITESPACE | SyntaxKind::L_CURLY | SyntaxKind::R_CURLY)
    });
    let only = inner.next()?;
    if inner.next().is_some() {
        return None;
    }
    match &only {
        NodeOrToken::Token(t) => (t.kind() == SyntaxKind::COMMENT && t.text().starts_with("/*")).then_some(only),
        NodeOrToken::Node(n) => {
            let is_statement = matches!(n.kind(), SyntaxKind::LET_STMT | SyntaxKind::EXPR_STMT)
                || ra_ap_syntax::ast::Item::can_cast(n.kind());
            (!is_statement && prints_on_one_line(n)).then_some(only)
        }
    }
}

/// Whether Iron itself keeps `n` on one line (a trailing comma, statement
/// block or attribute inside would break it, and the block must explode
/// too, or the next run would see the break and explode it then).
fn prints_on_one_line(n: &SyntaxNode) -> bool {
    let key = (super::tree_id(), n.text_range(), n.kind());
    if let Some(&known) = ONE_LINE_CACHE.with_borrow(|c| c.get(&key).copied()).as_ref() {
        return known;
    }
    let mut scratch = Printer::new();
    node(&mut scratch, n);
    let one_line = !scratch.finish().trim_end().contains('\n');
    ONE_LINE_CACHE.with_borrow_mut(|c| c.insert(key, one_line));
    one_line
}

thread_local! {
    /// `prints_on_one_line` results for the file being formatted. Nested
    /// one-line checks render subtrees repeatedly; without this, nesting
    /// depth costs exponential time. Whether a node breaks doesn't depend on
    /// where it is printed, so results are reusable within one file.
    static ONE_LINE_CACHE: std::cell::RefCell<std::collections::HashMap<(u32, TextRange, SyntaxKind), bool>> =
        Default::default();
}

/// Forget cached results; call before formatting a new file.
pub(crate) fn reset_cache() {
    ONE_LINE_CACHE.with_borrow_mut(|c| c.clear());
}
