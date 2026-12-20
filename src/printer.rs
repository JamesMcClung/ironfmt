//! Output buffer that owns indentation and inter-token whitespace.

pub(crate) struct Printer {
    out: String,
    /// Number of line breaks written so far.
    lines: usize,
    /// Byte offset in `out` where the current line starts.
    line_start: usize,
    /// Indentation in spaces for new lines.
    indent: usize,
    pending: Ws,
}

/// Indentation state saved by `Printer::open`.
#[must_use]
pub(crate) struct Open {
    saved: usize,
    line: usize,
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
        Printer { out: String::new(), lines: 0, line_start: 0, indent: 0, pending: Ws::None }
    }

    /// Write a single-line token.
    pub fn token(&mut self, text: &str) {
        debug_assert!(!text.contains('\n'), "token with newline: {text:?}");
        self.raw(text);
    }

    /// Write text as-is (it may span lines).
    pub fn raw(&mut self, text: &str) {
        self.flush();
        self.lines += text.matches('\n').count();
        if let Some(i) = text.rfind('\n') {
            self.line_start = self.out.len() + i + 1;
        }
        self.out.push_str(text);
    }

    /// Whether the current output line holds only closing delimiters (and
    /// `?`) after its indentation, e.g. `)`, `})` or `})?` — rustfmt's
    /// "extendable last line".
    pub fn line_is_only_closers(&self) -> bool {
        let line = self.current_line().trim();
        !line.is_empty() && line.chars().all(|c| matches!(c, ')' | ']' | '}' | '?'))
    }

    /// Line breaks written so far (pending whitespace not included).
    pub fn lines(&self) -> usize {
        self.lines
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

    /// Start a nested construct (block, exploded list, broken chain) whose
    /// contents indent one level deeper than `line_width`, the indentation
    /// of the line it opens on.
    pub fn open(&mut self, line_width: usize) -> Open {
        let open = Open { saved: self.indent, line: line_width };
        self.indent = line_width + 4;
        open
    }

    /// End a construct begun with `open`, putting `close` (if any) on its
    /// own line at the opening line's indent.
    pub fn close(&mut self, open: Open, close: Option<&str>) {
        if let Some(text) = close {
            self.indent = open.line;
            self.newline();
            self.token(text);
        }
        self.indent = open.saved;
    }

    pub fn indent_width(&self) -> usize {
        self.indent
    }

    /// Indentation of the line the next token will land on. Differs from
    /// `indent_width` when verbatim text left the cursor on a continuation line.
    pub fn line_indent(&self) -> usize {
        if self.pending >= Ws::Newline || self.out.is_empty() {
            return self.indent_width();
        }
        let line = self.current_line();
        line.len() - line.trim_start_matches(' ').len()
    }

    fn current_line(&self) -> &str {
        &self.out[self.line_start..]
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
                self.lines += 1;
                if pending == Ws::BlankLine {
                    self.out.push('\n');
                    self.lines += 1;
                }
                self.line_start = self.out.len();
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
        let open = p.open(p.line_indent());
        p.newline();
        p.token("x");
        p.close(open, Some("}"));
        assert_eq!(p.finish(), "{\n    x\n}\n");
    }

    #[test]
    fn blank_line_has_no_trailing_spaces() {
        let mut p = Printer::new();
        let _open = p.open(0);
        p.token("a");
        p.blank_line();
        p.token("b");
        assert_eq!(p.finish(), "a\n\n    b\n");
    }

    #[test]
    fn close_aligns_with_the_opening_line_not_the_saved_level() {
        let mut p = Printer::new();
        p.raw("f(a\n        .b(), {");
        let open = p.open(p.line_indent());
        p.newline();
        p.token("y");
        p.close(open, Some("})"));
        assert_eq!(p.finish(), "f(a\n        .b(), {\n            y\n        })\n");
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
