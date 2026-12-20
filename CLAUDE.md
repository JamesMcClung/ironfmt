# Iron

A Rust formatter: rustfmt's style, but line breaks come from author-controlled
signals (trailing commas, breaks before `.`/operators), never line width. See
README.md for the tenets.

**Don't edit README.md** — it's human-written (its AI statement says so).
Suggest changes to the user instead.

## Commands

- `cargo test` — everything except the corpus run.
- `IRON_BLESS=1 cargo test --test fixtures` — rewrite `*.out.rs` from actual
  output; review with `git diff` before committing.
- `cargo test --release --test corpus -- --ignored --nocapture` — run the
  invariants over every `.rs` in `~/.cargo/registry/src` (~130 s). Run it after
  any printer change; it has found real bugs the fixtures missed.

## Architecture

- `ra_ap_syntax` (pinned `=0.0.372`; API churns weekly, upgrade deliberately)
  gives a lossless tree. `src/print/mod.rs::node` dispatches on `SyntaxKind`.
- **Verbatim fallback:** any kind without a dispatch arm is printed as written
  (`print/verbatim.rs`), with only whitespace re-indented relative to the
  output line it lands on. To cover a new construct: add an arm + fixtures.
- `Printer` owns whitespace: callers request `space`/`newline`/`blank_line`;
  the strongest pending request wins at the next token. Indent is written
  only at flush, so no trailing whitespace.
- `print::spaced` prints children space-separated (with `tight` exceptions);
  most simple nodes use it.

## Tests

- Fixtures: `tests/fixtures/<area>/X.in.rs` + `X.out.rs`, or canonical
  `X.rs` (must be unchanged). Every fixture also checks the invariants in
  `tests/support/mod.rs`: token stream unchanged (modulo trailing commas),
  comments unchanged, idempotent.
- `tests/fixtures/rustfmt/` must also be rustfmt-stable — don't put
  width-dependent examples there (e.g. short exploded lists, which rustfmt
  collapses).

## Tooling gotchas

- macOS has no `timeout`; a `timeout 60 cargo test …` "red" run silently
  never runs the test. Use `perl -e 'alarm 60; exec @ARGV' cargo test …`
  (note: the alarm kills cargo, not the test binary — `pkill` it after).
- Avoid per-token work that scans the source line or a subtree (`text()`,
  walking `prev_token` to the line start): one-line files and deep nesting
  make it quadratic or worse. Use `verbatim::line_indent` / `spans_lines`,
  which look up a cached line table.

## ra_ap_syntax gotchas

- The `SHEBANG` token includes its trailing `\n`.
- Doc comments are `DOC_COMMENT` nodes, not `COMMENT` tokens.
- A comment directly preceding an item is a child of that item's node.

## Width-independent decisions so far

- Empty block → `{}`; empty statements (`;`) are kept, one per line.
- **Iron changes no code**: output tokens are identical to input (the
  invariant is exact). Commas are printed as written — a comment inside a
  list explodes it without adding a trailing comma (an inline `/* … */`
  with no line break on either side doesn't).
- Comma lists find their delimiters by kind (`lists::OPENERS`/`CLOSERS`);
  1-tuples' required comma isn't a signal; record lists with `..base`/`..`
  explode iff the author broke a line between items; one-line record lists are
  padded `S { a }`.
- The author's line breaks before `else` in let-else, and around `where`
  clauses, are kept (`KEEP_BREAK_BEFORE` in `print/mod.rs`).
- CRLF is normalized to LF before parsing (as rustc does).
- Method chains (`print/chains.rs`): breaks before `.` are the author's,
  never added; the first kept break indents the rest of the chain one level.
  A break before a statement's `;` is kept, with `;` at statement indent.
- Closures: a braced body written on one line with a single expression stays
  `{ x }` (braces are never removed); otherwise it's a normal block.
- Blocks, exploded lists and broken chains indent from the line they open on
  (`Printer::open`/`close`), not from a tracked indent level.
- Operator chains (`print/ops.rs`): a same-precedence run explodes if the
  author broke a line anywhere between two operands (incl. around comments), or an operand that
  is itself an operator group explodes (not through calls/parens/closures).
  Assignments are never groups.
- One-line blocks (`blocks::one_line_body`): a block written on one line
  with a single expression stays `{ x }` — closures, match arms, if/else
  (decided as a whole chain), let-else, and any operand block
  (`let a = unsafe { *p };`, `Foo<{ N }>`). Function/loop bodies and
  statement blocks always explode. After a multi-line if/while condition,
  `{` starts its own line (rustfmt 2024).
- Match: arms one per line; commas after arms are never added or removed;
  a break after `=>` is kept. Or-patterns explode like operator chains but
  without the extra indent (rustfmt), so a leading `|` lines up.
- Verbatim-drift fixtures use a custom macro body (`m! { … }`), which is
  verbatim permanently — use the same trick for any test of the fallback.
- Loops: bodies always explode; `for` iterators share the if/while `{` rule.
- Items (`items::item`, `use_tree`): struct/enum/union field lists and `use`
  groups follow the comma rule (`use a::{b, c}` unpadded); impl/trait/mod/
  extern bodies go through `blocks::stmt_list`. Field attributes stay inline
  iff the field list is one line; an attribute followed by a break explodes it.
- The parser attaches a trailing `a, // c` / `x; // c` comment to the *next*
  field, variant or item; `trivia::starts_with_trailing_comment` keeps it on
  its line (lists, blocks, item bodies, the file).
- Comments (`trivia::comment`): block comments hug what Iron prints tight
  and lead the next item if they don't end their line; a comment breaking a
  node mid-way indents the rest (`spaced`, chains). The parser may attach the
  `// c` of `#[a] // c` to the next node (`trivia::trailing_comment_after`).
- A blank line after a comment is kept only when the comment leads an item
  or field (`trivia::is_leading`), never before `}` or inside chains.
- Types/paths/bounds/where (`print/types.rs`): tight around `::`, `<>`,
  `[]`, `()`; an author's space that keeps two tokens apart (`& &T`,
  `x.0 .0`) is kept. Bounds explode like op chains; `where` explodes on a
  trailing comma, comment or break after `where`, then `{` gets its own line.
- Expressions/patterns with types' spacing rules reuse `types::glued`
  (`types::TIGHT` for no-space kinds); `(expr)` explodes iff the author
  broke after `(` (`exprs::paren`); let-else shares the one-line body rule.
- Token-merge guard: `lex::lexes_apart` compares lexing the parts with the
  joined text (the raw lexer splits punctuation per char, so multi-char
  punctuation is checked separately). `ra_ap_parser` is pinned with
  `ra_ap_syntax` — bump them together.
- Standard macros (`print/macros.rs`, fixed list) parse their contents in a
  separate tree (indented like the original line, text must match exactly).
  Per-file caches key on `print::tree_id()` because ranges overlap across
  trees. Use a custom macro (`m!(…)`) for anything meant to stay verbatim.
- Attributes (`print/attrs.rs`): `#[…]` tight, `key = value` spaced;
  `name(…)` is reparsed as call arguments (`macros::reparse`), and
  `cfg`/`cfg_attr` (structured by the parser: `CFG_META`, `CFG_ATOM`, …)
  go through the comma list; else, or with a comment inside, verbatim.
  `#[rustfmt::skip]` (outer, inner, or `cfg_attr(rustfmt, rustfmt::skip)`)
  prints the node verbatim; on the file, the file comes back unchanged.
