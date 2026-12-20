# Iron
A rust formatter that does what you want.

## Why this exists
I got tired of `rustfmt`'s disrespect for magic commas and the general insistence that any given code sample must be formatted in exactly one way. Iron subscribes to the following tenets:
- **Minimize diffs.** Each subexpression in a multi-line expression (e.g. function arguments) gets its own line.
- **No maximum line length.** It's up to you to choose how to break long lines. Iron will respect your magic commas and multi-line method chains.
- **Respect what you write.** By default, iron only changes whitespace. (And as of now, there is no non-default mode of operation; see [Alloys](#alloys).)
- **Minimal config.** Iron does not yet even support a config file. If it ever does support configuration, the options will be maximally coarse (see [Alloys](#alloys)).

## Installation
```sh
cargo install ironfmt
```

## Usage
Iron edits files in-place and traverses directories recursively, editing all `.rs` files it finds. It skips `target/` and hidden directories.

```sh
# Iron a list of files
ironfmt file1.rs file2.rs

# Recursively iron every .rs file in a directory
ironfmt src/

# With --check: change nothing, but if any files would have changed, list them and exit 1 (for CI)
ironfmt --check .

# With no args: read stdin, and write the ironed code to stdout (for editors)
ironfmt < file.rs
```

Other flags:
- `-h`, `--help`: display a help message
- `-V`, `--version`: print the version
- `--`: treat every later argument as a path

## Alloys
Iron may be extended in the future with optional features, or "alloys". Here are some possibilities:
- **Syntax Standardization.** Change non-whitespace characters to always put a semicolon after `break`, convert `/*` comments to `//` when possible, etc.
- **Import Ordering.** Standardize `use` statement order and nesting.
- **Macro Formatting.** Format the contents of all macro calls. (This one can break things in principle, especially with syntax standardization.)

## AI Statement
This README is human-written, but the code itself is largely written by Claude. The aforementioned human would not have had time to write this project by hand.

## License
MIT. See [LICENSE](LICENSE).
