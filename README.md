# Advent of Code 2026 (Rust)

Each day is a standalone binary in `src/bin/day_NN.rs`; shared helpers live in `src/utils.rs`.

## Workflow

```sh
cargo scaffold 5                  # creates src/bin/day_05.rs (never overwrites)
cargo run --release --bin day_05  # prints Part 1 / Part 2 answers
cargo test --bin day_05           # runs the four tests for that day
cargo test                        # runs every day
```

## Inputs

Save your puzzle input as `inputs/day_05.txt`. The folder is git-ignored because puzzle inputs must not be published.
Example inputs go inline in each day's `EXAMPLE` constant.

## Tests per day

- `part_one_example`, `part_two_example`: run on `EXAMPLE`.
- `part_one_real`, `part_two_real`: run on the real input; replace the `0` placeholder with the accepted answer.
