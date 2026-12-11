# R-LATEST-0 foundation checkpoint

**Work in progress.** This branch starts at PR #7’s merge, `d7f3c7f16bb58ecbac5907b4ee58ee9946cb5c66`. The `v0.6.0` tag still resolves to `b9a7a5040188eb7ff44677c3e7476fdb8022e594`. The branch imports the latest base directly. Existing RustUI changes and tests stay available on that tag for before-and-after validation.

## Imported source

Each archive SHA-256 matched its crates.io index record. Every archive member’s blob ID and Git mode matched the corresponding vendor commit. Each import commit has the corresponding vendor commit as its second parent, with exactly its tree at the owned path. Review the import commits before the separate manifest adaptation.

| Owned path | Version | Import commit | Second parent | Imported tree |
| --- | --- | --- | --- | --- |
| `crates/rustui-gpui-fast` | `0.1.20` | `06371100b784a570cefd402eb29c345632b9afb8` | `479d4f11c49ae14c731d848a2e37440174109ed1` | `8a4eb87b82fb364ebe70a3f0828ebb9765e69aa6` |
| `crates/rustui-gpui-fast-platform` | `0.1.20` | `f6b80cdd782f51b89ada88060b09f000f5b94ebd` | `0118c1666755fcc31c0bfffb1a329c28c1021f48` | `611fd1765678e54199baecd4c46cd038c3e2fb60` |
| `crates/rustui-gpui-fast-macos` | `0.1.20` | `5e9b2b7fbb17aa23b0161032b0143fe2651e3b22` | `490b09aa00d0786f101c88a8bf15340f1ef7a48f` | `73ab568b59ec2fa78d0e6291f4f54a0a49119f52` |
| `crates/rustui-gpui-fast-apple` | `0.1.20` | `f1ee763bfa39177bd2afedff32869b86f85e24b6` | `e90592285249e81b3133db24efaacf155fc92519` | `d22ef43d3711c5915b3c3f316ddc50b356af1f35` |
| `crates/rustui-gpui-fast-macros` | `0.1.20` | `920edcf46c5fd84017c87df0e9114cae9db61ec6` | `67c855da707597a47591e9ff6c3c8b8a857563d9` | `2bd24a612912888b72ef2886beeb02f8b3d13aac` |
| `crates/rustui-gpui-base` | `0.12.0` | `b1aba6906d973a8c5428bfeb4a342568cab44995` | `5e1e297eca6f0f7f704182768b6be2d2dad20577` | `f7b14b81c0d0eff64ebd87a894d6532ec60ce7f0` |
| `crates/rustui-gpui-component` | `0.12.0` | `e6dd8524527de49945c1e4f3a241a2c6e07a81e3` | `77869f2d8fbe5b16091d50dfc4ddbc78e2fb710c` | `99bd801e1241e0dd73322e33e3f77cccc0069a1c` |
| `crates/rustui-gpui-kit-assets` | `0.12.0` | `174f237b9775121f8b388de25030c84cf4d78038` | `23997bc5d976f9139df513c7e8f6eed4e5346071` | `9d72c44344edcbf9595b8cc6dc37da10fac9a3a4` |

The manifest-only commit lists all changed lines. It aligns owned paths to one Fast instance, swaps the Kit inspector macro dependency to Fast, enables Fast explicitly for Kit and removes the Pre engine feature routes. The browser dependency resolves to Fast Web for static graph validation. The imported Fast platform depends on the Pre iOS implementation upstream. Its iOS dependency edge is excluded here because RustUI has no supported Fast iOS replacement. iOS support requires a Fast implementation before it can be enabled. The previous Pre implementation files are retained as porting references and stay outside the resolved workspace graph.

## Dependency resolution

A targeted offline update of gpui-pre-bench-metrics reconciled the root lockfile with the already edited family requirements. `cargo vendor --locked --offline --versioned-dirs` generated 797 registry directories. This checkpoint adds the 32 new ones after verifying their package digests against Cargo.lock and every listed file digest. Existing directories remain for baseline verifiers and approved fixtures until equivalent checks and notices are available. The cosmic-text 0.19.0 path override and the existing block 0.1.6 sources remain.

Locked offline Cargo metadata succeeded. Cargo’s workspace trees include normal, build and dev dependencies plus features. The graph check is static on all four targets.

| Target | Package/version pairs | ZED-ENGINE packages |
| --- | ---: | ---: |
| `aarch64-apple-darwin` | 476 | 0 |
| `wasm32-unknown-unknown` | 428 | 0 |
| `x86_64-pc-windows-msvc` | 447 | 0 |
| `x86_64-unknown-linux-gnu` | 486 | 0 |

No ZED-ENGINE package appears in the 813-package root lockfile. Non-engine gpui-pre helpers remain where required. This graph verifies dependency resolution and does not establish runtime parity.

## Native build checkpoint

The locked, offline macOS workspace builds all targets with GPUI Fast 0.1.20 and GPUI Kit 0.12.0. The inspector-enabled Base and Component fixture passes its reflected StyledExt and prefix-spacing tests (L-0178, L-0179). Pointer, keyboard and accessibility input use the same minimum-relative slider grid (L-0046). The public date binding retains chrono, including values beyond jiff’s civil limits. Interactive navigation at those extremes is pending (L-0191).

The release preflight now verifies the archives, trees and second parents of all eight package imports. The standalone consumer resolves the same owned engine with an empty Cargo home and a locked offline build. The origin audit verifies all 1,000 vendor directories, including the 32 additions. The regenerated native release notices cover 439 observed packages and have zero unresolved collection gaps. The hosted preflight passed in [the round 2 run](https://github.com/abouzoubaa/rustui2/actions/runs/47173787714), which then reproduced the six G5 failures in the live source tests. These checks address the old version, replay, offline resolution and vendor inventory failures reported by the [original PR run](https://github.com/abouzoubaa/rustui2/actions/runs/47157381068). Exact patch replay still runs on the tagged v0.6.0 source.

The public rustui snapshot matches v0.6.0. The Fast and Kit reference comparison assigns every difference to its upstream package change or migration ledger item. [API comparison](public-api/reports/R-LATEST-1.md)

Native test and work-budget failures remain open. The release-source suite also identifies six G5 checks for the frame scheduling batch. The foundation PR stays in draft through final parity validation and owner approval. The authorized retry of [main CI](https://github.com/abouzoubaa/rustui2/actions/runs/47141628631) succeeded on attempt 3. [Known failures and decisions](KNOWN-FAILURES.md)
