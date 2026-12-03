# Supported public API configurations

The snapshot target is `aarch64-apple-darwin`. These are feature sets of the RustUI checkout's library sources, as selected by the existing checks. A Cargo check or test can select multiple build units for the same dependency. The table lists the ordinary target library features, including dev-dependency feature unification where Cargo applies it.

| Crate | Snapshot configuration | Effective features | Build evidence |
| --- | --- | --- | --- |
| rustui | default | No opt-in features | scripts/verify-release.sh:130,146 build the native example and shipping Playground. |
| rustui | test-support | test-support | scripts/check.sh:13–15, .github/workflows/ci.yml:154. The lab and Playground dev edges select test-support at apps/rustui-lab/Cargo.toml:27 and apps/rustui-playground/Cargo.toml:11. Native smoke also builds it at .github/workflows/ci.yml:206. |
| rustui | p2-counters-test-support | p2-counters, test-support | scripts/check.sh:24 tests the staged lab with p2-counters. apps/rustui-lab/Cargo.toml:18,27 supplies the normal and dev feature requests. |
| gpui-fast | default | default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11 | scripts/verify-release.sh:130,146. Cargo.toml:46–48 and the selected platform and Kit dependencies determine the effective set. |
| gpui-fast | test-support | default config plus proptest and test-support | scripts/check.sh:13–15,24 and .github/workflows/ci.yml:206 via rustui's test features and dev edge (crates/rustui/Cargo.toml:10–12,32). |
| gpui-base | fast | gpui-fast | scripts/check.sh:13–15,24 and scripts/verify-release.sh:130,146 through Cargo.toml:49. |
| gpui-component | fast-rust | gpui-fast, tree-sitter, tree-sitter-rust | scripts/check.sh:13–15,24 and scripts/verify-release.sh:130,146 through Cargo.toml:48 and crates/rustui/Cargo.toml:20. |
| gpui-kit-assets | fast | gpui-fast | scripts/check.sh:13–15,24 and scripts/verify-release.sh:130,146 through Cargo.toml:50. |

The native release workspace, integration and consumer checks at scripts/verify-release.sh:134–138 use the same product feature routes. Existing GPUI Kit 0.9 fixtures are separate sources and resolutions. The core fixture compiles the original GPUI package and runs its test-support proofs (scripts/check_kit09_core_stack.py:193–218, .github/workflows/ci.yml:142). The family fixture compiles Base and Component in its fixture defaults (scripts/check_kit09_family_stack.py:391–400) and exercises Component's test-support route, adding tree-sitter for the syntax proof switch (scripts/check_kit09_family_stack.py:615–624, .github/workflows/ci.yml:146). Those fixture configurations do not build the owned Fast-backed crates in this table. The Fast candidate verifier at .github/workflows/ci.yml:150 checks patch state. The family fixture's all-features metadata command is resolution evidence, not a library build.

To reproduce the feature selections, run `cargo tree --locked --offline --target aarch64-apple-darwin --prefix none --format '{p}|{f}'` with `-p rustui -e normal,build`, `--workspace -e normal,build,dev`, `-p rustui-lab --features p2-counters -e normal,build,dev`, or `-p rustui-playground -e normal,build,dev`.

## Not built today

- Standalone production RustUI with only p2-counters and no test-support edge.
- The owned Base and Component crate manifests standalone with inspector explicitly enabled.
- Fast with all features, Fast with defaults disabled, or Kit's owned crates with GPUI Pre enabled.
- Standalone Assets with its Fast feature disabled.
