# 🎄 aoc-rust
[![crates.io](https://img.shields.io/crates/v/aoc-rust.svg)](https://crates.io/crates/aoc-rust)
[![license](https://img.shields.io/crates/l/aoc-rust.svg)](LICENSE)

A tiny, zero-crate-dependency Advent of Code helper for Rust: fetches your input, runs and times both parts, and submits answers. Uses the system curl for network requests.

You write part_one and part_two, and one macro does the rest.

```rust
// src/bin/day01.rs
use std::fmt::Display;
aoc_rust::solution!(2025, 1);
 
fn part_one(input: &str) -> Option<impl Display> { None::<u64> }
 
fn part_two(_input: &str) -> Option<impl Display> { None::<u64> }
```

Running a day looks like this:

```
$ cargo run --release --bin day01 -- --submit

2025 Day 1:
  Part 1: 1                    333ns
  Part 2: unsolved

Submitting "1" for part 1:

  *\(^o^)/*  That's the correct answer!

```

## Setup & Requirements

Add it to the project you solve puzzles in and make sure curl is available:
 
```sh
cargo add aoc-rust
curl --version
```
> [!IMPORTANT]
> Make sure your session cookie is stored in `~/.adventofcode.session` or set in the
> `ADVENT_OF_CODE_SESSION` environment variable.

## Usage

Everything you need is in two macros:

- `solution!(year, day)`\
  Turns a file into a runnable day. It generates `main`, which reads the input,
  runs and times `part_one` and `part_two`, prints the answers, and handles the
  `run` and `download` commands.

- `debug!(...)`\
  Works like `eprintln!`, but is removed from release builds. Run without
  `--release` to see the output.

## Commands

```
Usage: <DAY> [OPTIONS]
       cargo run [--release] --bin <DAY> -- [OPTIONS]

Options:
  -s, --submit        Submit the answer of the highest solved part
  -d, --download      Downloads the input to data/inputs/<DAY>.txt
  -e, --example       Use the example input instead of your puzzle input
  -f, --file <PATH>   Use the input file at <PATH> (- reads from stdin)
  -h, --help          Print help

By default, the puzzle input is read from data/inputs/<DAY>.txt.

Examples:
    cargo run --bin day01 -- --download
    cargo run --release --bin day01 -- --submit
    cargo run --bin day01 -- -d -s
    echo "someinput" | cargo run --bin day01 -- -f -
```
