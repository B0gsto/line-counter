# line-counter

A simple Rust CLI tool that counts non-empty lines in files and directories.

## Features

- Counts only non-empty lines (blank lines are excluded)
- Recursively traverses directories to count lines across all files

## Usage

```bash
cargo run
```

By default, it counts the non-empty lines in `src/main.rs`. If the path points to a directory, it will recursively count lines in all files within it.

## Building

```bash
cargo build --release
```

## License

MIT
