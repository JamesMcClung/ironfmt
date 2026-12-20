//! Emit a node exactly as written, shifting its continuation lines by the
//! change in indentation of the line it starts on (source vs. output). Only whitespace tokens
//! are touched, so string literals and comments stay byte-identical.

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

/// Indentation width of the source line containing `tok`.
pub(crate) fn line_indent(tok: Option<SyntaxToken>) -> usize {
    let mut cur = tok.and_then(|t| t.prev_token());
    while let Some(t) = cur {
        let prev = t.prev_token();
        if let Some((_, after)) = t.text().rsplit_once('\n') {
            // The line may start inside a multi-line string or comment; measure
            // its leading whitespace the same way `Printer::line_indent` does.
            let leading = after.len() - after.trim_start_matches([' ', '\t']).len();
            return width(&after[..leading]);
        }
        if prev.is_none() && t.kind() == SyntaxKind::WHITESPACE {
            // Whitespace at the very start of the file indents the first line.
            return width(t.text());
        }
        cur = prev;
    }
    0
}

/// Column width of leading whitespace, tabs counting as 4.
fn width(ws: &str) -> usize {
    ws.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum()
}
