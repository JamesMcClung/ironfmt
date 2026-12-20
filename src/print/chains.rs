//! Method chains (calls, fields, `.await`, `?`, indexing, calls on results).
//!
//! The author decides every line break before a `.`; none are added. The
//! first kept break indents the rest of the chain one level, so lists
//! exploded inside a link and chains nested in arguments indent from the
//! right line.

use ra_ap_syntax::{NodeOrToken, SyntaxKind, SyntaxNode};

use super::{node, trivia};
use crate::printer::Printer;

pub(crate) const CHAIN_KINDS: &[SyntaxKind] = &[
    SyntaxKind::METHOD_CALL_EXPR,
    SyntaxKind::FIELD_EXPR,
    SyntaxKind::TRY_EXPR,
    SyntaxKind::AWAIT_EXPR,
    SyntaxKind::INDEX_EXPR,
    SyntaxKind::CALL_EXPR,
];

pub(crate) fn chain(p: &mut Printer, n: &SyntaxNode) {
    // Spine from outermost to innermost; each link's receiver is its first child node.
    let mut spine = vec![n.clone()];
    let root = loop {
        let receiver = receiver(spine.last().unwrap());
        if CHAIN_KINDS.contains(&receiver.kind()) {
            spine.push(receiver);
        } else {
            break receiver;
        }
    };
    // Outer attributes (`#[cfg(x)] a.b()`) and comments around them come
    // first; each attribute starts a line, and so does the expression.
    let mut leading = false;
    for link in &spine {
        let recv = receiver(link);
        for el in link.children_with_tokens().take_while(|el| el.as_node() != Some(&recv)) {
            match &el {
                NodeOrToken::Node(attr) => {
                    if leading {
                        p.newline();
                    }
                    node(p, attr);
                    leading = true;
                }
                NodeOrToken::Token(t) if t.kind() == SyntaxKind::COMMENT => {
                    trivia::comment(p, t);
                    leading = true;
                }
                NodeOrToken::Token(_) => {}
            }
        }
    }
    if leading {
        p.newline();
    }
    // Continuation lines indent from the line the chain starts on.
    let start_line = p.line_indent();
    node(p, &root);

    let mut open = None;
    let mut indent = |p: &mut Printer| {
        if open.is_none() {
            open = Some(p.open(start_line));
        }
    };
    for link in spine.iter().rev() {
        let recv = receiver(link);
        let after_receiver = link
            .children_with_tokens()
            .skip_while(|el| el.as_node() != Some(&recv))
            .skip(1);
        for el in after_receiver {
            match &el {
                NodeOrToken::Node(child) => node(p, child),
                NodeOrToken::Token(t) => match t.kind() {
                    SyntaxKind::WHITESPACE => {}
                    SyntaxKind::COMMENT => {
                        if trivia::newlines_before(&el) > 0 {
                            indent(p);
                            p.newline();
                        }
                        trivia::comment(p, t);
                        // What follows (`?`, `.b()`) is on a continuation line.
                        if trivia::ends_line(t) {
                            indent(p);
                        }
                    }
                    SyntaxKind::DOT => {
                        if trivia::newlines_before(&el) > 0 {
                            indent(p);
                            p.newline();
                        } else if t.prev_token().is_some_and(|w| w.kind() == SyntaxKind::WHITESPACE)
                            && t.prev_token().and_then(|w| w.prev_token()).is_some_and(|i| i.kind() == SyntaxKind::INT_NUMBER)
                        {
                            // `x.0 .0`: without the space, `0.0` lexes as a float.
                            p.space();
                        }
                        p.token(".");
                        if t.prev_token().is_some_and(|i| i.kind() == SyntaxKind::INT_NUMBER)
                            && t.next_token().is_some_and(|w| w.kind() == SyntaxKind::WHITESPACE)
                        {
                            // `x.0. 0`: without the space, `0.0` lexes as a float.
                            p.space();
                        }
                    }
                    _ => p.token(t.text()),
                },
            }
        }
    }
    if let Some(o) = open {
        p.close(o, None);
    }
}

/// A link's receiver: its first child node other than an attribute.
fn receiver(link: &SyntaxNode) -> SyntaxNode {
    link.children()
        .find(|c| c.kind() != SyntaxKind::ATTR)
        .expect("chain node has a receiver")
}
