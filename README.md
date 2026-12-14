# Denshattack Auto Splitter

An auto splitter for Denshattack, ported to [asr](https://github.com/LiveSplit/asr) from the ASL script in [nblockbuster/autosplitters](https://github.com/nblockbuster/autosplitters).

## Features

- Starts when leaving the main level
- Splits on reaching the end of a level
- Removes load times (compare against Game Time)

## Compilation

This auto splitter is written in Rust. In order to compile it, you need to
install the Rust compiler: [Install Rust](https://www.rust-lang.org/tools/install).

Afterwards install the WebAssembly target:
```sh
rustup target add wasm32-unknown-unknown
```

The auto splitter can now be compiled:
```sh
cargo build --release
```

The auto splitter is then available at:
```
target/wasm32-unknown-unknown/release/denshattack.wasm
```

Make sure to look into the [API documentation](https://livesplit.org/asr/asr/) for the `asr` crate.

## Development

You can use the [debugger](https://github.com/LiveSplit/asr-debugger) while
developing the auto splitter to more easily see the log messages, statistics,
dump memory, step through the code and more.

You can install the [`cargo watch`](https://github.com/watchexec/cargo-watch?tab=readme-ov-file#install)
subcommand to automatically build when you save your changes:
```sh
cargo watch -x "build --release"
```

## Credits

- Original ASL script: [nblockbuster/autosplitters](https://github.com/nblockbuster/autosplitters)
- GSync signature: Van Wheel Gone auto splitter by Nikoheartttv
- Signature reference: [LiterallyMetaphorical/LiveSplit-ASL-Developer-Resources](https://github.com/LiterallyMetaphorical/LiveSplit-ASL-Developer-Resources/blob/main/Unreal%20Engine%204%2B5%20Signatures)