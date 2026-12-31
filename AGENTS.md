# Agent notes

## Lean CI

Hosted CI on free-tier runners stays a **quick gate** only: regenerate game
data, then `fmt` / `clippy -D warnings` / build / test in
`.github/workflows/rust.yml`. It runs on ready (non-draft) PRs and pushes to
`main`, skips docs-only changes, and cancels superseded runs. Do **not** add
extra workflows, matrix jobs, preview/test force-runs, or heavy hosted steps
that burn the monthly allotment.

Before marking a PR ready, run the heavy checks **locally**:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
```

Live movement and interaction checks belong on a server you operate or have
permission to test; they are not hosted CI. See [docs/testing.md](docs/testing.md).
