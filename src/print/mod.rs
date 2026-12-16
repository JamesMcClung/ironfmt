//! Tree walk: dispatches each syntax node to its printer. Kinds without a
//! printer are emitted verbatim (re-indented only).

mod items;
mod trivia;
mod verbatim;

use ra_ap_syntax::{AstNode, SourceFile, SyntaxNode};

use crate::printer::Printer;

pub(crate) fn print_file(file: &SourceFile) -> String {
    let mut p = Printer::new();
    items::source_file(&mut p, file.syntax());
    p.finish()
}

pub(crate) fn node(p: &mut Printer, n: &SyntaxNode) {
    match n.kind() {
        _ => verbatim::node(p, n),
    }
}
