# Iron
A rust formatter that does what you want.

## Why this exists
I got tired of `rustfmt`'s disrespect for magic commas and the general insistence that any given code sample must be formatted in exactly one way. Iron subscribes to the following tenets:
- **Minimize diffs.** Each subexpression in a multi-line expression (e.g. function arguments) gets its own line.
- **No maximum line length.** It's up to you to choose how to break long lines. Iron will respect your magic commas and multi-line method chains.
- **No config necessary.** Iron does not yet even support a config file.

## Usage
Iron edits files in-place and traverses directories recursively, editing all `.rs` files it finds.
```sh
# Iron a list of files
iron file1.rs file2.rs
# Recursively iron every .rs file in a directory
iron src/   
```

## AI Statement
This README is human-written, but the code itself is largely written by Claude. The aforementioned human would not have time to write this project by hand.
