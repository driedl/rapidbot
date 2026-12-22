# Agent notes

## Lean CI

Hosted CI on free-tier runners stays minimal: regenerate game data, then
`fmt` / `clippy -D warnings` / build / test as already wired in
`.github/workflows/rust.yml`. Do **not** add extra workflows, matrix jobs, or
heavy hosted steps.

Before marking a PR ready, run the heavy checks **locally**:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
```

Live movement and interaction checks belong on a server you operate or have
permission to test; they are not hosted CI. See [docs/testing.md](docs/testing.md).
