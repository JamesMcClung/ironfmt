//! Emit a node exactly as written, shifting its continuation lines by the
//! change in indentation of the line it starts on (source vs. output). Only whitespace tokens
//! are touched, so string literals and comments stay byte-identical.

use std::cell::RefCell;
use std::collections::HashMap;

use ra_ap_syntax::{SyntaxKind, SyntaxNode, SyntaxToken};

use crate::printer::Printer;

pub(crate) fn node(p: &mut Printer, n: &SyntaxNode) {
    // Measured only on reaching a line break: `line_indent` scans back
    // through the source line, which on a one-line file is the whole file.
    let start = p.line_indent();
    let mut delta = None;
    for tok in n.descendants_with_tokens().filter_map(|e| e.into_token()) {
        let text = tok.text();
        if tok.kind() == SyntaxKind::WHITESPACE && text.contains('\n') {
            let delta = *delta.get_or_insert_with(|| start as isize - line_indent(n.first_token()) as isize);
            let (breaks, trailing) = text.rsplit_once('\n').unwrap();
            let newlines = breaks.matches('\n').count() + 1;
            let width = (width(trailing) as isize + delta).max(0) as usize;
            p.raw(&format!("{}{}", "\n".repeat(newlines), " ".repeat(width)));
        } else {
            p.raw(text);
        }
    }
}

/// Indentation width of the source line containing `tok`. The line may
/// start inside a multi-line string or comment; its leading whitespace is
/// measured the same way `Printer::line_indent` does.
pub(crate) fn line_indent(tok: Option<SyntaxToken>) -> usize {
    let Some(tok) = tok else { return 0 };
    let root = tok.parent_ancestors().last().expect("token has a parent");
    let offset = usize::from(tok.text_range().start());
    LINES.with_borrow_mut(|lines| {
        let (text, starts) = lines.entry(root).or_insert_with_key(|root| {
            let text = root.text().to_string();
            let starts = std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect();
            (text, starts)
        });
        let line_start = starts[starts.partition_point(|&s| s <= offset) - 1];
        let line = &text[line_start..offset];
        width(&line[..line.len() - line.trim_start_matches([' ', '\t']).len()])
    })
}

thread_local! {
    /// Each tree's text and line start offsets: walking back to the line
    /// start token by token is quadratic on one-line files.
    static LINES: RefCell<HashMap<SyntaxNode, (String, Vec<usize>)>> = Default::default();
}

pub(crate) fn reset_cache() {
    LINES.with_borrow_mut(|c| c.clear());
}

/// Column width of leading whitespace, tabs counting as 4.
fn width(ws: &str) -> usize {
    ws.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum()
}
