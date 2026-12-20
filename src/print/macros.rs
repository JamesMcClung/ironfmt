//! Standard macros whose contents are ordinary arguments (`println!`,
//! `format!`, `assert_eq!`, …) or an array (`vec![…]`) follow the comma
//! rule. The contents are parsed as a call's argument list (or an array) in a
//! separate tree and printed from there; anything else stays verbatim.

use std::cell::RefCell;
use std::collections::HashMap;

use ra_ap_syntax::{AstNode, Edition, NodeOrToken, SourceFile, SyntaxKind, SyntaxNode, TextRange, TextSize};

use super::{node, tree_id, trivia, verbatim, with_tree};
use crate::printer::Printer;

const STANDARD: &[&str] = &[
    "assert",
    "assert_eq",
    "assert_ne",
    "dbg",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "eprint",
    "eprintln",
    "format",
    "format_args",
    "panic",
    "print",
    "println",
    "todo",
    "unimplemented",
    "unreachable",
    "vec",
    "write",
    "writeln",
];

pub(crate) fn call(p: &mut Printer, n: &SyntaxNode) {
    let Some((id, args)) = parsed(n) else {
        return verbatim::node(p, n);
    };
    for el in n.children_with_tokens() {
        match &el {
            NodeOrToken::Token(t) if t.kind() == SyntaxKind::WHITESPACE => {}
            NodeOrToken::Token(t) if t.kind() == SyntaxKind::COMMENT => trivia::comment(p, t),
            NodeOrToken::Token(t) => p.token(t.text()),
            NodeOrToken::Node(tt) if tt.kind() == SyntaxKind::TOKEN_TREE => with_tree(id, || node(p, &args)),
            NodeOrToken::Node(child) => {
                node(p, child);
                // An item-level macro's attributes and doc comments get
                // their own lines, as on any item.
                if matches!(child.kind(), SyntaxKind::ATTR | SyntaxKind::DOC_COMMENT) {
                    p.newline();
                }
            }
        }
    }
}

/// The macro's token tree parsed as an argument list or array, if it is a
/// standard macro and its text parses to exactly that.
fn parse_args(n: &SyntaxNode) -> Option<SyntaxNode> {
    let path = n.children().find(|c| c.kind() == SyntaxKind::PATH)?;
    let name = path.text().to_string();
    let name = name.rsplit("::").next()?.trim();
    if !STANDARD.contains(&name) {
        return None;
    }
    let tt = n.children().find(|c| c.kind() == SyntaxKind::TOKEN_TREE)?;
    match tt.first_token()?.kind() {
        SyntaxKind::L_PAREN => reparse(&tt, "fn f() { __iron", SyntaxKind::ARG_LIST),
        SyntaxKind::L_BRACK if name == "vec" => reparse(&tt, "fn f() { ", SyntaxKind::ARRAY_EXPR),
        _ => None,
    }
}

/// `tt` parsed in a separate tree as a `kind` node right after `prefix`
/// (inside a function body), if it parses without errors to exactly its
/// own text.
pub(crate) fn reparse(tt: &SyntaxNode, prefix: &str, kind: SyntaxKind) -> Option<SyntaxNode> {
    let text = tt.text().to_string();
    // The synthetic first line gets the original line's indentation, so
    // verbatim parts inside re-indent relative to the same column.
    let indent = " ".repeat(verbatim::line_indent(tt.first_token()));
    let parse = SourceFile::parse(&format!("{indent}{prefix}{text}; }}"), Edition::Edition2024);
    if !parse.errors().is_empty() {
        return None;
    }
    let start = TextSize::of(indent.as_str()) + TextSize::of(prefix);
    let found = parse
        .tree()
        .syntax()
        .descendants()
        .find(|d| d.kind() == kind && d.text_range().start() == start)?;
    (found.text() == text.as_str()).then_some(found)
}

thread_local! {
    /// Reparsed contents per (enclosing tree, node range), with the id of
    /// their tree. Rendering a subtree twice (one-line checks) must reuse
    /// the same tree, so the per-file caches keyed by tree id and range hit.
    static PARSED: RefCell<HashMap<(u32, TextRange), Option<(u32, SyntaxNode)>>> = Default::default();
}

fn parsed(n: &SyntaxNode) -> Option<(u32, SyntaxNode)> {
    cached(n, parse_args)
}

/// `parse(n)`, once per node per file, with a fresh tree id for the result.
pub(crate) fn cached(n: &SyntaxNode, parse: impl FnOnce(&SyntaxNode) -> Option<SyntaxNode>) -> Option<(u32, SyntaxNode)> {
    let key = (tree_id(), n.text_range());
    if let Some(known) = PARSED.with_borrow(|c| c.get(&key).cloned()) {
        return known;
    }
    let result = parse(n).map(|args| (PARSED.with_borrow(|c| c.len()) as u32 + 1, args));
    PARSED.with_borrow_mut(|c| c.insert(key, result.clone()));
    result
}

pub(crate) fn reset_cache() {
    PARSED.with_borrow_mut(|c| c.clear());
}
