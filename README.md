# ansi-strip

`ansi-strip` reads a log file, removes ANSI color and control escape sequences, and reports how many sequences it found. The input file is never modified.

## Quick start

```sh
cargo run --quiet -- log.txt
```

Given a log file that uses `ESC` markers for terminal colors:

```text
[INFO] ESC[32mreadyESC[0m
[WARN] ESC[33mslowESC[0m response
```

The cleaned text goes to stdout:

```text
[INFO] ready
[WARN] slow response
```

The count goes to stderr:

```text
removed 4 ANSI sequences
```

## How it works

- Opens the file through `BufReader`, one line at a time.
- Scans each line for CSI sequences such as `ESC[31m` and OSC sequences such as `ESC]0;titleBEL`.
- Copies ordinary characters to stdout and drops escape bytes.
- Counts every escape sequence once, including unterminated sequences.
- Flushes stdout before printing the final count to stderr.

## Usage

```sh
cargo run --quiet -- path/to/log.txt
```

The program expects exactly one path. Extra arguments produce a usage error.

```sh
cargo run --quiet -- app.log > app.clean.log
```

## Output

- stdout: the input text with escape sequences removed.
- stderr: `removed N ANSI sequences`.
- exit code 0 on success.
- exit code 1 on usage, open, read, or write errors.

The buffered reader processes line by line and writes one newline per input line. A file without a final newline gains one in the output.

## Project layout

```text
src/strip.rs          escape parser and unit helpers
src/main.rs           buffered command-line entry point
tests/strip_tests.rs  integration-style parser tests
Cargo.toml            package metadata
```

## Development and tests

```sh
cargo test
cargo check --all-targets
```

## Limitations and license

The parser targets common terminal escapes. It does not emulate cursor movement or terminal redraw state. Licensed under MIT.
