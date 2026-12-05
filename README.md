# Desktop Garden

A lightweight, keyboard-first clipboard and capture tool for macOS. It keeps a
searchable history of what you copy, and will send clips on to other places,
starting with Digital Garden.

> **Status:** early setup. Clipboard capture and history work; the rule for
> which copies to keep (`should_capture` in `src-tauri/src/capture.rs`) is
> still a placeholder, so capture stops at the first copy until it's written.

## Requirements

- macOS
- [Rust](https://rustup.rs) and Xcode Command Line Tools
- Node.js and [pnpm](https://pnpm.io)

## Getting started

```sh
pnpm install
pnpm tauri dev
```

Press **⌃⌥V** from any app to show or hide the clip picker.

## Development

```sh
pnpm build                     # type-check and build the UI
cd src-tauri && cargo test     # Rust tests
cd src-tauri && cargo clippy   # Rust lints
```

Architecture and project rules are in [CLAUDE.md](CLAUDE.md).

Recommended editor setup: VS Code with the
[Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode)
and [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
extensions.
