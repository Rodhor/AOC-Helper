# aoc – Advent of Code Reset Utility

`aoc` is a small command-line tool written in Rust to automate your **Advent of Code** workflow.
It archives the current day’s solution files and generates a clean new starting setup for the next challenge.

---

## Features

- Automatically detects the next year/day based on existing folder structure
- Moves all relevant files (`.rs`, `.txt`, `.rss`) from `src/` into `completed/<year>/<day>/`
- Generates new placeholder input files (`input.txt`, `input_test.txt`)
- Creates a fresh `src/main.rs` template ready for the next challenge
- Optional `--dry-run` mode for safe preview
- Optional `--verbose` output for detailed logging
- Designed to be executed directly from your AoC project root (`cargo run`)

---

## Installation

### Build locally
```bash
cargo build --release
```

### Build global
```bash
cargo install --path .
```

This installs the binary under `~/.cargo/bin/aoc`, which is typically on your `PATH`.

---

## Usage

Run directly inside your project root:
```bash
aoc
```

### Options

| Flag | Description |
|------|--------------|
| `--dry-run` | Show what would happen without modifying any files |
| `--verbose`, `-v` | Print detailed output during execution |

Example:
```bash
aoc --dry-run --verbose
```

---

## Behavior Summary

1. Reads the folder structure under `completed/`
2. Determines the next `(year, day)` combination
3. Creates a new directory `completed/<year>/<day>/`
4. Moves all `.rs`, `.txt`, `.rss` files from `src/` to the new folder
5. Generates fresh `input.txt`, `input_test.txt`, and `main.rs`
6. Outputs a list of moved files
7. Finishes with a ready-to-start template for the next day

---

## License

MIT License
Copyright © 2025
