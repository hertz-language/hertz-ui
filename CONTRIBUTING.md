# Contributing

Review the [Hertz architecture](https://github.com/hertz-language/hertz/tree/main/docs) before changing public contracts. Preserve CPython-independent runtime constraints. Keep APIs documented; add success, failure and boundary tests; do not claim unimplemented platform support.

Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace --all-features`.
