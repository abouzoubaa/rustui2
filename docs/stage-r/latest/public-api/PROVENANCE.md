# Snapshot provenance

- Tag: `v0.6.0`.
- Commit: `b9a7a5040188eb7ff44677c3e7476fdb8022e594`.
- Root Cargo.lock SHA-256: `64725a40aca6678ee317b48722135e8406eed0ad88b73e78885ec6a87108f0b5`.
- Verified empty output from `git diff --stat v0.6.0 d96c15a6579b48ebc7c1250c5ae3bf720e7da929 -- Cargo.lock crates apps`.

```sh
rustup run 1.100.1 cargo install --locked --version 0.52.0 cargo-public-api
rustup toolchain install nightly-2026-09-01 --profile minimal
scratch=$(mktemp -d)
git -C "$PWD" worktree add --detach "$scratch/wt" v0.6.0
scripts/public-api-snapshot.sh --write "$scratch/wt"
git -C "$PWD" worktree remove "$scratch/wt"
```

The writer selects each configuration using `cargo +nightly-2026-09-01 doc -Z build-dir --lib --no-deps --target aarch64-apple-darwin --locked --offline`, with `RUSTDOCFLAGS='-Z unstable-options --output-format json'`. It uses the following package and feature selections:

```text
-p rustui -p gpui-fast -p gpui-base -p gpui-component -p gpui-kit-assets
-p rustui -p gpui-fast --features rustui/test-support
-p rustui --features rustui/p2-counters,rustui/test-support
```

For each JSON file it runs `cargo +nightly-2026-09-01 public-api --color never --rustdoc-json <file>` and sorts the listing in the C locale. Hashes below cover the headers and lists.

| Snapshot | Lines | SHA-256 |
| --- | ---: | --- |
| gpui-base-fast.txt | 41875 | `a182c3a3c29c5bc4803b15aaad655beada01821888c2c5ef9ff55601d399b3b7` |
| gpui-component-fast-rust.txt | 30119 | `5272df1e03df5632f557364a15a840cf87739040fd8b28b988b56b4c1cfe0039` |
| gpui-fast-default.txt | 143420 | `a154be297c50b15e9de36d4682ee3cff1f69143db1216988143467811925401d` |
| gpui-fast-test-support.txt | 144787 | `3d82064a8b1532c4df946ab70667107a1af940f7843fae8a1804f8819e908e4e` |
| gpui-kit-assets-fast.txt | 2035 | `2059d9f479ec4ec7639a1a7974d67f9c2f243f662cb1f96f54b84da53d07bd64` |
| rustui-default.txt | 38276 | `6aabb72014704126a22d3c04ee17b841bb12797cd95e20e58938a80e443f7a89` |
| rustui-p2-counters-test-support.txt | 38276 | `597892f5474254e10e1e16d2a4209d0fde97c942e76909c7a5391bb4863ecd54` |
| rustui-test-support.txt | 38276 | `7ab1f4064f0811f5b9f840732ee5621fd3b85df2e5c0ef6e50423d45e3421e71` |
