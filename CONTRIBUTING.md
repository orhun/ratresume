# Contributing

Contributions are welcome. Before opening a pull request:

1. Keep the change focused and explain why it is needed.
2. Run `cargo fmt --all --check`.
3. Run `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
4. Run `cargo test --workspace --all-features`.

For larger changes, open an issue first to discuss the approach.

Please follow the [Code of Conduct](./CODE_OF_CONDUCT.md). Releases are published to crates.io
when a `v*` tag is pushed; the repository must have a `CARGO_TOKEN` Actions secret configured.
