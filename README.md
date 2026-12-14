<div align="center">

# 🔎 seekr

**A fast, friendly command-line search tool written in Rust.**

Recursive search · colored output · regex · case-insensitive · stdin piping

[![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/davidballesteross/seekr/ci.yml?branch=main)](../../actions)
![Platform](https://img.shields.io/badge/platform-linux%20%7C%20macos%20%7C%20windows-blue)

</div>

---

## Overview

`seekr` is a small `grep`-style utility built to be fast and pleasant to use. It
walks directories recursively, highlights matches in color, and understands full
regular expressions out of the box. It was written as a learning project to
explore idiomatic Rust: iterators, error handling with `anyhow`, and argument
parsing with `clap`.

## Features

- ⚡ **Recursive search** across directories (`-r`, on by default)
- 🎨 **Colored output** with per-match highlighting (auto-disabled when piped)
- 🧩 **Regex patterns** powered by the `regex` crate, or fixed strings with `-F`
- 🔡 **Case-insensitive** matching (`-i`)
- 🔢 **Line numbers** (`-n`) and **match counts** (`-c`)
- 🔁 **Invert match** (`-v`)
- 🪠 **Reads from stdin** when no path is given, so it composes in pipelines

## Installation

```bash
# From source (requires the Rust toolchain: https://rustup.rs)
git clone https://github.com/davidballesteross/seekr
cd seekr
cargo build --release

# The binary lands in target/release/seekr
./target/release/seekr --help
```

To install it on your PATH:

```bash
cargo install --path .
```

## Usage

```text
seekr [OPTIONS] <PATTERN> [PATH]...
```

| Flag | Description |
|------|-------------|
| `-i, --ignore-case`   | Case-insensitive search |
| `-F, --fixed-strings` | Treat the pattern as a literal string, not a regex |
| `-n, --line-number`   | Show line numbers |
| `-v, --invert-match`  | Show lines that do **not** match |
| `-c, --count`         | Print only the count of matching lines |
| `-r, --recursive`     | Recurse into directories (default) |
| `    --no-color`      | Disable colored output |

### Examples

```bash
# Search a single file
seekr "fn main" src/main.rs

# Recursively search a directory, case-insensitive, with line numbers
seekr -in "todo" src/

# Use a regular expression
seekr -n "\\berror\\b|\\bwarn\\b" logs/

# Count matches
seekr -c "unwrap" src/

# Pipe from another command
cat access.log | seekr "40[0-9]"
```

## Exit codes

`seekr` follows the classic `grep` convention:

| Code | Meaning |
|------|---------|
| `0`  | At least one match was found |
| `1`  | No matches |
| `2`  | An error occurred (bad pattern, unreadable file, …) |

## Project layout

```
seekr/
├── Cargo.toml
├── src/
│   └── main.rs        # CLI, searcher and ANSI highlighting
└── .github/workflows/
    └── ci.yml         # fmt + clippy + build + test
```

## License

Released under the [MIT License](LICENSE). © ballesteross.
