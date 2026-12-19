//! Attributes. `#[rustfmt::skip]` (or the legacy
//! `#[cfg_attr(rustfmt, rustfmt::skip)]`), outer on a node or inner in a
//! body, leaves that node exactly as written, as rustfmt does.

use ra_ap_syntax::{SyntaxKind, SyntaxNode};

/// Whether `n` carries a skip attribute as a direct child: an outer
/// attribute on an item, field or statement, or an inner one in a body.
pub(crate) fn skipped(n: &SyntaxNode) -> bool {
    n.children().filter(|c| c.kind() == SyntaxKind::ATTR).any(|attr| {
        let text: String = attr.text().to_string().chars().filter(|c| !c.is_whitespace()).collect();
        let meta = text.trim_start_matches('#').trim_start_matches('!');
        matches!(meta, "[rustfmt::skip]" | "[cfg_attr(rustfmt,rustfmt::skip)]")
    })
}
