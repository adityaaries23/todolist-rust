# todolist-rust

A simple command-line todo list written in Rust, using [clap](https://crates.io/crates/clap) for argument parsing.

## Requirements

- Rust (edition 2024, Rust 1.85+)

## Build

```sh
cargo build --release
```

## Usage

```sh
cargo run -- <command>
```

| Command              | Description              |
|----------------------|--------------------------|
| `add <description>`  | Add a new todo           |
| `list`               | List all todos           |
| `done <id>`          | Mark a todo as done      |
| `remove <id>`        | Delete a todo            |

Examples:

```sh
cargo run -- add "Buy milk"
cargo run -- list
cargo run -- done 1
cargo run -- remove 1
```

Run `cargo run -- --help` for all options.

> **Note:** Todos are kept in memory only, so they are not saved between runs.
