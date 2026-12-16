//! Output buffer that owns indentation and inter-token whitespace.

pub(crate) struct Printer {
    out: String,
    indent: usize,
    pending: Ws,
}

/// Whitespace requested before the next token; the strongest request wins.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub(crate) enum Ws {
    None,
    Space,
    Newline,
    BlankLine,
}

impl Printer {
    pub fn new() -> Self {
        Printer { out: String::new(), indent: 0, pending: Ws::None }
    }

    /// Write a single-line token.
    pub fn token(&mut self, text: &str) {
        debug_assert!(!text.contains('\n'), "token with newline: {text:?}");
        self.raw(text);
    }

    /// Write text as-is (it may span lines).
    pub fn raw(&mut self, text: &str) {
        self.flush();
        self.out.push_str(text);
    }

    pub fn space(&mut self) {
        self.request(Ws::Space);
    }

    pub fn newline(&mut self) {
        self.request(Ws::Newline);
    }

    pub fn blank_line(&mut self) {
        self.request(Ws::BlankLine);
    }

    pub fn indent(&mut self) {
        self.indent += 1;
    }

    pub fn dedent(&mut self) {
        self.indent -= 1;
    }

    pub fn indent_width(&self) -> usize {
        self.indent * 4
    }

    /// Indentation of the line the next token will land on. Differs from
    /// `indent_width` when verbatim text left the cursor on a continuation line.
    pub fn line_indent(&self) -> usize {
        if self.pending >= Ws::Newline || self.out.is_empty() {
            return self.indent_width();
        }
        let line = self.out.rsplit('\n').next().unwrap_or("");
        line.len() - line.trim_start_matches(' ').len()
    }

    pub fn finish(mut self) -> String {
        if !self.out.is_empty() {
            self.out.push('\n');
        }
        self.out
    }

    fn request(&mut self, ws: Ws) {
        self.pending = self.pending.max(ws);
    }

    fn flush(&mut self) {
        let pending = std::mem::replace(&mut self.pending, Ws::None);
        if self.out.is_empty() {
            return;
        }
        match pending {
            Ws::None => {}
            Ws::Space => self.out.push(' '),
            Ws::Newline | Ws::BlankLine => {
                self.out.push('\n');
                if pending == Ws::BlankLine {
                    self.out.push('\n');
                }
                let width = self.indent_width();
                self.out.extend(std::iter::repeat_n(' ', width));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_whitespace_takes_the_strongest() {
        let mut p = Printer::new();
        p.token("a");
        p.space();
        p.newline();
        p.space();
        p.token("b");
        assert_eq!(p.finish(), "a\nb\n");
    }

    #[test]
    fn indent_applies_on_flush_only() {
        let mut p = Printer::new();
        p.token("{");
        p.indent();
        p.newline();
        p.token("x");
        p.dedent();
        p.newline();
        p.token("}");
        assert_eq!(p.finish(), "{\n    x\n}\n");
    }

    #[test]
    fn blank_line_has_no_trailing_spaces() {
        let mut p = Printer::new();
        p.indent();
        p.token("a");
        p.blank_line();
        p.token("b");
        assert_eq!(p.finish(), "a\n\n    b\n");
    }

    #[test]
    fn leading_whitespace_discarded() {
        let mut p = Printer::new();
        p.blank_line();
        p.token("a");
        assert_eq!(p.finish(), "a\n");
    }

    #[test]
    fn empty_output_finishes_empty() {
        assert_eq!(Printer::new().finish(), "");
    }
}
