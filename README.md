# Advent of Code Rust

A Rust project for solving the daily programming puzzles from [Advent of Code](https://adventofcode.com).

## Structure

- `src/day_XX.rs` contains the solution logic for a day.
- `src/bin/day_XX.rs` runs that day's solutions.
- `input/day_XX.txt` contains the puzzle input used by the runner.

## Run

Add the puzzle input at the matching path, then run an implemented day:

```sh
cargo run --bin day_01
```

Replace `day_01` with the day you want to run. Run the tests with `cargo test`.
