//! Comma-separated lists: the trailing comma decides the layout.
//!
//! - trailing comma (or a comment inside, unless it's an inline `/* … */`)
//!   → one item per line, delimiters on their own lines; commas stay exactly
//!   as written (a comment-forced explode leaves the last item without one);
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

const OPENERS: &[SyntaxKind] = &[
    SyntaxKind::L_PAREN,
    SyntaxKind::L_BRACK,
    SyntaxKind::L_CURLY,
    SyntaxKind::L_ANGLE,
    SyntaxKind::PIPE,
];
const CLOSERS: &[SyntaxKind] = &[
    SyntaxKind::R_PAREN,
    SyntaxKind::R_BRACK,
    SyntaxKind::R_CURLY,
    SyntaxKind::R_ANGLE,
    SyntaxKind::PIPE,
];

/// Lists whose required 1-element comma (`(a,)`) is not a layout signal.
const TUPLES: &[SyntaxKind] = &[SyntaxKind::TUPLE_EXPR, SyntaxKind::TUPLE_PAT, SyntaxKind::TUPLE_TYPE];

/// Brace-delimited lists that are padded on one line (`S { a, b }`) and may
/// end in `..base` / `..`, after which no trailing comma is allowed.
const RECORDS: &[SyntaxKind] = &[
    SyntaxKind::RECORD_EXPR_FIELD_LIST,
    SyntaxKind::RECORD_PAT_FIELD_LIST,
    SyntaxKind::RECORD_FIELD_LIST,
    SyntaxKind::VARIANT_LIST,
];

/// Field and variant lists of item definitions: when exploded, blank lines
/// between fields are kept (at most one).
const FIELD_LISTS: &[SyntaxKind] = &[SyntaxKind::RECORD_FIELD_LIST, SyntaxKind::TUPLE_FIELD_LIST, SyntaxKind::VARIANT_LIST];

/// Lists whose fields' attributes stay inline on one line, so an attribute
/// the author followed with a line break explodes them.
const ATTR_BREAK_LISTS: &[SyntaxKind] = &[
    SyntaxKind::RECORD_FIELD_LIST,
    SyntaxKind::TUPLE_FIELD_LIST,
    SyntaxKind::VARIANT_LIST,
    SyntaxKind::RECORD_EXPR_FIELD_LIST,
    SyntaxKind::RECORD_PAT_FIELD_LIST,
];

/// Indices of the open and close delimiters; the close index is
/// `elements.len()` if there is none (parse errors).
fn delimiters(elements: &[SyntaxElement]) -> Option<(usize, usize)> {
    let is_token_of = |el: &SyntaxElement, kinds: &[SyntaxKind]| el.as_token().is_some_and(|t| kinds.contains(&t.kind()));
    let open_at = elements.iter().position(|el| is_token_of(el, OPENERS))?;
    let close_at = elements
        .iter()
        .rposition(|el| is_token_of(el, CLOSERS))
        .filter(|&i| i > open_at)
        .unwrap_or(elements.len());
    Some((open_at, close_at))
}

/// Whether a field's attributes stay on its line: only inside a field list
/// that doesn't explode.
/// Cached per list (keyed by its range): deciding per field is quadratic.
pub(crate) fn field_attrs_inline(field: &SyntaxNode) -> bool {
    let Some(list) = field.parent() else { return false };
    let key = (super::tree_id(), list.text_range());
    if let Some(inline) = INLINE_CACHE.with(|c| c.borrow().get(&key).copied()) {
        return inline;
    }
    let elements: Vec<SyntaxElement> = list.children_with_tokens().collect();
    let inline = match delimiters(&elements) {
        Some((open_at, close_at)) => !explodes(&list, &elements[open_at + 1..close_at]),
        None => false,
    };
    INLINE_CACHE.with(|c| c.borrow_mut().insert(key, inline));
    inline
}

thread_local! {
    static INLINE_CACHE: std::cell::RefCell<std::collections::HashMap<(u32, ra_ap_syntax::TextRange), bool>> =
        Default::default();
}

pub(crate) fn reset_cache() {
    INLINE_CACHE.with(|c| c.borrow_mut().clear());
}

pub(crate) fn comma_list(p: &mut Printer, n: &SyntaxNode) {
    let elements: Vec<SyntaxElement> = n.children_with_tokens().collect();
    let Some((open_at, close_at)) = delimiters(&elements) else {
        return super::verbatim::node(p, n);
    };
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
    // A `/* c */` right before an item, on the same line, starts the item's line.
    let mut comment_leads_item = false;
    for el in inner {
        match el {
            NodeOrToken::Node(item) => {
                if after_dot2 {
                    after_dot2 = false;
                } else if comment_leads_item {
                    comment_leads_item = false;
                } else if explode && trivia::starts_with_trailing_comment(item) {
                    // The parser attaches `a, // c` to the next item; the
                    // comment stays on the line it trails.
                } else if explode && FIELD_LISTS.contains(&n.kind()) {
                    trivia::separator(p, el);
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
                SyntaxKind::COMMENT => {
                    if explode && !after_dot2 && trivia::leads_node(t) {
                        p.newline();
                        comment_leads_item = true;
                    }
                    trivia::comment(p, t);
                }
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
    // The parser attaches some comments to the next item (`a, // c` / `b`,
    // `#[a] // c` / `b`), so look at each item's leading part too.
    let leading = inner.iter().filter_map(|el| el.as_node()).flat_map(|item| {
        item.children_with_tokens()
            .take_while(|el| el.kind().is_trivia() || el.kind() == SyntaxKind::ATTR)
            .filter_map(|el| el.into_token())
    });
    let mut comments = inner.iter().filter_map(|el| el.as_token()).cloned().chain(leading);
    if comments.any(|t| t.kind() == SyntaxKind::COMMENT && !trivia::is_inline(&t)) {
        return true;
    }
    if ATTR_BREAK_LISTS.contains(&n.kind()) && inner.iter().filter_map(|el| el.as_node()).any(attr_then_break) {
        return true;
    }
    let has_rest = inner.iter().any(|el| matches!(el.kind(), SyntaxKind::DOT2 | SyntaxKind::REST_PAT));
    if RECORDS.contains(&n.kind()) && has_rest {
        return inner.iter().any(trivia::is_break);
    }
    let items = inner.iter().filter(|el| el.as_node().is_some()).count();
    ends_with_comma(inner) && !(TUPLES.contains(&n.kind()) && items == 1)
}

/// Whether the last element that isn't trivia is a comma.
pub(crate) fn ends_with_comma(elements: &[SyntaxElement]) -> bool {
    elements.iter().rfind(|el| !el.kind().is_trivia()).is_some_and(|el| el.kind() == SyntaxKind::COMMA)
}

/// Whether an item has an attribute or doc comment the author followed with
/// a line break.
fn attr_then_break(item: &SyntaxNode) -> bool {
    item.children_with_tokens()
        .filter(|el| matches!(el.kind(), SyntaxKind::ATTR | SyntaxKind::DOC_COMMENT))
        .any(|el| {
            el.as_node()
                .and_then(|n| n.last_token())
                .and_then(|t| t.next_token())
                .is_some_and(|t| t.kind() == SyntaxKind::WHITESPACE && t.text().contains('\n'))
        })
}
