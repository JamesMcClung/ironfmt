//! Binary-operator chains.
//!
//! A group is the left-spine run of same-precedence operators (`a + b - c`).
//! It explodes — every operator starting its own line, one level deeper than
//! the line the group starts on — if the author broke a line anywhere between
//! two of its operands (next to an operator or around a comment), or if an operand that is itself an operator group explodes.
//! Otherwise it is joined onto one line. Assignments are not groups.

use ra_ap_syntax::{NodeOrToken, SyntaxElement, SyntaxKind, SyntaxNode};

use super::{node, spaced, trivia};
use crate::printer::Printer;

pub(crate) fn binary(p: &mut Printer, n: &SyntaxNode) {
    let Some(level) = precedence(n) else {
        return spaced(p, n, &[]);
    };
    print_group(p, group_elements(n, level), explodes(n), true);
}

/// Or-patterns (`A | B | C`) follow the same rule: a line break anywhere
/// between alternatives puts every `|` on its own line — but, as in rustfmt,
/// at the pattern's own indent, so a leading `|` lines up with the rest.
pub(crate) fn or_pat(p: &mut Printer, n: &SyntaxNode) {
    let explode = n
        .children_with_tokens()
        .any(|el| el.kind() == SyntaxKind::WHITESPACE && el.to_string().contains('\n'));
    print_group(p, n.children_with_tokens().collect(), explode, false);
}

/// Print operands separated by operators: joined with single spaces, or
/// exploded with each operator starting a line (one level in from the line
/// the first operand starts on, if `indent`).
pub(crate) fn print_group(p: &mut Printer, elements: Vec<SyntaxElement>, explode: bool, indent: bool) {
    let start_line = p.line_indent();
    let mut open = None;
    let mut first_operand = true;
    let mut in_operator = false;
    for el in elements {
        match &el {
            NodeOrToken::Node(operand) => {
                if !first_operand {
                    p.space();
                }
                in_operator = false;
                node(p, operand);
                // Open right after the first operand, so comments before the
                // first operator also land at the continuation indent.
                if first_operand && explode && indent {
                    open = Some(p.open(start_line));
                }
                first_operand = false;
            }
            NodeOrToken::Token(t) => match t.kind() {
                SyntaxKind::WHITESPACE => {}
                SyntaxKind::COMMENT => trivia::comment(p, t),
                // A leading operator (`| A | B`).
                _ if first_operand => {
                    p.token(t.text());
                    p.space();
                }
                _ => {
                    if !in_operator {
                        if explode {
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

/// Whether the group rooted at `n` explodes (see module docs). A line break
/// anywhere between two operands counts, including around comments.
fn explodes(n: &SyntaxNode) -> bool {
    let Some(level) = precedence(n) else { return false };
    group_elements(n, level).iter().any(|el| match el {
        NodeOrToken::Node(operand) => precedence(operand).is_some() && explodes(operand),
        NodeOrToken::Token(t) => t.kind() == SyntaxKind::WHITESPACE && t.text().contains('\n'),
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
