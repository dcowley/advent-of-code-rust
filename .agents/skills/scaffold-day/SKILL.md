---
name: scaffold-day
description: Scaffold an Advent of Code day in this Rust repository without solving it. Use whenever the user asks to prepare, scaffold, set up, or start an AoC day, including phrases like "prepare this repo for day 3", "scaffold the next puzzle", "set up tomorrow's Advent of Code", or "start day 5". This skill creates the input file, library module stub, binary, and example tests only; it must not implement or hint at the puzzle solution.
---

# Scaffold an Advent of Code Day

The goal is to leave the repository ready for the user to solve the puzzle themselves.

This repository holds one year of puzzles. Each day has a library module (`src/day_NN.rs`), a binary (`src/bin/day_NN.rs`), and a git-ignored input (`input/day_NN.txt`).

## Automation compliance

The bundled fetcher follows the [r/adventofcode automation guidelines](https://www.reddit.com/r/adventofcode/wiki/faqs/automation/):

- Inputs are cached after the first download. `--force` refreshes one manually.
- Puzzle text is cached for five minutes, so reruns do not repeat requests. `--refresh-puzzle` forces a fresh copy, for example after part 2 unlocks.
- Requests are throttled per request type to at most one every two minutes. If the fetcher reports a throttle, wait the stated time; do not bypass it.
- The `User-Agent` is built from the `origin` remote URL and `git config user.email`. The user approved sending that address to adventofcode.com.
- The fetcher never submits answers.

Do not call the fetcher in a loop or on a schedule.

## Guardrails

- **Do not solve the puzzle.** Create only stubs and tests. Do not add parsing, helpers, constants, algorithms, comments describing the approach, or hints.
- **Do not invent tests.** Add only examples with concrete inputs and expected results printed in the puzzle. If an example has no concrete expected value, skip it.
- **Do not overwrite user work.** If the target module, binary, or input already exists, stop and ask before changing it.
- **Do not manage git branches or commit/push.** Work on whatever branch is currently checked out; never create, switch, or delete branches.

## 1. Work out the target year and day

Use the year the user provides, otherwise use the current calendar year.

Use the day the user gives. If the user says "next puzzle", "next day", or similar:

1. Find the highest-numbered `day_NN.rs` in `src/`.
2. Add one. If there are none, start at day 1.
3. If the result is past day 25, ask the user which day they mean.

Validate that the day is between 1 and 25.

## 2. Check for existing files

Use zero-padded day numbers: `day_02.rs`.

Check that `src/day_NN.rs` and `src/bin/day_NN.rs` do not exist, and that `pub mod day_NN;` is not already in `src/lib.rs`. If any does, stop and ask.

## 3. Fetch the puzzle and input

Run the bundled fetcher from the repository root:

```bash
python3 .agents/skills/scaffold-day/scripts/fetch_puzzle.py <year> <day>
```

It prints the puzzle title, whether part 2 is unlocked, the path to the cached plain-text puzzle, and the input path. It writes the input to:

```text
input/day_<NN>.txt
```

The input is gitignored (`input/*.txt`), so leave it untracked. The session cookie (`.secrets/`) and the fetch cache (`.cache/`) are gitignored too.

If the script reports that the session cookie is missing or expired, ask the user to refresh `.secrets/aoc-session-cookie`. Do not attempt another authentication route or ask for the cookie in chat.

The script stops before making a request if it cannot infer the repository URL from the `origin` remote or the email address from `git config user.email`. Ask the user to configure them; do not hard-code either value.

If the input file already exists, the script preserves it unless `--force` is passed. Do not pass `--force` without the user asking.

If part 2 was locked on a previous run and has since unlocked, rerun with `--refresh-puzzle` after the throttle window to get the current puzzle page.

## 4. Read the puzzle text

Read the plain-text file printed by the fetcher. Extract:

- The puzzle title.
- Every part 1 example with a concrete input and expected answer.
- Whether part 2 is unlocked, and if so, every part 2 example with a concrete input and expected answer.

Do not work out the solution while reading. The examples are test data, not implementation guidance.

## 5. Create the module stub

Create `src/day_<NN>.rs`, using four-space indentation:

```rust
use std::error::Error;

pub fn part_1(_input: &str) -> Result<u32, Box<dyn Error>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let input = indoc::indoc! {"
            <example input exactly as published>
        "};
        assert_eq!(part_1(input).unwrap(), <expected>);
    }
}
```

Rules:

- If part 2 is unlocked, add `pub fn part_2` with the same signature and body, and a `test_part_2` test.
- If part 2 is locked, add neither `part_2` nor `test_part_2`.
- If parts use different example inputs, give each test its own `indoc!` literal. If both share one, use a private `fn input() -> &'static str` as `src/day_01.rs` does.
- Keep inputs exactly as published, indented to match the `indoc!` block.
- The return type defaults to `u32`, as in earlier days. If an expected answer does not fit, or is not an integer, ask the user which type to use.
- If no concrete example exists, omit the test and say so in the report. Do not guess.
- Do not add parsing, helpers, constants, or sample logic.

## 6. Publish the module

In `src/lib.rs`, append `pub mod day_<NN>;` after the highest existing entry. Change nothing else.

## 7. Create the binary

Create `src/bin/day_<NN>.rs`, matching earlier days:

```rust
use aoc::day_<NN>::{part_1, part_2};
use std::error::Error;
use std::fs::read_to_string;

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_to_string("input/day_<NN>.txt")?;
    println!("Part 1: {}", part_1(&input)?);
    println!("Part 2: {}", part_2(&input)?);
    Ok(())
}
```

If part 2 is locked, import only `part_1` and omit the `Part 2` line, so the binary compiles. The user adds it when part 2 unlocks.

## 8. Verify the scaffold

Compile everything, including tests, without running them:

```bash
cargo test --no-run --all-targets
```

The tests are expected to fail until the user implements the stubs (`todo!()` panics). Do not run them. If the build fails, fix the scaffold before reporting.

## 9. Report back

State:

- The files created and edited.
- The puzzle title.
- Which parts have tests, and whether part 2 is still locked.
- That the tests intentionally fail until the user implements the stubs.
- That the changes are uncommitted and no branch was created or changed.

Do not include solution ideas, formulas, or an implementation plan.
