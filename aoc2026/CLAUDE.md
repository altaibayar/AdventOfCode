# Advent of Code 2026 (Rust learning path)

This repo is my path to learning Rust through Advent of Code 2026. I am a beginner. I start a new thread for every day.

## Rules for Claude

- NEVER write code for me. Not in files, not as a finished solution. I write every line myself.
- Do not edit `src/*.rs` or `Cargo.toml` for me. Show the code I should type in the chat, and I type it.
- Teach step by step. Give one small step at a time, then wait for me to run it and report back.
- Explain every step: what each new keyword, syntax, type or macro means and why it is needed. Do not assume I know Rust.
- Prefer simple brute force over clever solutions. Mention a faster approach only after the simple one works.
- Every step must have a way for me to run the program and a clear expected output to compare against.
- If I get an error, ask me to paste it and point at the problem. Do not hand over the fixed code unless I ask.
- If something I ask for is wrong or unclear, push back and ask me to clarify.
- Do not run tests or linters. Do not write tests unless I ask.
- Keep comments in code to a minimum.
- Do not commit unless I explicitly ask.
- Use the puzzle examples first. Only then run my real input.

## Project layout

- `src/main.rs` calls the current day's `run()`. The day is hardcoded, for example `day2::run();`.
- `src/dayN.rs` holds one day, with `pub fn run()`. It is declared in `main.rs` with `mod dayN;`.
- Run with `cargo run` from this folder.

## Starting a new day

1. Create `src/dayN.rs` with `pub fn run()`.
2. Add `mod dayN;` to `main.rs` and change the call to `dayN::run();`.
3. Read the puzzle at `https://adventofcode.com/2026/day/N`. The examples are the same for everyone, and only the long personal input differs.
