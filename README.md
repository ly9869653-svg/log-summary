# Log Summary

A small Rust tool that reads a log file and tells you what matters: how many errors and warnings it has, and which errors repeat the most.

> **Note:** This version has not been built or tested yet, because Rust was not installed on the computer where it was written. Run `cargo test` to check it.

## What you need

Rust 1.61 or newer, with Cargo. No other packages.

## Run

```bash
cargo run -- app.log
```

You can also send text to it:

```bash
cat app.log | cargo run -- -
```

Example output:

```text
Lines:    7
Errors:   3
Warnings: 1
Info:     1
Debug:    1
Other:    1

Most repeated errors:
     2 x User # not found
     1 x Out of memory
```

Numbers in errors are shown as `#`, so "User 12 not found" and "User 99 not found" are counted together.

## Test

```bash
cargo test
```
