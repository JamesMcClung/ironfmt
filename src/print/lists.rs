//! Comma-separated lists: the trailing comma decides the layout.
//!
//! - trailing comma (or a comment inside) → one item per line, delimiters on
//!   their own lines; commas stay exactly as written (a comment-forced explode
//!   leaves the last item without one);
//! - otherwise → all on one line.
//!
//! Exceptions: a 1-tuple's required comma (`(a,)`) is not a signal, and
//! record lists ending in `..base` / `..` (where no trailing comma is
//! allowed) explode iff the author broke a line inside the braces.
//!
//! Items lay themselves out with the printer's current indent, so an
//! exploded item inside a one-line list "hugs" the enclosing delimiters.

use ra_ap_syntax::{NodeOrToken, SyntaxElement, SyntaxKind, SyntaxNode};

use super::{node, trivia};
use crate::printer::Printer;

const OPENERS: &[SyntaxKind] =
    &[SyntaxKind::L_PAREN, SyntaxKind::L_BRACK, SyntaxKind::L_CURLY, SyntaxKind::L_ANGLE, SyntaxKind::PIPE];
const CLOSERS: &[SyntaxKind] =
    &[SyntaxKind::R_PAREN, SyntaxKind::R_BRACK, SyntaxKind::R_CURLY, SyntaxKind::R_ANGLE, SyntaxKind::PIPE];

/// Lists whose required 1-element comma (`(a,)`) is not a layout signal.
const TUPLES: &[SyntaxKind] = &[SyntaxKind::TUPLE_EXPR, SyntaxKind::TUPLE_PAT, SyntaxKind::TUPLE_TYPE];

/// Brace-delimited lists that are padded on one line (`S { a, b }`) and may
/// end in `..base` / `..`, after which no trailing comma is allowed.
const RECORDS: &[SyntaxKind] = &[SyntaxKind::RECORD_EXPR_FIELD_LIST, SyntaxKind::RECORD_PAT_FIELD_LIST];

pub(crate) fn comma_list(p: &mut Printer, n: &SyntaxNode) {
    let elements: Vec<SyntaxElement> = n.children_with_tokens().collect();
    let is_token_of = |el: &SyntaxElement, kinds: &[SyntaxKind]| el.as_token().is_some_and(|t| kinds.contains(&t.kind()));
    let Some(open_at) = elements.iter().position(|el| is_token_of(el, OPENERS)) else {
        return super::verbatim::node(p, n);
    };
    let close_at = elements
        .iter()
        .rposition(|el| is_token_of(el, CLOSERS))
        .filter(|&i| i > open_at)
        .unwrap_or(elements.len());
    let inner = &elements[open_at + 1..close_at];
    let explode = explodes(n, inner);
    let empty = inner.iter().all(|el| el.kind() == SyntaxKind::WHITESPACE);
    let pad = RECORDS.contains(&n.kind()) && !explode && !empty;

    // Anything before the open delimiter (`Some`, `::`) is printed tight.
    print_tight(p, &elements[..open_at]);
    p.token(&elements[open_at].to_string());
    let open = explode.then(|| p.open(p.line_indent()));
    if pad {
        p.space();
    }

    let mut after_dot2 = false;
    // One-line lists put the space before the next item, not after the comma,
    // so a 1-tuple prints `(a,)`.
    let mut after_comma = false;
    for el in inner {
        match el {
            NodeOrToken::Node(item) => {
                if after_dot2 {
                    after_dot2 = false;
                } else if explode {
                    p.newline();
                } else if after_comma {
                    p.space();
                }
                after_comma = false;
                node(p, item);
            }
            NodeOrToken::Token(t) => match t.kind() {
                SyntaxKind::WHITESPACE => {}
                SyntaxKind::COMMENT => trivia::comment(p, t),
                // Commas are printed exactly as written: Iron never adds one.
                SyntaxKind::COMMA => {
                    p.token(",");
                    after_comma = true;
                }
                // `..base`: the `..` starts an item; the base follows tight.
                SyntaxKind::DOT2 => {
                    if explode {
                        p.newline();
                    } else if after_comma {
                        p.space();
                    }
                    after_comma = false;
                    p.token("..");
                    after_dot2 = true;
                }
                // `[x; n]`
                SyntaxKind::SEMICOLON => {
                    p.token(";");
                    p.space();
                }
                _ => p.token(t.text()),
            },
        }
    }

    match elements.get(close_at) {
        Some(close) => {
            if pad {
                p.space();
            }
            match open {
                Some(o) => p.close(o, Some(&close.to_string())),
                None => p.token(&close.to_string()),
            }
            print_tight(p, &elements[close_at + 1..]);
        }
        None => {
            if let Some(o) = open {
                p.close(o, None);
            }
        }
    }
}

fn print_tight(p: &mut Printer, elements: &[SyntaxElement]) {
    for el in elements {
        match el {
            NodeOrToken::Node(child) => node(p, child),
            NodeOrToken::Token(t) if t.kind() == SyntaxKind::COMMENT => trivia::comment(p, t),
            NodeOrToken::Token(t) if t.kind().is_trivia() => {}
            NodeOrToken::Token(t) => p.token(t.text()),
        }
    }
}

fn explodes(n: &SyntaxNode, inner: &[SyntaxElement]) -> bool {
    if inner.iter().any(|el| el.kind() == SyntaxKind::COMMENT) {
        return true;
    }
    let has_rest = inner.iter().any(|el| matches!(el.kind(), SyntaxKind::DOT2 | SyntaxKind::REST_PAT));
    if RECORDS.contains(&n.kind()) && has_rest {
        return inner.iter().any(|el| el.kind() == SyntaxKind::WHITESPACE && el.to_string().contains('\n'));
    }
    let trailing_comma = inner.iter().filter(|el| !el.kind().is_trivia()).last().is_some_and(|el| el.kind() == SyntaxKind::COMMA);
    let items = inner.iter().filter(|el| el.as_node().is_some()).count();
    trailing_comma && !(TUPLES.contains(&n.kind()) && items == 1)
}
