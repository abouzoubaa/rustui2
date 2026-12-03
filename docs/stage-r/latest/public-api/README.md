# RustUI API snapshots

Install the pinned [cargo-public-api](https://docs.rs/crate/cargo-public-api/0.52.0) and the analyzer toolchain with a recent stable Cargo and a rustup-backed `cargo` on PATH.

```sh
cargo +stable install --locked --version 0.52.0 cargo-public-api
rustup toolchain install nightly-2026-09-01 --profile minimal
scripts/public-api-snapshot.sh --gate
scripts/public-api-snapshot.sh --report /absolute/path/to/api-report.txt
```

The script uses the root workspace lock, including for the owned dependency crates, and gives the locked rustdoc JSON to the API tool. It uses plain output sorted with the C locale to compare item multisets. Equal reports are empty. Reporting pairs a removed and an added signature under Changed only if their declaration path can be matched uniquely. Ambiguous pairs remain explicit additions and removals. See [pins](PINS.md), [configurations](CONFIGURATIONS.md), and [provenance](PROVENANCE.md).

- "rustui snapshots are a gate: every later ticket runs `--gate`; exit 1 blocks the merge. Only the owner approves a new rustui snapshot (U-2 is the planned change)."
- "gpui-fast and Kit snapshots are a reference: the migration changes them by design and they do not block it. Each migration PR runs `--report`, attaches the report, and explains every difference with its ledger row or owner decision. No difference goes unexplained."

Baseline creation used `scripts/public-api-snapshot.sh --write <clean-v0.6.0-worktree>`. This mode is reserved for the approved baseline, and requires the exact release commit.
