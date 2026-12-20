//! Tree walk: dispatches each syntax node to its printer. Kinds without a
//! printer are emitted verbatim (re-indented only).

mod attrs;
mod blocks;
mod chains;
mod exprs;
mod items;
mod lex;
mod lists;
mod macros;
mod matches;
mod ops;
mod trivia;
mod types;
mod verbatim;

use ra_ap_syntax::{AstNode, NodeOrToken, SourceFile, SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken};

use crate::printer::Printer;

pub(crate) fn print_file(file: &SourceFile) -> String {
    blocks::reset_cache();
    lists::reset_cache();
    macros::reset_cache();
    verbatim::reset_cache();
    if attrs::skipped(file.syntax()) {
        return file.syntax().text().to_string();
    }
    let mut p = Printer::new();
    items::source_file(&mut p, file.syntax());
    p.finish()
}

pub(crate) fn node(p: &mut Printer, n: &SyntaxNode) {
    if attrs::skipped(n) {
        return verbatim::node(p, n);
    }
    match n.kind() {
        SyntaxKind::FN => items::fn_(p, n),
        SyntaxKind::BLOCK_EXPR
        | SyntaxKind::RET_TYPE
        | SyntaxKind::CLOSURE_EXPR
        | SyntaxKind::IF_EXPR
        | SyntaxKind::WHILE_EXPR
        | SyntaxKind::LET_EXPR
        | SyntaxKind::MATCH_EXPR
        | SyntaxKind::MATCH_GUARD
        | SyntaxKind::LOOP_EXPR
        | SyntaxKind::FOR_EXPR
        | SyntaxKind::BREAK_EXPR
        | SyntaxKind::CONTINUE_EXPR
        | SyntaxKind::RETURN_EXPR => spaced(p, n, &[]),
        SyntaxKind::ARG_LIST
        | SyntaxKind::PARAM_LIST
        | SyntaxKind::TUPLE_EXPR
        | SyntaxKind::ARRAY_EXPR
        | SyntaxKind::TUPLE_PAT
        | SyntaxKind::SLICE_PAT
        | SyntaxKind::TUPLE_STRUCT_PAT
        | SyntaxKind::RECORD_EXPR_FIELD_LIST
        | SyntaxKind::RECORD_PAT_FIELD_LIST
        | SyntaxKind::GENERIC_PARAM_LIST
        | SyntaxKind::GENERIC_ARG_LIST
        | SyntaxKind::TUPLE_TYPE
        | SyntaxKind::RECORD_FIELD_LIST
        | SyntaxKind::TUPLE_FIELD_LIST
        | SyntaxKind::VARIANT_LIST
        | SyntaxKind::USE_TREE_LIST => lists::comma_list(p, n),
        SyntaxKind::STRUCT
        | SyntaxKind::ENUM
        | SyntaxKind::UNION
        | SyntaxKind::IMPL
        | SyntaxKind::TRAIT
        | SyntaxKind::MODULE
        | SyntaxKind::EXTERN_BLOCK
        | SyntaxKind::USE
        | SyntaxKind::CONST
        | SyntaxKind::STATIC
        | SyntaxKind::TYPE_ALIAS
        | SyntaxKind::RECORD_FIELD
        | SyntaxKind::TUPLE_FIELD
        | SyntaxKind::VARIANT => items::item(p, n),
        SyntaxKind::USE_TREE => items::use_tree(p, n),
        SyntaxKind::MACRO_CALL => macros::call(p, n),
        SyntaxKind::ATTR | SyntaxKind::PATH_META | SyntaxKind::UNSAFE_META => attrs::attr(p, n),
        SyntaxKind::TOKEN_TREE_META => attrs::token_tree_meta(p, n),
        SyntaxKind::KEY_VALUE_META | SyntaxKind::CFG_ATOM => spaced(p, n, &[]),
        SyntaxKind::CFG_META | SyntaxKind::CFG_ATTR_META | SyntaxKind::CFG_COMPOSITE => lists::comma_list(p, n),
        SyntaxKind::MACRO_EXPR
        | SyntaxKind::CAST_EXPR
        | SyntaxKind::LET_ELSE
        | SyntaxKind::CONST_ARG
        | SyntaxKind::IDENT_PAT
        | SyntaxKind::BOX_PAT => spaced(p, n, &[]),
        SyntaxKind::RECORD_EXPR_FIELD | SyntaxKind::RECORD_PAT_FIELD => spaced(p, n, &[SyntaxKind::COLON]),
        SyntaxKind::PAREN_EXPR => exprs::paren(p, n),
        kind if types::KINDS.contains(&kind) => types::glued(p, n),
        SyntaxKind::TYPE_BOUND_LIST => types::bounds(p, n),
        SyntaxKind::WHERE_CLAUSE => types::where_clause(p, n),
        SyntaxKind::PARENTHESIZED_ARG_LIST => lists::comma_list(p, n),
        SyntaxKind::ITEM_LIST | SyntaxKind::ASSOC_ITEM_LIST | SyntaxKind::EXTERN_ITEM_LIST => {
            blocks::stmt_list(p, n)
        }
        SyntaxKind::RECORD_EXPR | SyntaxKind::RECORD_PAT => spaced(p, n, &[]),
        kind if chains::CHAIN_KINDS.contains(&kind) => chains::chain(p, n),
        SyntaxKind::BIN_EXPR => ops::binary(p, n),
        SyntaxKind::MATCH_ARM_LIST => blocks::stmt_list(p, n),
        SyntaxKind::MATCH_ARM => matches::arm(p, n),
        SyntaxKind::OR_PAT => ops::or_pat(p, n),
        SyntaxKind::STMT_LIST => blocks::stmt_list(p, n),
        SyntaxKind::LET_STMT => blocks::let_stmt(p, n),
        SyntaxKind::EXPR_STMT => blocks::expr_stmt(p, n),
        _ => verbatim::node(p, n),
    }
}

/// Kinds where the author's line break before them is kept (e.g. `else` of a
/// let-else after a multi-line initializer, rustfmt's `where` on its own
/// line, a statement's `;` after a method chain). A break after a `where`
/// clause (before the body) is kept too.
const KEEP_BREAK_BEFORE: &[SyntaxKind] =
    &[SyntaxKind::LET_ELSE, SyntaxKind::WHERE_CLAUSE, SyntaxKind::SEMICOLON];

/// Print children separated by single spaces, except before the kinds in
/// `tight`. Attributes and doc comments go on their own lines; comments stay
/// where the author put them.
fn spaced(p: &mut Printer, n: &SyntaxNode, tight: &[SyntaxKind]) {
    let mut first = true;
    let mut prev = None;
    let mut exploded_where = false;
    let mut start_lines = 0;
    // Set once a comment breaks the line mid-node: the rest indents one level.
    let mut continuation = None;
    for el in n.children_with_tokens() {
        let kind = el.kind();
        match &el {
            NodeOrToken::Token(t) if kind == SyntaxKind::WHITESPACE => continue,
            NodeOrToken::Token(t) if kind == SyntaxKind::COMMENT => {
                let breaks = trivia::ends_line(t) || trivia::newlines_before(&el) > 0;
                if continuation.is_none() && breaks && prev.is_some_and(|k| !is_attr(k)) && continues(&el) {
                    continuation = Some(p.open(p.line_indent()));
                }
                trivia::comment(p, t);
                continue;
            }
            _ => {}
        }
        if let Some(o) = continuation.take_if(|_| !continues_at(&el)) {
            p.close(o, None);
        }
        let keep_break = KEEP_BREAK_BEFORE.contains(&kind) || prev == Some(SyntaxKind::WHERE_CLAUSE);
        // rustfmt 2024: after a condition/scrutinee spanning lines, `{` starts
        // its own line — unless the last line is only closers (`) {`).
        let brace_after_long_condition = matches!(
            (n.kind(), kind),
            (SyntaxKind::IF_EXPR | SyntaxKind::WHILE_EXPR | SyntaxKind::FOR_EXPR, SyntaxKind::BLOCK_EXPR)
                | (SyntaxKind::MATCH_EXPR, SyntaxKind::MATCH_ARM_LIST)
        ) && prev != Some(SyntaxKind::ELSE_KW)
            && p.lines() > start_lines
            && !p.line_is_only_closers();
        // After an exploded `where` clause, `{` starts its own line.
        let brace_after_where = exploded_where && kind != SyntaxKind::SEMICOLON;
        if brace_after_long_condition
            || brace_after_where
            || (!first && keep_break && trivia::newlines_before(&el) > 0)
        {
            p.newline();
        } else if !first && !tight.contains(&kind) && !(n.kind() == SyntaxKind::IMPL && prev == Some(SyntaxKind::BANG)) {
            p.space();
        }
        first = false;
        prev = Some(kind);
        exploded_where = el.as_node().is_some_and(|w| w.kind() == SyntaxKind::WHERE_CLAUSE && types::where_explodes(w));
        match &el {
            NodeOrToken::Node(child) => node(p, child),
            NodeOrToken::Token(t) => p.token(t.text()),
        }
        if matches!(kind, SyntaxKind::IF_KW | SyntaxKind::WHILE_KW | SyntaxKind::FOR_KW | SyntaxKind::MATCH_KW) {
            // The condition starts here; lines before don't count.
            start_lines = p.lines();
        }
        // Attributes on items/statements get their own line; on a closure
        // (an expression, often inside an argument list) they stay inline,
        // as on a field of a one-line field list.
        if is_attr(kind) && !attrs_inline(n) && !trivia::trailing_comment_after(&el) {
            p.newline();
        }
    }
    if let Some(o) = continuation {
        p.close(o, None);
    }
}

fn is_attr(kind: SyntaxKind) -> bool {
    matches!(kind, SyntaxKind::ATTR | SyntaxKind::DOC_COMMENT)
}

/// Whether what follows a comment continues the expression or signature
/// (`return // c` / `x`), so it indents one level.
fn continues(comment: &SyntaxElement) -> bool {
    trivia::sibling(comment, SyntaxElement::next_sibling_or_token).is_some_and(|el| continues_at(&el))
}

/// Whether `el` can be a continuation line. Bodies (`{`), `else`, and the
/// kinds whose own line the author's break already gives (`;`, `where`,
/// let-else) stay at the node's indent.
fn continues_at(el: &SyntaxElement) -> bool {
    !KEEP_BREAK_BEFORE.contains(&el.kind())
        && !first_token(el).is_some_and(|t| matches!(t.kind(), SyntaxKind::L_CURLY | SyntaxKind::ELSE_KW))
}

/// The first token of a node, or the token itself.
pub(crate) fn first_token(el: &SyntaxElement) -> Option<SyntaxToken> {
    match el {
        NodeOrToken::Node(n) => n.first_token(),
        NodeOrToken::Token(t) => Some(t.clone()),
    }
}

/// The last token of a node, or the token itself.
pub(crate) fn last_token(el: &SyntaxElement) -> Option<SyntaxToken> {
    match el {
        NodeOrToken::Node(n) => n.last_token(),
        NodeOrToken::Token(t) => Some(t.clone()),
    }
}

fn attrs_inline(n: &SyntaxNode) -> bool {
    match n.kind() {
        SyntaxKind::CLOSURE_EXPR => true,
        SyntaxKind::RECORD_FIELD
        | SyntaxKind::TUPLE_FIELD
        | SyntaxKind::VARIANT
        | SyntaxKind::RECORD_EXPR_FIELD
        | SyntaxKind::RECORD_PAT_FIELD => lists::field_attrs_inline(n),
        _ => false,
    }
}

thread_local! {
    /// Which tree is being printed: 0 for the file, others for macro
    /// contents parsed separately. Per-file caches key on it, since ranges
    /// in different trees overlap.
    static TREE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

pub(crate) fn tree_id() -> u32 {
    TREE.get()
}

pub(crate) fn with_tree<R>(id: u32, f: impl FnOnce() -> R) -> R {
    let outer = TREE.replace(id);
    let result = f();
    TREE.set(outer);
    result
}
