//! Paths, types, bounds, generic parameters and `where` clauses: single
//! spaces between words, none around punctuation that binds tightly
//! (`a::b`, `&'a mut T`, `[T; N]`, `<T as Tr>::X`, `?Sized`).

use ra_ap_syntax::{NodeOrToken, SyntaxElement, SyntaxKind, SyntaxNode};

use super::{node, ops, trivia};
use crate::printer::Printer;

pub(crate) const KINDS: &[SyntaxKind] = &[
    SyntaxKind::PATH,
    SyntaxKind::PATH_SEGMENT,
    SyntaxKind::TYPE_ANCHOR,
    SyntaxKind::PATH_TYPE,
    SyntaxKind::PATH_EXPR,
    SyntaxKind::REF_TYPE,
    SyntaxKind::PTR_TYPE,
    SyntaxKind::ARRAY_TYPE,
    SyntaxKind::SLICE_TYPE,
    SyntaxKind::PAREN_TYPE,
    SyntaxKind::DYN_TRAIT_TYPE,
    SyntaxKind::IMPL_TRAIT_TYPE,
    SyntaxKind::FN_PTR_TYPE,
    SyntaxKind::TYPE_BOUND,
    SyntaxKind::FOR_BINDER,
    SyntaxKind::TYPE_ARG,
    SyntaxKind::ASSOC_TYPE_ARG,
    SyntaxKind::TYPE_PARAM,
    SyntaxKind::CONST_PARAM,
    SyntaxKind::LIFETIME_PARAM,
    SyntaxKind::WHERE_PRED,
    SyntaxKind::PARAM,
    SyntaxKind::SELF_PARAM,
];

/// No space after these.
const GLUE_AFTER: &[SyntaxKind] = &[
    SyntaxKind::AMP,
    SyntaxKind::STAR,
    SyntaxKind::L_BRACK,
    SyntaxKind::L_PAREN,
    SyntaxKind::L_ANGLE,
    SyntaxKind::QUESTION,
    SyntaxKind::TILDE,
    SyntaxKind::COLON2,
    SyntaxKind::POUND,
];

/// No space before these.
const GLUE_BEFORE: &[SyntaxKind] = &[
    SyntaxKind::R_BRACK,
    SyntaxKind::R_PAREN,
    SyntaxKind::R_ANGLE,
    SyntaxKind::COMMA,
    SyntaxKind::SEMICOLON,
    SyntaxKind::COLON,
    SyntaxKind::COLON2,
    SyntaxKind::GENERIC_ARG_LIST,
    SyntaxKind::GENERIC_PARAM_LIST,
    SyntaxKind::PARAM_LIST,
    SyntaxKind::PARENTHESIZED_ARG_LIST,
    SyntaxKind::USE_BOUND_GENERIC_ARGS,
];

pub(crate) fn glued(p: &mut Printer, n: &SyntaxNode) {
    let mut prev: Option<SyntaxElement> = None;
    for el in n.children_with_tokens() {
        match &el {
            NodeOrToken::Token(t) if t.kind() == SyntaxKind::WHITESPACE => continue,
            NodeOrToken::Token(t) if t.kind() == SyntaxKind::COMMENT => {
                trivia::comment(p, t);
                continue;
            }
            _ => {}
        }
        if let Some(prev) = &prev {
            if space_between(n.kind(), prev, &el) {
                p.space();
            }
        }
        match &el {
            NodeOrToken::Node(child) => node(p, child),
            NodeOrToken::Token(t) => p.token(t.text()),
        }
        if el.kind() == SyntaxKind::ATTR {
            p.space();
        }
        prev = Some(el);
    }
}

fn space_between(parent: SyntaxKind, prev: &SyntaxElement, next: &SyntaxElement) -> bool {
    let wanted = match parent {
        // Paths are tight except around `as` and before `-> R` (`Fn(A) -> R`).
        SyntaxKind::PATH | SyntaxKind::PATH_SEGMENT | SyntaxKind::TYPE_ANCHOR => {
            prev.kind() == SyntaxKind::AS_KW
                || matches!(next.kind(), SyntaxKind::AS_KW | SyntaxKind::RET_TYPE)
        }
        _ => !GLUE_AFTER.contains(&prev.kind()) && !GLUE_BEFORE.contains(&next.kind()),
    };
    wanted || would_merge(prev, next)
}

/// Two-character tokens that removing the author's space could create
/// (`& &T` → `&&T` re-lexes as one `&&`).
const COMPOUND: &[&str] = &[
    "&&", "||", "::", "->", "=>", "==", "!=", "<=", ">=", "<<", ">>", "+=", "-=", "*=", "/=", "%=", "^=",
    "&=", "|=", "..", "//", "/*", "*/",
];

/// Whether gluing two elements the author spaced would merge their tokens.
fn would_merge(prev: &SyntaxElement, next: &SyntaxElement) -> bool {
    let last = match prev {
        NodeOrToken::Node(n) => n.last_token(),
        NodeOrToken::Token(t) => Some(t.clone()),
    };
    let (Some(last), Some(first)) = (last, first_token(next)) else { return false };
    let spaced = first.prev_token().is_some_and(|t| t.kind() == SyntaxKind::WHITESPACE);
    let (Some(a), Some(b)) = (last.text().chars().last(), first.text().chars().next()) else { return false };
    spaced && COMPOUND.contains(&format!("{a}{b}").as_str())
}

fn first_token(el: &SyntaxElement) -> Option<ra_ap_syntax::SyntaxToken> {
    match el {
        NodeOrToken::Node(n) => n.first_token(),
        NodeOrToken::Token(t) => Some(t.clone()),
    }
}

/// `A + B`: like an operator chain, exploded iff the author broke a line
/// between bounds.
pub(crate) fn bounds(p: &mut Printer, n: &SyntaxNode) {
    let explode = n
        .children_with_tokens()
        .any(|el| el.kind() == SyntaxKind::WHITESPACE && el.to_string().contains('\n'));
    ops::print_group(p, n.children_with_tokens().collect(), explode, true);
}

/// A `where` clause explodes (one predicate per line, one level in) iff it
/// has a trailing comma, a comment, or a line break right after `where`.
pub(crate) fn where_explodes(n: &SyntaxNode) -> bool {
    let elements: Vec<SyntaxElement> = n.children_with_tokens().collect();
    let trailing_comma =
        elements.iter().filter(|el| !el.kind().is_trivia()).last().is_some_and(|el| el.kind() == SyntaxKind::COMMA);
    let comment = elements.iter().any(|el| el.kind() == SyntaxKind::COMMENT);
    let break_after_where = elements
        .iter()
        .skip_while(|el| el.kind() != SyntaxKind::WHERE_KW)
        .nth(1)
        .is_some_and(|el| el.kind() == SyntaxKind::WHITESPACE && el.to_string().contains('\n'));
    trailing_comma || comment || break_after_where
}

pub(crate) fn where_clause(p: &mut Printer, n: &SyntaxNode) {
    let explode = where_explodes(n);
    let mut open = None;
    let mut after_comma = false;
    for el in n.children_with_tokens() {
        match &el {
            NodeOrToken::Node(pred) => {
                if explode {
                    p.newline();
                } else if after_comma {
                    p.space();
                }
                after_comma = false;
                node(p, pred);
            }
            NodeOrToken::Token(t) => match t.kind() {
                SyntaxKind::WHITESPACE => {}
                SyntaxKind::COMMENT => trivia::comment(p, t),
                SyntaxKind::WHERE_KW => {
                    p.token("where");
                    if explode {
                        open = Some(p.open(p.line_indent()));
                    } else {
                        p.space();
                    }
                }
                SyntaxKind::COMMA => {
                    p.token(",");
                    after_comma = true;
                }
                _ => p.token(t.text()),
            },
        }
    }
    if let Some(o) = open {
        p.close(o, None);
    }
}
