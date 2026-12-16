//! Binary-operator chains.
//!
//! A group is the left-spine run of same-precedence operators (`a + b - c`).
//! It explodes — every operator starting its own line, one level deeper than
//! the line the group starts on — if the author broke a line next to any of
//! its operators, or if an operand that is itself an operator group explodes.
//! Otherwise it is joined onto one line. Assignments are not groups.

use ra_ap_syntax::{NodeOrToken, SyntaxElement, SyntaxKind, SyntaxNode};

use super::{node, spaced, trivia};
use crate::printer::Printer;

pub(crate) fn binary(p: &mut Printer, n: &SyntaxNode) {
    let Some(level) = precedence(n) else {
        return spaced(p, n, &[]);
    };
    let explode = explodes(n);
    let start_line = p.line_indent();
    let mut open = None;
    let mut first_operand = true;
    let mut in_operator = false;
    for el in group_elements(n, level) {
        match &el {
            NodeOrToken::Node(operand) => {
                if !first_operand {
                    p.space();
                }
                first_operand = false;
                in_operator = false;
                node(p, operand);
            }
            NodeOrToken::Token(t) => match t.kind() {
                SyntaxKind::WHITESPACE => {}
                SyntaxKind::COMMENT => trivia::comment(p, t),
                _ => {
                    if !in_operator {
                        if explode {
                            if open.is_none() {
                                open = Some(p.open(start_line));
                            }
                            p.newline();
                        } else {
                            p.space();
                        }
                        in_operator = true;
                    }
                    p.token(t.text());
                }
            },
        }
    }
    if let Some(o) = open {
        p.close(o, None);
    }
}

/// The group's elements in source order: the innermost spine node's children,
/// then each enclosing spine node's children after its left operand.
fn group_elements(n: &SyntaxNode, level: u8) -> Vec<SyntaxElement> {
    let lhs = n.first_child().expect("binary expr has a left operand");
    let mut out = if precedence(&lhs) == Some(level) {
        group_elements(&lhs, level)
    } else {
        vec![lhs.clone().into()]
    };
    out.extend(n.children_with_tokens().skip_while(|el| el.as_node() != Some(&lhs)).skip(1));
    out
}

/// Whether the group rooted at `n` explodes (see module docs).
fn explodes(n: &SyntaxNode) -> bool {
    let Some(level) = precedence(n) else { return false };
    let elements = group_elements(n, level);
    elements.iter().enumerate().any(|(i, el)| match el {
        NodeOrToken::Node(operand) => precedence(operand).is_some() && explodes(operand),
        // Tokens in a group are operators or trivia.
        NodeOrToken::Token(t) => {
            !t.kind().is_trivia()
                && (trivia::newlines_before(el) > 0
                    || elements.get(i + 1).is_some_and(|next| {
                        next.kind() == SyntaxKind::WHITESPACE && next.to_string().contains('\n')
                    }))
        }
    })
}

/// Precedence level of a non-assignment binary expression, high binds tighter.
fn precedence(n: &SyntaxNode) -> Option<u8> {
    if n.kind() != SyntaxKind::BIN_EXPR {
        return None;
    }
    let op = n
        .children_with_tokens()
        .filter_map(|el| el.into_token())
        .find(|t| !t.kind().is_trivia())?;
    Some(match op.text() {
        "*" | "/" | "%" => 9,
        "+" | "-" => 8,
        "<<" | ">>" => 7,
        "&" => 6,
        "^" => 5,
        "|" => 4,
        "==" | "!=" | "<" | ">" | "<=" | ">=" => 3,
        "&&" => 2,
        "||" => 1,
        _ => return None, // assignments
    })
}
