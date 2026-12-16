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
        let receiver = spine.last().unwrap().first_child().expect("chain node has a receiver");
        if CHAIN_KINDS.contains(&receiver.kind()) {
            spine.push(receiver);
        } else {
            break receiver;
        }
    };
    node(p, &root);

    let mut indented = false;
    let mut break_line = |p: &mut Printer| {
        if !indented {
            p.indent();
            indented = true;
        }
        p.newline();
    };
    for link in spine.iter().rev() {
        for el in link.children_with_tokens().skip_while(|el| el.as_node().is_none()).skip(1) {
            match &el {
                NodeOrToken::Node(child) => node(p, child),
                NodeOrToken::Token(t) => match t.kind() {
                    SyntaxKind::WHITESPACE => {}
                    SyntaxKind::COMMENT => {
                        if trivia::newlines_before(&el) > 0 {
                            break_line(p);
                        }
                        trivia::comment(p, t);
                    }
                    SyntaxKind::DOT => {
                        if trivia::newlines_before(&el) > 0 {
                            break_line(p);
                        }
                        p.token(".");
                    }
                    _ => p.token(t.text()),
                },
            }
        }
    }
    if indented {
        p.dedent();
    }
}
