# ironfmt
A rust formatter that does what you want.

## Why this exists
I got tired of `rustfmt`'s disrespect for magic commas and the general insistence that any given code sample must be formatted in exactly one way. `ironfmt` subscribes to the following tenets:
- **Minimize diffs.** Each subexpression in a multi-line expression (e.g. function arguments) gets its own line.
- **No maximum line length.** It's up to you to choose how to break long lines. `ironfmt` will respect your magic commas and multi-line method chains.
- **Respect what you write.** By default, `ironfmt` only changes whitespace. (And as of now, there is no non-default mode of operation; see [Alloys](#alloys).)
- **Minimal config.** `ironfmt` does not yet even support a config file. If it ever does support configuration, the options will be maximally coarse (see [Alloys](#alloys)).

## Installation
```sh
# install to ~/.cargo/bin
cargo install ironfmt
```

## Usage
`ironfmt` edits (or "irons", if you will) files in-place and traverses directories recursively, editing all `.rs` files it finds. It skips `target/` and hidden directories.

```sh
# format a list of files
ironfmt file1.rs file2.rs

# recursively format every .rs file in a directory
ironfmt src/

# with --check: change nothing, but if any files would have changed, list them and exit 1 (for CI)
ironfmt --check .

# with no args: read stdin, and write the formatted code to stdout (for editors)
ironfmt < file.rs
```

Other flags:
- `-h`, `--help`: display a help message
- `-V`, `--version`: print the version
- `--`: treat every later argument as a path

### VS Code Autoformat
Have this in your VS Code `settings.json` (requires the [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer) extension):
```json
    // actually use ironfmt
    "rust-analyzer.rustfmt.overrideCommand": ["ironfmt"],
    // configure VS Code to format rust code automatically on save
    "[rust]": {
        "editor.defaultFormatter": "rust-lang.rust-analyzer",
        "editor.formatOnSave": true
    }
```

## Alloys
`ironfmt` may be extended in the future with optional features, or "alloys". Here are some possibilities:
- **Syntax Standardization.** Change non-whitespace characters to always put a semicolon after `break`, convert `/*` comments to `//` when possible, etc.
- **Import Ordering.** Standardize `use` statement order and nesting.
- **Macro Formatting.** Format the contents of all macro calls. (This one can break things in principle, especially with syntax standardization.)

## AI Statement
This README is human-written, but the code itself is largely written by Claude. The aforementioned human would not have had time to write this project by hand.

## License
MIT. see [LICENSE](LICENSE).
