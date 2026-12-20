//! Match arms. The arm list itself is laid out like a statement list (one
//! arm per line); commas after arms are kept exactly as written.

use ra_ap_syntax::{NodeOrToken, SyntaxKind, SyntaxNode};

use super::{node, trivia};
use crate::printer::Printer;

/// `attrs pat if guard => body,` — single spaces; the author's line break
/// after `=>` is kept, with the body one level in.
pub(crate) fn arm(p: &mut Printer, n: &SyntaxNode) {
    let mut first = true;
    let mut after_arrow = None; // Some(open) once `=>` is printed with a break after it
    let mut seen_arrow = false;
    let elements: Vec<_> = n.children_with_tokens().collect();
    for (i, el) in elements.iter().enumerate() {
        match el {
            NodeOrToken::Token(t) => match t.kind() {
                SyntaxKind::WHITESPACE => {}
                SyntaxKind::COMMENT => trivia::comment(p, t),
                SyntaxKind::FAT_ARROW => {
                    p.space();
                    p.token("=>");
                    seen_arrow = true;
                    let body_at = elements[i + 1..].iter().position(|e| e.as_node().is_some());
                    let broken = elements[i + 1..i + 1 + body_at.unwrap_or(0)]
                        .iter()
                        .any(|e| e.kind() == SyntaxKind::WHITESPACE && e.to_string().contains('\n'));
                    if broken {
                        after_arrow = Some(p.open(p.line_indent()));
                    }
                }
                _ => p.token(t.text()), // `,`
            },
            NodeOrToken::Node(child) => {
                if seen_arrow && after_arrow.is_some() {
                    p.newline();
                } else if !first {
                    p.space();
                }
                node(p, child);
                if child.kind() == SyntaxKind::ATTR && !trivia::trailing_comment_after(el) {
                    p.newline();
                }
                if seen_arrow && let Some(o) = after_arrow.take() {
                    p.close(o, None);
                }
            }
        }
        if !el.kind().is_trivia() {
            first = false;
        }
    }
}
