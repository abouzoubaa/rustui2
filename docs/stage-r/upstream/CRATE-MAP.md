# Crate map and upstream overlap — WIP

**NOT DONE — steps 8–10 and 15 are blocked by a substantive nearest-package validation failure.** Six Kit commits touch the independent, unpublished `gpui-base-examples` package at `crates/base/examples/native/`. The current overlap-v2 generator incorrectly assigned those paths to parent package `gpui-base`. Both overlap-v2 CSVs and their aggregate counts are unaccepted WIP pending correction and full revalidation. The verified baseline crate-map, archive branches and two-merge scratch evidence remain preserved.

Affected raw paths: `crates/base/examples/native/Cargo.toml` (six commits) and `crates/base/examples/native/src/bin/scroll_bounce.rs` (one of those commits). These paths must be resolved through their actual nearest package or marked possible conflict; they must not inherit the parent's package identity.

| Upstream commit | Release | Actual nearest package |
| --- | --- | --- |
| `f697c3133d55c64fa8a5b67926147fb3dadd276d` | v0.10.0 | gpui-base-examples |
| `69dab1accf3570bf3c0974bc32241bb031cc0b1b` | v0.11.0 | gpui-base-examples |
| `da0850fb837b0514bb6835c091846a0c62ad8cae` | v0.11.0 | gpui-base-examples |
| `e97fe438129c5e4ccab504f2e6fafd9a4e396bba` | v0.11.0 | gpui-base-examples |
| `87db56f32b63d2052ed0fa536f78765507108891` | v0.12.0 | gpui-base-examples |
| `7fa360ad951364126c9d76b4842e2765b054c19f` | v0.12.0 | gpui-base-examples |

The owner-authorized recovery distinguished routine execution errors from substantive validation failures. This later audit found the latter, so work stopped without correcting or waiving it. Required resumption: honor every nearest nested manifest on both rename sides, regenerate overlap-v2 and all totals, repeat the data audit, request review on the new final head, and satisfy CI before any merge. No authorization to continue past this new stop has been received.


Baseline main: `eaf4bd71ba24b337e19fb33cb025c28b936cdbee`; Cargo.toml and Cargo.lock are unchanged from RustUI v0.6.0 (`b9a7a5040188eb7ff44677c3e7476fdb8022e594`). This ticket changes documentation/data and isolated vendor/scratch branches. It adopts no upstream code into main.

51 crate-map rows: **51 verified, 0 unverified, 0 UNEXPLAINED Rust files**. The comparison identifies 314 modified/RustUI-only `.rs` files: 155 in 13 owned crates and 159 in vendored folders. Every file is attributed below. The 38 vendored folders comprise 24 pristine copies and 14 copies with approved RustUI changes.

Verification requires authenticated package-checksum provenance for a vendor folder, or its owned-folder creation/copy evidence, and zero UNEXPLAINED files. Byte-identical Rust-source percentages are supporting evidence only. Optimization labels identify retained changes through approved patch hunks and named ticket evidence; they do not accept a new performance result or waive an existing measured gate.

## Package census and default macOS graph

`cargo metadata --format-version 1 --locked --offline` and `cargo tree --locked --offline --target aarch64-apple-darwin --edges normal,build --prefix none --format '{p}'` ran with Rust 1.100.1. Default members are `crates/rustui` and `apps/rustui-playground`. “Compiled” below means selected in the default normal/build dependency graph, including proc macros; selection is established by the target-filtered graph; the unchanged pinned workspace also passed `scripts/check.sh`. Registry packages resolve through `.cargo/config.toml` to `vendor/`. Path packages resolve to committed `crates/` sources. Baseline versions are read from Cargo.lock and metadata, not inferred from folder names.

| Package | v0.6.0 version | Source | Resolved folder | Default macOS |
| --- | --- | --- | --- | --- |
| gpui-base | 0.9.1 | path / RustUI-owned | crates/rustui-gpui-base | True |
| gpui-component | 0.9.1 | path / RustUI-owned | crates/rustui-gpui-component | True |
| gpui-component-macros | 0.9.1 | registry → vendored | vendor/gpui-component-macros-0.9.1 | True |
| gpui-fast | 0.1.14 | path / RustUI-owned | crates/rustui-gpui-fast | True |
| gpui-fast-apple | 0.1.14 | path / RustUI-owned | crates/rustui-gpui-fast-apple | True |
| gpui-fast-linux | 0.1.14 | registry → vendored | vendor/gpui-fast-linux-0.1.14 | False |
| gpui-fast-macos | 0.1.14 | path / RustUI-owned | crates/rustui-gpui-fast-macos | True |
| gpui-fast-macros | 0.1.14 | path / RustUI-owned | crates/rustui-gpui-fast-macros | True |
| gpui-fast-platform | 0.1.14 | path / RustUI-owned | crates/rustui-gpui-fast-platform | True |
| gpui-fast-web | 0.1.14 | registry → vendored | vendor/gpui-fast-web-0.1.14 | False |
| gpui-fast-wgpu | 0.1.14 | registry → vendored | vendor/gpui-fast-wgpu-0.1.14 | False |
| gpui-fast-windows | 0.1.14 | registry → vendored | vendor/gpui-fast-windows-0.1.14 | False |
| gpui-kit-assets | 0.9.1 | path / RustUI-owned | crates/rustui-gpui-kit-assets | True |
| gpui-pre | 0.3.12 | path / RustUI-owned | crates/rustui-gpui | False |
| gpui-pre | 0.3.12 | registry → vendored | vendor/gpui-pre-0.3.12 | False |
| gpui-pre-apple | 0.3.12 | registry → vendored | vendor/gpui-pre-apple-0.3.12 | False |
| gpui-pre-bench-metrics | 0.3.12 | registry → vendored | vendor/gpui-pre-bench-metrics-0.3.12 | False |
| gpui-pre-collections | 0.3.12 | registry → vendored | vendor/gpui-pre-collections-0.3.12 | True |
| gpui-pre-derive-refineable | 0.3.12 | registry → vendored | vendor/gpui-pre-derive-refineable-0.3.12 | True |
| gpui-pre-http-client | 0.3.12 | registry → vendored | vendor/gpui-pre-http-client-0.3.12 | True |
| gpui-pre-ios | 0.3.12 | registry → vendored | vendor/gpui-pre-ios-0.3.12 | False |
| gpui-pre-macros | 0.3.12 | registry → vendored | vendor/gpui-pre-macros-0.3.12 | True |
| gpui-pre-refineable | 0.3.12 | registry → vendored | vendor/gpui-pre-refineable-0.3.12 | True |
| gpui-pre-reqwest | 0.12.15 | registry → vendored | vendor/gpui-pre-reqwest-0.12.15 | False |
| gpui-pre-scheduler | 0.3.12 | registry → vendored | vendor/gpui-pre-scheduler-0.3.12 | True |
| gpui-pre-shared-string | 0.3.12 | registry → vendored | vendor/gpui-pre-shared-string-0.3.12 | True |
| gpui-pre-sum-tree | 0.3.12 | registry → vendored | vendor/gpui-pre-sum-tree-0.3.12 | True |
| gpui-pre-util | 0.3.12 | registry → vendored | vendor/gpui-pre-util-0.3.12 | True |
| gpui-pre-web | 0.3.12 | path / RustUI-owned | crates/rustui-gpui-web | False |
| gpui-pre-wgpu | 0.3.12 | path / RustUI-owned | crates/rustui-gpui-wgpu | False |
| gpui-pre-ztracing | 0.3.12 | registry → vendored | vendor/gpui-pre-ztracing-0.3.12 | True |
| gpui-pre-ztracing-macro | 0.3.12 | registry → vendored | vendor/gpui-pre-ztracing-macro-0.3.12 | True |

The vendor catalog additionally contains unused packages (for example `gpui-kit`, `gpui-pre-platform` and `gpui-pre-reqwest-client`); they are included in the archive mirrors and folder map for complete vendor coverage.

`gpui-fps`, `gpui-shell` and `gpui-webview` are absent from the baseline lockfile, metadata resolve and vendor catalog. They have no baseline package/version to mirror; their upstream paths remain explicit possible conflicts.

## Verified upgrade pairs

Kit v0.10.0, vendor/Git source commit `f697c3133d55c64fa8a5b67926147fb3dadd276d`, workspace Cargo.toml lines 69 and 75:

```toml
gpui = { package = "gpui-pre", version = "=0.3.12" }
gpui-fast = { package = "gpui-fast", version = "0.1.16", features = ["windows-manifest-provided-by-host"] }
```

Kit v0.11.0, vendor/Git source commit `e97fe438129c5e4ccab504f2e6fafd9a4e396bba`, workspace Cargo.toml lines 69 and 75:

```toml
gpui = { package = "gpui-pre", version = "=0.3.14" }
gpui-fast = { package = "gpui-fast", version = "0.1.19", features = ["windows-manifest-provided-by-host"] }
```

Kit v0.12.0, vendor/Git source commit `7fa360ad951364126c9d76b4842e2765b054c19f`, workspace Cargo.toml lines 69 and 75:

```toml
gpui = { package = "gpui-pre", version = "=0.3.15" }
gpui-fast = { package = "gpui-fast", version = "0.1.20", features = ["windows-manifest-provided-by-host"] }
```

All three pairs match the ticket.

## Authenticated crates.io package branches

Each archive’s SHA-256 equals its HTTPS crates.io sparse-index `cksum` before extraction. Every committed tree was checked against the extracted package’s complete file/blob set, at the root, and every two-line message and parent chain was verified. No upstream tags or refs were pushed. 126 archives verified: 125 requested-version commits on 37 branches, plus the actual `gpui-pre-reqwest 0.12.15` baseline archive for comparison. No branch can be created for a package with zero published requested versions.

| Branch | Version count | Head SHA |
| --- | --- | --- |
| vendor-crates/gpui-base | 4 | 5e1e297eca6f0f7f704182768b6be2d2dad20577 |
| vendor-crates/gpui-component | 4 | 77869f2d8fbe5b16091d50dfc4ddbc78e2fb710c |
| vendor-crates/gpui-component-macros | 4 | c7e5d1d94c6924949225592e7fabb2910bca2362 |
| vendor-crates/gpui-fast | 4 | 479d4f11c49ae14c731d848a2e37440174109ed1 |
| vendor-crates/gpui-fast-apple | 4 | e90592285249e81b3133db24efaacf155fc92519 |
| vendor-crates/gpui-fast-linux | 4 | ccb864daa0fb8d6ee98be89b9631109eaa46747b |
| vendor-crates/gpui-fast-macos | 4 | 490b09aa00d0786f101c88a8bf15340f1ef7a48f |
| vendor-crates/gpui-fast-macros | 4 | 67c855da707597a47591e9ff6c3c8b8a857563d9 |
| vendor-crates/gpui-fast-platform | 4 | 0118c1666755fcc31c0bfffb1a329c28c1021f48 |
| vendor-crates/gpui-fast-web | 4 | 7e61c0e4f0fa60340d91bf27012398f003a42b17 |
| vendor-crates/gpui-fast-wgpu | 4 | 983d02bcc2acbd299712bfc351a4d161fe45a581 |
| vendor-crates/gpui-fast-windows | 4 | d23f584bc999169ac1a2e0e302c538529cc532e5 |
| vendor-crates/gpui-kit | 4 | a135180e20bd436a72825237c046b948249661ed |
| vendor-crates/gpui-kit-assets | 4 | 23997bc5d976f9139df513c7e8f6eed4e5346071 |
| vendor-crates/gpui-pre | 3 | 0900e3106b817cdfaf697ea6aed0e1c2661ad5fe |
| vendor-crates/gpui-pre-apple | 3 | e386c05a6b2f3529f1519faceb5535b6fc9f550d |
| vendor-crates/gpui-pre-bench-metrics | 3 | 2d0331420d7fb2e56129a4b4c57ddff48ba4ef77 |
| vendor-crates/gpui-pre-collections | 3 | 68b9c616224cfec44a9e392d5f84dc4b77de244f |
| vendor-crates/gpui-pre-derive-refineable | 3 | 4208117766f997179eb56ab1ad7314c3f4ae9c80 |
| vendor-crates/gpui-pre-http-client | 3 | 36c6ae0ebdd4c77b06420908c8f3564cafc53397 |
| vendor-crates/gpui-pre-http-client-tls | 3 | 6523591347f34cb2e5bab2c02a324b06d531142d |
| vendor-crates/gpui-pre-ios | 3 | 640d47666777b3aa8cc8efc919de93a4bec22a5a |
| vendor-crates/gpui-pre-linux | 3 | 117c1691e63c730659be2a30d3c3c13a447311b6 |
| vendor-crates/gpui-pre-macos | 3 | 92c0230f79b7c2ccad4ac3e1cdbaa7ffe94e0c04 |
| vendor-crates/gpui-pre-macros | 3 | ce9e988a915318d95a248c495262944a25a4f156 |
| vendor-crates/gpui-pre-platform | 3 | 2ffab07e17246b28f33f467732b96983799c637b |
| vendor-crates/gpui-pre-refineable | 3 | 5e747fee24db08bb6d643042780f8e6ca6ed525a |
| vendor-crates/gpui-pre-reqwest | 0 | N/A: no requested version published |
| vendor-crates/gpui-pre-reqwest-client | 3 | b51273d82ec11678862115e13d0b18165e506f6d |
| vendor-crates/gpui-pre-scheduler | 3 | 8d3f609e69cb93b68c854b307f12ad34393e5ce9 |
| vendor-crates/gpui-pre-shared-string | 3 | e6d4b6d6fa47814b5a1859a17965b957ea8aa3cb |
| vendor-crates/gpui-pre-sum-tree | 3 | f2d51aa1ddefc48ea3c168d92fec3190a2ea44a6 |
| vendor-crates/gpui-pre-util | 3 | d7217b109e1009273848199578c772093739db60 |
| vendor-crates/gpui-pre-web | 3 | eee39f699c5106a9b775edc50ef3ad1abd5c1111 |
| vendor-crates/gpui-pre-wgpu | 3 | 2cd281f9073bd29081b59ff5dd5d90f5cb50e6db |
| vendor-crates/gpui-pre-windows | 3 | 6bc4b132393a42b6c5869f6c5c22306b61e91fa6 |
| vendor-crates/gpui-pre-ztracing | 3 | 9cd5ac80c14435c2a8af831a9671302305838a1f |
| vendor-crates/gpui-pre-ztracing-macro | 3 | 12f7b150d113351b945d6571dd5a18cd717ed387 |

Not published: `gpui-pre-reqwest 0.3.12`, `0.3.14`, `0.3.15`. Its baseline remains `0.12.15`; this ticket does not change a pin.

### Archive checksums and exact vendor commits

| Package | Version | crates.io index cksum | Vendor commit |
| --- | --- | --- | --- |
| gpui-base | 0.9.1 | f3e9ae5237737cfd110d0ff513fcd9c20f97d98ebabd0a73164068177f0aca4f | a2b981a9ae9258961ac454faff5ee432cfd2d52a |
| gpui-base | 0.10.0 | 4f4e5aff50636223b268a687ad5788ec54fa77c8e57ca9e53d158f19e0425d95 | 6dc72be426c9c1be08baee41cd09ba757492f54a |
| gpui-base | 0.11.0 | 604d277dd339c63d13a3016d22a84622cc7511fdfd8e88573c0709088ede3500 | 1fc86b8922ebc772041873d6a01b4f7d56cbf003 |
| gpui-base | 0.12.0 | 0296d93e971b951da67b429d718f38aee2779e14d0dd400fe40ee52e69475d90 | 5e1e297eca6f0f7f704182768b6be2d2dad20577 |
| gpui-component | 0.9.1 | e155c4914bd809d966660610d596f7b57c5cd38979ca2c132215057a91f23f03 | 87ae293d8025d033abd1af5a634090b6341a1673 |
| gpui-component | 0.10.0 | 607c90f6985ac2b96e54102338994eaea143aff521375c6f9e7fc7ecb3ba3646 | 4583ffc6ecac7dc4ad6ebae8119c594f69623d8a |
| gpui-component | 0.11.0 | cdfec0424e4d9d78dcec4b4410e310b43ac1c4ef3efb971cfb63f5855754798b | f5a30cf4c25fa329d64694926e268388c1d7bcbe |
| gpui-component | 0.12.0 | c69c8be4a5f947c555bbd89867529d54166f644831898c27bfe561207633a5c7 | 77869f2d8fbe5b16091d50dfc4ddbc78e2fb710c |
| gpui-component-macros | 0.9.1 | 9676a5d12c59ce295b5c82cc18365ad8b96cb683682e2e74668a56fb92544300 | 30a7769bafd84087fec00f67879f31bdd00b1786 |
| gpui-component-macros | 0.10.0 | 510a438db463e4fcaec876a0cf76c3bfd900bc407207b0bc8c6076f91c09591b | 7da3315ada228a45247f0079034838b7cbf0a180 |
| gpui-component-macros | 0.11.0 | 4b7cd4c54d1521c9453a0d45a8101a642773f78774961fc54d9e8b62a2bdd66d | adfc293bfc9f3eab17a6f5459627093639945b38 |
| gpui-component-macros | 0.12.0 | 3e3b3d551f77c0b3a616857ccccf54a794b0a6b0976e6576269d1e2db1eaba06 | c7e5d1d94c6924949225592e7fabb2910bca2362 |
| gpui-fast | 0.1.14 | f8c3a7e25e5a4789656da980b0316857acbdb72347b5d890d7d0c549bb9fee72 | d2bd3bd159dfac9fbfc1737a9b79ed566a85d275 |
| gpui-fast | 0.1.16 | 7f156153ed82b67b45c6b5ed5d833da14b27eb68ae7828741f64b52691e254d0 | 3d0d223882f8193e1651df28948a5a709633ca66 |
| gpui-fast | 0.1.19 | 4c5e62370ab67c28a7fcb865fa3521cc8dbcfbd52ed7bb38fa81e75db4ee4c30 | bfce9bf408720a800cd778c1c4ffea786b7c90bb |
| gpui-fast | 0.1.20 | 1d98b09cda49731ea8371d5fd64bf56483637fd226aa38d3c68fcbc7d327e112 | 479d4f11c49ae14c731d848a2e37440174109ed1 |
| gpui-fast-apple | 0.1.14 | 7d1934376409ef93257473cfd1cba16bbc825a3a3afc437410de73208cfd8364 | cd8fc109e94f7ff0dee7d9327489324a25c7bff4 |
| gpui-fast-apple | 0.1.16 | 52c8337a6ca2fcbaf574e3e78495b29ff92a06932523c1e7e005f0fb37c6ce48 | ea838a8318150153f254b07a3e3f336444fbe73e |
| gpui-fast-apple | 0.1.19 | 3688b6fbeaf1c0d06f7f1aad62a9f8014d65f83e9f88f47ff5fbd3d08a2657a2 | cf13504128ca2d9ad155773dd4e58b0c79959cc1 |
| gpui-fast-apple | 0.1.20 | 1bd1e9537d02448ca8617e341a6c7fafef181cc92d7daf9921f2eecf278a2314 | e90592285249e81b3133db24efaacf155fc92519 |
| gpui-fast-linux | 0.1.14 | 0409042721bd50ed8c538e13cb13f6d92f5adeade2e2a284a41d32c704c2eef1 | eea6dc838c447bb7b1a2948c8086ea4f81be09e1 |
| gpui-fast-linux | 0.1.16 | 442fb7af8c998c77749ed68d64fccc019ebc9938f42d55e6ebc86ac7f9ef6bec | 0f081f47a2c675f851f107acde61abce00e3cc7e |
| gpui-fast-linux | 0.1.19 | 071e92b9ec4553a13d9b5b623cb133ee8b1fa1d301ba2101844e2d2aa641f9c6 | 32339aa3f235e8254997a58524b4280b55c0e1ab |
| gpui-fast-linux | 0.1.20 | 23a255287588d2ac6e06a959766d0d986c41e6cdd4f0e34ee4fa23c3fea59499 | ccb864daa0fb8d6ee98be89b9631109eaa46747b |
| gpui-fast-macos | 0.1.14 | 192b5731d190f840ad7868d1bb8c1c1fe70007a747cc8d2f60700699ca4318e0 | ba877161ac09d9d7dfe43a4027b0e0d4de102fd7 |
| gpui-fast-macos | 0.1.16 | bcc07eff9d26477dad2c75809c083bda8ab0fa61a8fee60b46cc28c48b5a7a1d | 03c411e6aafcb31453d834f99f84d8fbe2e0d125 |
| gpui-fast-macos | 0.1.19 | fdd942d0efb252055a70d7ee8117e28e4327a58997b41899c8fac6ce46e757e4 | cff8c8d314698b091d1cdd3b978918ca8224ab9d |
| gpui-fast-macos | 0.1.20 | e7f699143f8229ff718cf041d7bdf83920b7918d4ee205331f72faa88702489f | 490b09aa00d0786f101c88a8bf15340f1ef7a48f |
| gpui-fast-macros | 0.1.14 | 269fc24ab55f85d5fb90ce812b3e6adcf5ad0bdccc79a08aa9ddd88a3a477494 | 090c99e66b31093882ef255277dfcaa9145fcf75 |
| gpui-fast-macros | 0.1.16 | a926cfbda4204e849bb17a09872298d92838157088a7a3c32d9b31324ccaac8a | 8ee23e353918bb9ecde8c766ffefc706e3b1fd95 |
| gpui-fast-macros | 0.1.19 | 16cfa16e2c6ccbd380a63404fb13c121e6251e5de66b53917c02b295394725e2 | f55561dc663a215cfe835751983e167d5813356c |
| gpui-fast-macros | 0.1.20 | f95b2cbeb5868d79bdacb7116dbcbaa5baf1707f6af86c5d40877599c2f40b8c | 67c855da707597a47591e9ff6c3c8b8a857563d9 |
| gpui-fast-platform | 0.1.14 | df86a665111fb86fe149c6d72660777d17bcf2af9133079459faf7bda0b3f756 | 538ff0b415a2a120d67fce0e50c5ed382c82422c |
| gpui-fast-platform | 0.1.16 | f635166b148a1d4097d75d41620b5bc477be2e17ca122b56b1ff8a82330f993a | 0d2d3345a779e52baef397ed7f7cc78113030c3e |
| gpui-fast-platform | 0.1.19 | e2f21198a335e1a5825a3d07ac0bd777bdd05096e2dc029a239cd3131de99c68 | b7542654d90d2819289390e0fa2c1051955c80ce |
| gpui-fast-platform | 0.1.20 | 93ca52a052a77eef6e27dd088af5a2158a2ea6574cd0f71da7b250b5763de582 | 0118c1666755fcc31c0bfffb1a329c28c1021f48 |
| gpui-fast-web | 0.1.14 | f01164798296dafad1d7608e2385f28145d36ae180cfef4d5d5ac737d323815a | 481422b41e8d7803be29049c0655df0156aa0b56 |
| gpui-fast-web | 0.1.16 | a0a5719c2ca90add59e8639886fadbcdebad658e750e8e99ec87b22eaf0ad24c | 1ae0e025b2083e3c57afea8be4a328048c5827de |
| gpui-fast-web | 0.1.19 | fd71748f4b0cf9f882c39ec6acfb1088f035f176255e1e01a16ce94d290d9505 | 15ea58a0ae2e285ecd5d68c0989c82dbc7860365 |
| gpui-fast-web | 0.1.20 | cc81455ca7f4b05f4b14bb64c81c6325a601d1a129a500bb2161e6a548a52fab | 7e61c0e4f0fa60340d91bf27012398f003a42b17 |
| gpui-fast-wgpu | 0.1.14 | 7cfa13d90b546bec059b6e1c08969b45236d64beb89a96cc6bc54d0df19466ce | 0348846147dcebcb34c2b3577c50cdebf46b75f0 |
| gpui-fast-wgpu | 0.1.16 | 846b898f14d55f6e107521fde8ec045a971af6225d6a51410c5514bc2f8bf334 | 2e1027c00df7a9a800a9308f3b9a7ecdd7576ba6 |
| gpui-fast-wgpu | 0.1.19 | 4ae3cf1a515694f25b13f55472239a98f5a8986034887841e54e3a9e350e2669 | 5119a863bf34168b5f05786e28c78b6fd76baa31 |
| gpui-fast-wgpu | 0.1.20 | 4eae5509a5171f8291ebcf4d9821dba934be2b6604b0747ff8b79119f2b410bd | 983d02bcc2acbd299712bfc351a4d161fe45a581 |
| gpui-fast-windows | 0.1.14 | a89bfdc3a922a29f83611fc7f01642533d35260a7f86aa9befb14f2b6dcca093 | 9851acef0483aa89a33ac474e0e23bb07bef287c |
| gpui-fast-windows | 0.1.16 | eefc0adacde37f6d5291225177d5ba90e5cf51274b0d9a4ef4201e0a801e8aa9 | 68a6731b332c76d4feea7cb7243b7724ed68228f |
| gpui-fast-windows | 0.1.19 | 8051f3079f399692b4cddbcd413f08610a0bd30732e051ce5f9d0de331e3a9a5 | 7004ed9e2b92f9f90394474d4322acdec894a1fa |
| gpui-fast-windows | 0.1.20 | 74100824cbab93f845b44295743b182280c71001af05dfd16c35f9ad1a68a97b | d23f584bc999169ac1a2e0e302c538529cc532e5 |
| gpui-kit | 0.9.1 | aca1dedfea73645b60b5893c9c16de0b1396f2cf4251d19e5f03a295c1b61879 | f332c6d522732b7b69dd0eebf66400a1363eb5e6 |
| gpui-kit | 0.10.0 | 228cc61c0a71c4908af2e903807a81d2deabc03ec0be7f22189d43cf552af098 | 36312800e71233e7e170a5601af2c87e55738a61 |
| gpui-kit | 0.11.0 | 60c0655c4af9fe268693531ebfe6d322809e7771e8a5cd5faceca358d479dd90 | 618e1898306a646f2cf1f6b4e7020ac5ad75edb0 |
| gpui-kit | 0.12.0 | 6384e5a98e163677bffbcc4f31dd6de304ea3ec7732d7d605c85dd937992c33f | a135180e20bd436a72825237c046b948249661ed |
| gpui-kit-assets | 0.9.1 | cb5abe0bbd8f9226170c8726e529f6574519e297e9ed1bde86d5fd4d3536079a | 686b47adf966c2e7537d59c43a3a90bfd9addfe7 |
| gpui-kit-assets | 0.10.0 | 655474e0a0069db561d7d4029f84de59e41c0f1afff2301b23e00329968d3148 | 2516f27b0c16d66d6057cd685cc646938e68efbd |
| gpui-kit-assets | 0.11.0 | 003d6a55cfa4fff4f44247a162443a48a949faaa19e8687c51c4fe5ed793a539 | 7dffacd15dedf57554170ce0869dc901acc58613 |
| gpui-kit-assets | 0.12.0 | 43d918654cdd31b25a23a0a200239dafb8e5fbdb96da7299eecafc18ddbe5506 | 23997bc5d976f9139df513c7e8f6eed4e5346071 |
| gpui-pre | 0.3.12 | 29db89613527079737f53752eab27fb65c9a7dd94979256c65a0e590c9fd34d8 | 58e6b927eace3fda64de61926ce59218b6442ad2 |
| gpui-pre | 0.3.14 | ab22c23c1304a0b3f34f64568f59a4ce2abbfab3727273a90c66b37924d31089 | 5f034c5dc63e9519cd89c1161ce5fd8c3b040bfe |
| gpui-pre | 0.3.15 | 933811cd383807da1024c6804f7edc070075d2459c36b2f6981e159f11407086 | 0900e3106b817cdfaf697ea6aed0e1c2661ad5fe |
| gpui-pre-apple | 0.3.12 | a460605ec4e8cbcc9b213462a84b1d6cc3efe4ed8f0e18669659f07b2d5c6aec | 8fe0a453729217c043eb4085be805279e0aad6cc |
| gpui-pre-apple | 0.3.14 | 1f1a823038fb3da6b9661135f5f8a5d8954c6ab1bda0670185485a13291087aa | 6d02537f8d897413468463db4cef8f970bd57ec1 |
| gpui-pre-apple | 0.3.15 | 37ade52bf2059ba94ee7f28717c7ebf08a826aca63c9a0590bd40564ed9fce09 | e386c05a6b2f3529f1519faceb5535b6fc9f550d |
| gpui-pre-bench-metrics | 0.3.12 | db6a8ff719fdc3da4f5f497b5d39c5545634424073f94943b003c818fc95e1d5 | 8989e061cd333e9e13596160d374bf7129321d34 |
| gpui-pre-bench-metrics | 0.3.14 | 424dbf6d5d2351ba8372aa5625d745425a0e2add5fe4ed6c90da7b2c8cfcf5b2 | 1af2c893320d4da0e687dc242b036f0c772ccb0b |
| gpui-pre-bench-metrics | 0.3.15 | 0b94e10ae6595473c25c9d58216939f7d5297a38838067cd5905860af2aa9c46 | 2d0331420d7fb2e56129a4b4c57ddff48ba4ef77 |
| gpui-pre-collections | 0.3.12 | cb60ece401b399fd5ec13911915b407b0c6efa1f6c9a9f66201aaac56c7ec39d | 93dad44310635ef6c89b542a4d17e9235f19ffe4 |
| gpui-pre-collections | 0.3.14 | b18fcff56173d6930f2dce25e5b1243865809a362f2e2b7e25095cd0f101f9a1 | eebc595fa840c3eafcc7f838383534703def1628 |
| gpui-pre-collections | 0.3.15 | 8528df1edece528a0a498cb5a9f3c36ef786f4916a6a3372913000f357b35e65 | 68b9c616224cfec44a9e392d5f84dc4b77de244f |
| gpui-pre-derive-refineable | 0.3.12 | aeb2a3f5e6c9f300f432ae7989a81b262953ccfb3f9385be51cdc3303aef8858 | ef38d67784bc8ef7e227b4525e9b49e2e4b45829 |
| gpui-pre-derive-refineable | 0.3.14 | bf8fc665c9a323de64cc96e1137830c840599622de0aa261c5e1fbf527dc0e95 | adb7e9e7a5594135fa3681cb889dbc0354de52dc |
| gpui-pre-derive-refineable | 0.3.15 | 6c8a776ffce34129ce651869249e791707b6db094d7a39f4e00d3ef2cbe695e3 | 4208117766f997179eb56ab1ad7314c3f4ae9c80 |
| gpui-pre-http-client | 0.3.12 | 55245de7e3b6e219596fd98bb29555d6e3fe44c055d025960affeb11b894c048 | 557d821210f26922f67961c96d9ecaf8af119399 |
| gpui-pre-http-client | 0.3.14 | 440eb71f2d746612f6527b08f9606b1688b39307b84b6a6dc9996f39ccd0a24d | 6cfb0ffd5dc6c1c1e47e22a805012d98234f48da |
| gpui-pre-http-client | 0.3.15 | 1dc6edb8f69c70e4a704e48e5c88b3f09b08fb4eafba0066550f974994f3213e | 36c6ae0ebdd4c77b06420908c8f3564cafc53397 |
| gpui-pre-http-client-tls | 0.3.12 | 8198d884ff64f2ae87bce95dfee1d9deeca11f3b8201803e56111015d47b2455 | 1887de43baeae06efa397ce1028646872bd6eb68 |
| gpui-pre-http-client-tls | 0.3.14 | 2aec285c608baac7151e1850ea7a347fb9b94d59bfbf65df635450fdd24577a9 | a746ed53a2ee963b7c874135301ef0cccfbcf684 |
| gpui-pre-http-client-tls | 0.3.15 | 79cb71cea20196bc126e3b59794da183dfca1424241f1bb44846b191f28dcb62 | 6523591347f34cb2e5bab2c02a324b06d531142d |
| gpui-pre-ios | 0.3.12 | 10656f6db4bbedb60bd7fcbb8a70f7c7eeee45bc4582fb8933ca807d2ddf52ad | 3cafe29072d321d01ed9fc5302ca7bb2e88fb24a |
| gpui-pre-ios | 0.3.14 | d1b945651b37ab5e3a9d91073aa60c58f2dc7b8c8006655a1c1f1717e015e26d | 2ce1b5254e344a9731d0db99a5c2ddeae887523c |
| gpui-pre-ios | 0.3.15 | 28afeb9c3e8c823b0ce74c05a62464d9650d7061ba740e5ef738354de8315f69 | 640d47666777b3aa8cc8efc919de93a4bec22a5a |
| gpui-pre-linux | 0.3.12 | 54bab418d0b7c027af9495f278619b46887362b3bd6446e246c87c5b0fa167df | 8c348eee9e2a16c20e0ed672e4148fd4b1ede96b |
| gpui-pre-linux | 0.3.14 | 9515d52d8378c5dda95b3b2536d3d05ea2431bc25d1d8bb4cdeb32f21090f4a1 | 79e7f14a9d09043a173231db653fc91619ec2bc8 |
| gpui-pre-linux | 0.3.15 | e91cb845a791ee8ce6b8b150eb2214eda5ccbf23b84367cc366422e2269754cb | 117c1691e63c730659be2a30d3c3c13a447311b6 |
| gpui-pre-macos | 0.3.12 | 2de7d3f4ad51ac387e822495db363fcc1188d349793365731d054444c4cb06ee | 85f67c3ce2faabbff94ed368d589083c811bb131 |
| gpui-pre-macos | 0.3.14 | 23eeb64494000782e17b0ae0ec2c402ba7d76e5918a6af4759e60094fc8d6dcf | aa4e0816c205f53b2cee33c6ea4662e9a4beaf14 |
| gpui-pre-macos | 0.3.15 | 2549aa2c7e494f6ddf9338c2773756aab7dc1770b3c13cb7e017a48c9e240d70 | 92c0230f79b7c2ccad4ac3e1cdbaa7ffe94e0c04 |
| gpui-pre-macros | 0.3.12 | 1c7f67904eced61ed42ae3320a9b4b388aed893f8547fffe9161ec425ad162eb | 2294d03cbc7a4f65ecc8aa131c08e634f72ffb31 |
| gpui-pre-macros | 0.3.14 | 280f44b036dea7d3bcdb6bd89ab8dc3d8a568fa760c4e699d2aeecf8a9646efc | f25335c0a093a8019953d96a034f20ce4c3a22e3 |
| gpui-pre-macros | 0.3.15 | e3d500811c41dcf9da2f441e3f649835ee759783be180e4086a09abfda790417 | ce9e988a915318d95a248c495262944a25a4f156 |
| gpui-pre-platform | 0.3.12 | d2b785bdcbd229f762096aebf4f9ae913bdaa9db49794907cabaf516eb55227b | d0d34df866a904c611345843516e6f9c99cbcbfb |
| gpui-pre-platform | 0.3.14 | 86a2a4a341e905e5dfd6f128ff829509a4053f75e29aa34fa58537a0a3a03ed5 | fc61060bf58dd2f680cb05a8a08c48e6d5badc01 |
| gpui-pre-platform | 0.3.15 | 93bfbabea713b3ff803d9e924f7d681533ba81624aab8b45046aefca5bc8af41 | 2ffab07e17246b28f33f467732b96983799c637b |
| gpui-pre-refineable | 0.3.12 | 4d197569e3b1fd84170f574bb866e95ecbc2625e7ae9443c877150eaf7d53374 | 8302b71720935b7c2d7eefc5f4252dc29145f884 |
| gpui-pre-refineable | 0.3.14 | 8a7ec93fa721adb2e500db837eccf752e96e463f9c370625a808b889f81ef929 | 47f661864a32ad90f2f08e8e520a9954faa2a3c5 |
| gpui-pre-refineable | 0.3.15 | 2041f21e5305662761c3740dd71d814f74128609705843a0177766d1332af9f2 | 5e747fee24db08bb6d643042780f8e6ca6ed525a |
| gpui-pre-reqwest | 0.12.15 | 05be23908e707966824f8c51a609904b7f30739e8d915e120a53c1b995ba964c | baseline comparison only; no requested-version commit |
| gpui-pre-reqwest-client | 0.3.12 | 86152c439d502ac61cf3c42483bd41093bdaf9c1240b42367517218d47481866 | 9a453e5b8bca4ff313ab4051261ce50080284761 |
| gpui-pre-reqwest-client | 0.3.14 | 94d67f70841f259671164be9fe6f5a3fdc32ec627485b70c935fb4d3596737e3 | 868943b4f2b756ea7d355358953b5308435894d7 |
| gpui-pre-reqwest-client | 0.3.15 | b043a301784eb1993a92a5557ba428b34ee48ae39a595a50307494e37c1f1b7d | b51273d82ec11678862115e13d0b18165e506f6d |
| gpui-pre-scheduler | 0.3.12 | b1d3fa97eeb4ea233635b756684affe96db9e29fc2af8cdc269268bd7ff649fc | ee7ed2b9c7703ae2fdd5bd516d262badd7df4a5a |
| gpui-pre-scheduler | 0.3.14 | 0efd46985e7c1179a0a3f8c62db2fceceefb99e08cb1dd8d66cc80ca9db564dd | 87bf084a230022a32dc50ba4d5d6ed1298bea834 |
| gpui-pre-scheduler | 0.3.15 | f50865cd4dc73302b310e039cca71116bea76bfced0c812c6427c261ed649907 | 8d3f609e69cb93b68c854b307f12ad34393e5ce9 |
| gpui-pre-shared-string | 0.3.12 | 63c2ed1e44195079d4461b83a99845aa9a52ce8fcf1516410816670a03d32d94 | 691f0ff2673798b214843e0fbc54350f00ff0d1a |
| gpui-pre-shared-string | 0.3.14 | 8d53b8090312d9191fd6c237eb65a7f0f18deef537ba624aae31e8ec22840963 | 3efe12afda8d8ab6c21619bdd1e67c599162f15b |
| gpui-pre-shared-string | 0.3.15 | 281e9f7b61554499ce223a896d40db73dd0b3f7258257b0fddfd04cffff05876 | e6d4b6d6fa47814b5a1859a17965b957ea8aa3cb |
| gpui-pre-sum-tree | 0.3.12 | 6085e61458366decd21491396b0b90b3adf928f2ec27e170c4d3c9fba455d536 | 0815cb0a606ca291c7be1725a8a85ca86f338c3d |
| gpui-pre-sum-tree | 0.3.14 | df9e1b9875f0d1e73a51740ec5c29704a726e37677323b40573b5bcb2e82f319 | f402d6a8869e9e9ab809c7db72c855d7fd1caf54 |
| gpui-pre-sum-tree | 0.3.15 | ddaa170ac0b4e15766ddf124f752677e74ea29df827f4dd3f8d292e62641e2b9 | f2d51aa1ddefc48ea3c168d92fec3190a2ea44a6 |
| gpui-pre-util | 0.3.12 | 52ead57ff96b5a34e71d64758080347066d667e0c4bd4ff71e85f3a50643fa3e | c36c0d89713ffeef363b42637783adc52487932d |
| gpui-pre-util | 0.3.14 | 27c41cd20c86d5bcc8e8c86efd075f1c3727b2b2f14c01e2d0f11d8bc11a5c0a | c0fc6a48c0b58b15f02ebda3a76badb3ea539023 |
| gpui-pre-util | 0.3.15 | 98b60b110ffac423e62a2cfebe92d35685945295082b9911d566d1066194c1ea | d7217b109e1009273848199578c772093739db60 |
| gpui-pre-web | 0.3.12 | a85e775c6874257c63f9cf51d99f0aba13b3bc615ed8d47e7d5338e3b5941f6a | 36067fb0ac6a0c0bbba007559fa13a172f515261 |
| gpui-pre-web | 0.3.14 | 4c07064ebec2ae4aad179c3255fe71a5b0f83b9a757d6c767ec7b9c290f4183d | d34ab2d3883d933844ba79b428e9c1657e591b1e |
| gpui-pre-web | 0.3.15 | 783412df5ac80b51280852095362bd50fb02147e97090d319d6f9e347f56c2c7 | eee39f699c5106a9b775edc50ef3ad1abd5c1111 |
| gpui-pre-wgpu | 0.3.12 | dc76608d385f6d0dcbad44504b1bf669dac3b7d7ffa2885acdb7c1c358caf852 | d6f6cddbc71c75b7acb5607478d82c0c983a1b8f |
| gpui-pre-wgpu | 0.3.14 | 2bbfee2ae183cf4bf5b1ee3a73f2b8fd726f0b78861b0c950308f6e9d0a33f2c | 3b69561f1f7e1f331a08c4d711cdaa669942b3dd |
| gpui-pre-wgpu | 0.3.15 | 84c135df80a9c3d2b359653561b47c2ff07658bfab0f87ca68ef2ee3ce44b696 | 2cd281f9073bd29081b59ff5dd5d90f5cb50e6db |
| gpui-pre-windows | 0.3.12 | 7201762420222d5b5ce5bdf0056996199212a3349bfb2457a3a0238c688681f3 | f7abb7b88994f0a31538fac54c4a77ce876ab258 |
| gpui-pre-windows | 0.3.14 | 8badbaa4129a88e4d2fdaa1615fc61b2a59d4ebb2ac36e5de51f75598f0dd992 | dcaa92e5ac055e88b0ee710bc40787b4fbff0035 |
| gpui-pre-windows | 0.3.15 | b0613af77cece0b3ed9086a77a4f799010ff9f0ce2be32766e5eea738a7c1858 | 6bc4b132393a42b6c5869f6c5c22306b61e91fa6 |
| gpui-pre-ztracing | 0.3.12 | 1043bbe8d711baf03e774b03bae6521155f017450b866dcaa987a07d978d660a | 8a08bf34c3424c0559f4e0d4d44e7df72abeedc1 |
| gpui-pre-ztracing | 0.3.14 | aa2a81eaf17ae3c81b118d45ce173e25cd621062c111561b1957660d678d4d4c | 5965fd03b9400f26af44d80795e7acf1c92d0aae |
| gpui-pre-ztracing | 0.3.15 | 4b9131bca50e5f57ae75bc170585f6ffbfca4c6e93f4e3cf8e3420479c137823 | 9cd5ac80c14435c2a8af831a9671302305838a1f |
| gpui-pre-ztracing-macro | 0.3.12 | 85701631a9bbecf47e6d19f145e85e57767e7c50f7192d5b1bf65b5ef43cb373 | 7cdbb34143f5802cf750960156f74e289fee3157 |
| gpui-pre-ztracing-macro | 0.3.14 | f0de0aaa67d6974e0983f6d4ded918b73547db6cb82b61ac2de88576a45b0e81 | 45cae7f1026b477615b0b13da828c344bee7fb6e |
| gpui-pre-ztracing-macro | 0.3.15 | 59b763457f77f231e128f9cd5d29b34a41905f13b6ea8293e4763b479f5b156c | 12f7b150d113351b945d6571dd5a18cd717ed387 |


## Base crates.io packages compared with Git mirrors

Ignore only `Cargo.toml`, `Cargo.toml.orig`, `.cargo_vcs_info.json`, and `Cargo.lock`. “Archive-only” and “Git-only” compare file sets after these four exclusions. All differing and one-sided files are listed below. Fast publication differs materially from its Git tag; the crate-root archive branches preserve the actual published inputs. Kit mappings use authenticated `.cargo_vcs_info.json` paths and revisions. Fast mappings use the published original manifest/lib identity and unique byte-identical Rust-file content, not package names alone.

| Package | Git folder | Identical | Differing | Archive-only | Git-only |
| --- | --- | --- | --- | --- | --- |
| gpui-base | crates/base | 224 | 0 | 0 | 65 |
| gpui-component | crates/component | 282 | 0 | 1 | 0 |
| gpui-component-macros | crates/component-macros | 3 | 1 | 0 | 0 |
| gpui-fast | crates/gpui | 69 | 112 | 1 | 61 |
| gpui-fast-apple | crates/gpui_apple | 5 | 20 | 24 | 1 |
| gpui-fast-linux | crates/gpui_linux | 21 | 16 | 2 | 1 |
| gpui-fast-macos | crates/gpui_macos | 9 | 5 | 2 | 1 |
| gpui-fast-macros | crates/gpui_macros | 12 | 0 | 2 | 4 |
| gpui-fast-platform | crates/gpui_platform | 1 | 0 | 2 | 5 |
| gpui-fast-web | crates/gpui_web | 12 | 9 | 2 | 17 |
| gpui-fast-wgpu | crates/gpui_wgpu | 5 | 21 | 2 | 2 |
| gpui-fast-windows | crates/gpui_windows | 14 | 28 | 2 | 1 |
| gpui-kit | crates/kit | 51 | 0 | 0 | 0 |
| gpui-kit-assets | crates/assets | 1844 | 0 | 0 | 0 |


### gpui-base

| Set | Files |
| --- | --- |
| Differing | none |
| Archive-only | none |
| Git-only | `examples/README.md`<br>`examples/motion/mod.rs`<br>`examples/native/Cargo.toml`<br>`examples/native/src/bin/components.rs`<br>`examples/native/src/bin/motion.rs`<br>`examples/native/src/bin/scroll_bounce.rs`<br>`examples/shared/palette.rs`<br>`examples/showcase/components/accordion.rs`<br>`examples/showcase/components/alert_dialog.rs`<br>`examples/showcase/components/avatar.rs`<br>`examples/showcase/components/button.rs`<br>`examples/showcase/components/calendar.rs`<br>`examples/showcase/components/checkbox.rs`<br>`examples/showcase/components/collapsible.rs`<br>`examples/showcase/components/color_picker.rs`<br>`examples/showcase/components/combobox.rs`<br>`examples/showcase/components/date_picker.rs`<br>`examples/showcase/components/dialog.rs`<br>`examples/showcase/components/dock.rs`<br>`examples/showcase/components/editor.rs`<br>`examples/showcase/components/grid_layout.rs`<br>`examples/showcase/components/hover_card.rs`<br>`examples/showcase/components/input.rs`<br>`examples/showcase/components/link.rs`<br>`examples/showcase/components/mod.rs`<br>`examples/showcase/components/nav_stack.rs`<br>`examples/showcase/components/number_input.rs`<br>`examples/showcase/components/otp_input.rs`<br>`examples/showcase/components/pagination.rs`<br>`examples/showcase/components/popover.rs`<br>`examples/showcase/components/popup.rs`<br>`examples/showcase/components/progress.rs`<br>`examples/showcase/components/radio.rs`<br>`examples/showcase/components/radio_group.rs`<br>`examples/showcase/components/resizable.rs`<br>`examples/showcase/components/scrollbar.rs`<br>`examples/showcase/components/select.rs`<br>`examples/showcase/components/sheet.rs`<br>`examples/showcase/components/slider.rs`<br>`examples/showcase/components/switch.rs`<br>`examples/showcase/components/table.rs`<br>`examples/showcase/components/tabs.rs`<br>`examples/showcase/components/text_selection.rs`<br>`examples/showcase/components/text_view.rs`<br>`examples/showcase/components/textarea.rs`<br>`examples/showcase/components/time_field.rs`<br>`examples/showcase/components/toast.rs`<br>`examples/showcase/components/toggle.rs`<br>`examples/showcase/components/toggle_group.rs`<br>`examples/showcase/components/toolbar.rs`<br>`examples/showcase/components/tooltip.rs`<br>`examples/showcase/components/tree.rs`<br>`examples/showcase/components/virtual_list.rs`<br>`examples/showcase/mod.rs`<br>`examples/showcase/syntect_highlighter.rs`<br>`examples/wasm/Cargo.toml`<br>`examples/wasm/Makefile`<br>`examples/wasm/scripts/build.sh`<br>`examples/wasm/src/lib.rs`<br>`examples/wasm/www/.gitignore`<br>`examples/wasm/www/bun.lock`<br>`examples/wasm/www/index.html`<br>`examples/wasm/www/package.json`<br>`examples/wasm/www/src/main.js`<br>`examples/wasm/www/vite.config.js` |


### gpui-component

| Set | Files |
| --- | --- |
| Differing | none |
| Archive-only | `README.md` |
| Git-only | none |


### gpui-component-macros

| Set | Files |
| --- | --- |
| Differing | `LICENSE-APACHE` |
| Archive-only | none |
| Git-only | none |


### gpui-fast

| Set | Files |
| --- | --- |
| Differing | `README.md`<br>`build.rs`<br>`src/app.rs`<br>`src/app/entity_map.rs`<br>`src/app/test_context.rs`<br>`src/element.rs`<br>`src/elements/anchored.rs`<br>`src/elements/deferred.rs`<br>`src/elements/div.rs`<br>`src/elements/list.rs`<br>`src/elements/mod.rs`<br>`src/elements/text.rs`<br>`src/elements/uniform_list.rs`<br>`src/fast/a11y.rs`<br>`src/fast/bounds_tree.rs`<br>`src/fast/composition.rs`<br>`src/fast/dependencies.rs`<br>`src/fast/dispatch.rs`<br>`src/fast/dynamic_textures.rs`<br>`src/fast/em_metrics.rs`<br>`src/fast/global_id.rs`<br>`src/fast/glyphs.rs`<br>`src/fast/interactive_text.rs`<br>`src/fast/interactivity.rs`<br>`src/fast/layers/background.rs`<br>`src/fast/layers/hover_freeze.rs`<br>`src/fast/layers/input.rs`<br>`src/fast/layers/invalidate.rs`<br>`src/fast/layers/lists.rs`<br>`src/fast/layers/mod.rs`<br>`src/fast/layers/overlay.rs`<br>`src/fast/layers/paint.rs`<br>`src/fast/layers/policy.rs`<br>`src/fast/layers/record.rs`<br>`src/fast/layers/reuse.rs`<br>`src/fast/layers/scene.rs`<br>`src/fast/layers/scroll_to_bottom.rs`<br>`src/fast/layers/tiles.rs`<br>`src/fast/layers/verify.rs`<br>`src/fast/layers/wheel.rs`<br>`src/fast/layers/work.rs`<br>`src/fast/layout.rs`<br>`src/fast/layout_bounds.rs`<br>`src/fast/layout_key.rs`<br>`src/fast/line_break.rs`<br>`src/fast/misc/mod.rs`<br>`src/fast/misc/system_power.rs`<br>`src/fast/misc/touch_fling.rs`<br>`src/fast/mod.rs`<br>`src/fast/number_shaping.rs`<br>`src/fast/path_cache.rs`<br>`src/fast/retained.rs`<br>`src/fast/rounded_clip.rs`<br>`src/fast/rounded_clip_fixtures.rs`<br>`src/fast/rounded_clip_scene.rs`<br>`src/fast/scene.rs`<br>`src/fast/splice.rs`<br>`src/fast/stats.rs`<br>`src/fast/tab_stop.rs`<br>`src/fast/tests/a11y.rs`<br>`src/fast/tests/cached_layout.rs`<br>`src/fast/tests/dependencies.rs`<br>`src/fast/tests/dispatch.rs`<br>`src/fast/tests/dynamic_textures.rs`<br>`src/fast/tests/em_metrics.rs`<br>`src/fast/tests/global_id.rs`<br>`src/fast/tests/interactive_text.rs`<br>`src/fast/tests/layers.rs`<br>`src/fast/tests/layers_lists.rs`<br>`src/fast/tests/layers_oracle.rs`<br>`src/fast/tests/layout.rs`<br>`src/fast/tests/misc/mod.rs`<br>`src/fast/tests/misc/system_power.rs`<br>`src/fast/tests/misc/touch_fling.rs`<br>`src/fast/tests/mod.rs`<br>`src/fast/tests/number_shaping.rs`<br>`src/fast/tests/oracle.rs`<br>`src/fast/tests/path_cache.rs`<br>`src/fast/tests/retained.rs`<br>`src/fast/tests/retained_bench.rs`<br>`src/fast/tests/scene_order.rs`<br>`src/fast/tests/scroll_to_bottom.rs`<br>`src/fast/tests/splice.rs`<br>`src/fast/tests/splice_late_layout.rs`<br>`src/fast/tests/support.rs`<br>`src/fast/tests/tab_stops.rs`<br>`src/fast/tests/text.rs`<br>`src/fast/tests/text_shaping.rs`<br>`src/fast/tests/tracked_entities.rs`<br>`src/fast/tests/wheel_notifies.rs`<br>`src/fast/text.rs`<br>`src/fast/text_style.rs`<br>`src/fast/tracked_entities.rs`<br>`src/fast/windows_manifest.rs`<br>`src/gestures.rs`<br>`src/gpui.rs`<br>`src/input.rs`<br>`src/key_dispatch.rs`<br>`src/path_builder.rs`<br>`src/platform.rs`<br>`src/platform/test/platform.rs`<br>`src/randomized_element_tree.rs`<br>`src/scene.rs`<br>`src/style.rs`<br>`src/taffy.rs`<br>`src/text_system.rs`<br>`src/text_system/line.rs`<br>`src/text_system/line_layout.rs`<br>`src/view.rs`<br>`src/window.rs`<br>`src/window/a11y.rs`<br>`src/window/a11y/debug.rs` |
| Archive-only | `LICENSE` |
| Git-only | `LICENSE-APACHE`<br>`benches/focus_cleanup.rs`<br>`docs/contexts.md`<br>`docs/key_dispatch.md`<br>`examples/README.md`<br>`examples/a11y.rs`<br>`examples/active_state_bug.rs`<br>`examples/anchor.rs`<br>`examples/animation.rs`<br>`examples/data_table.rs`<br>`examples/drag_drop.rs`<br>`examples/example_support/fonts.rs`<br>`examples/focus_visible.rs`<br>`examples/gif_viewer.rs`<br>`examples/gradient.rs`<br>`examples/grid_layout.rs`<br>`examples/hello_world.rs`<br>`examples/image/app-icon.png`<br>`examples/image/arrow_circle.svg`<br>`examples/image/black-cat-typing.gif`<br>`examples/image/color.svg`<br>`examples/image/exif-orientation-rotate-180.jpg`<br>`examples/image/image.rs`<br>`examples/image_gallery.rs`<br>`examples/image_loading.rs`<br>`examples/input.rs`<br>`examples/layer_shell.rs`<br>`examples/list_example.rs`<br>`examples/mouse_pressure.rs`<br>`examples/move_entity_between_windows.rs`<br>`examples/on_window_close_quit.rs`<br>`examples/opacity.rs`<br>`examples/ownership_post.rs`<br>`examples/painting.rs`<br>`examples/paths_bench.rs`<br>`examples/pattern.rs`<br>`examples/popover.rs`<br>`examples/scrollable.rs`<br>`examples/set_menus.rs`<br>`examples/shadow.rs`<br>`examples/svg/dragon.svg`<br>`examples/svg/svg.rs`<br>`examples/system_notifications.rs`<br>`examples/tab_stop.rs`<br>`examples/testing.rs`<br>`examples/text.rs`<br>`examples/text_layout.rs`<br>`examples/text_wrapper.rs`<br>`examples/toggle_headless.rs`<br>`examples/tree.rs`<br>`examples/uniform_list.rs`<br>`examples/view_example/example_editor.rs`<br>`examples/view_example/example_input.rs`<br>`examples/view_example/example_tests.rs`<br>`examples/view_example/example_text_area.rs`<br>`examples/view_example/view_example_main.rs`<br>`examples/window.rs`<br>`examples/window_movable.rs`<br>`examples/window_positioning.rs`<br>`examples/window_shadow.rs`<br>`tests/action_macros.rs` |


### gpui-fast-apple

| Set | Files |
| --- | --- |
| Differing | `build.rs`<br>`src/fast/color_bitmap_fonts.rs`<br>`src/fast/composition.rs`<br>`src/fast/dynamic_textures.rs`<br>`src/fast/font_fallbacks.rs`<br>`src/fast/layers/composite.rs`<br>`src/fast/layers/mod.rs`<br>`src/fast/layers/raster.rs`<br>`src/fast/layers/tests.rs`<br>`src/fast/layers/tile_cache.rs`<br>`src/fast/mod.rs`<br>`src/fast/paths.rs`<br>`src/fast/rounded_clip.rs`<br>`src/fast/rounded_clip_shader.rs`<br>`src/fast/text_system.rs`<br>`src/gpui_apple.rs`<br>`src/metal_renderer.rs`<br>`src/open_type.rs`<br>`src/shaders.metal`<br>`src/text_system.rs` |
| Archive-only | `LICENSE`<br>`README.md`<br>`src/fast/release_gpui/src/color.rs`<br>`src/fast/release_gpui/src/geometry.rs`<br>`src/fast/release_gpui/src/platform.rs`<br>`src/fast/release_gpui/src/platform/app_menu.rs`<br>`src/fast/release_gpui/src/platform/keyboard.rs`<br>`src/fast/release_gpui/src/platform/keystroke.rs`<br>`src/fast/release_gpui/src/platform/layer_shell.rs`<br>`src/fast/release_gpui/src/platform/platform_info.rs`<br>`src/fast/release_gpui/src/platform/popup.rs`<br>`src/fast/release_gpui/src/platform/scap_screen_capture.rs`<br>`src/fast/release_gpui/src/platform/test.rs`<br>`src/fast/release_gpui/src/platform/test/dispatcher.rs`<br>`src/fast/release_gpui/src/platform/test/display.rs`<br>`src/fast/release_gpui/src/platform/test/platform.rs`<br>`src/fast/release_gpui/src/platform/test/window.rs`<br>`src/fast/release_gpui/src/platform/threaded_dispatcher.rs`<br>`src/fast/release_gpui/src/platform/visual_test.rs`<br>`src/fast/release_gpui/src/scene.rs`<br>`src/fast/release_gpui/src/window.rs`<br>`src/fast/release_gpui/src/window/a11y.rs`<br>`src/fast/release_gpui/src/window/a11y/debug.rs`<br>`src/fast/release_gpui/src/window/prompts.rs` |
| Git-only | `LICENSE-APACHE` |


### gpui-fast-linux

| Set | Files |
| --- | --- |
| Differing | `src/fast/composition/mod.rs`<br>`src/fast/composition/occluders.rs`<br>`src/fast/composition/tests.rs`<br>`src/fast/composition/wayland.rs`<br>`src/fast/composition/x11.rs`<br>`src/fast/mod.rs`<br>`src/fast/x11_focus.rs`<br>`src/fast/x11_scale.rs`<br>`src/fast/xim.rs`<br>`src/gpui_linux.rs`<br>`src/linux.rs`<br>`src/linux/wayland.rs`<br>`src/linux/wayland/client.rs`<br>`src/linux/wayland/window.rs`<br>`src/linux/x11/client.rs`<br>`src/linux/x11/window.rs` |
| Archive-only | `LICENSE`<br>`README.md` |
| Git-only | `LICENSE-APACHE` |


### gpui-fast-macos

| Set | Files |
| --- | --- |
| Differing | `src/fast/composition.rs`<br>`src/fast/composition_tests.rs`<br>`src/fast/mod.rs`<br>`src/gpui_macos.rs`<br>`src/window.rs` |
| Archive-only | `LICENSE`<br>`README.md` |
| Git-only | `LICENSE-APACHE` |


### gpui-fast-macros

| Set | Files |
| --- | --- |
| Differing | none |
| Archive-only | `LICENSE`<br>`README.md` |
| Git-only | `LICENSE-APACHE`<br>`tests/derive_context.rs`<br>`tests/derive_inspector_reflection.rs`<br>`tests/render_test.rs` |


### gpui-fast-platform

| Set | Files |
| --- | --- |
| Differing | none |
| Archive-only | `LICENSE`<br>`README.md` |
| Git-only | `LICENSE-APACHE`<br>`benches/atlas_upload.rs`<br>`benches/inspector_render.rs`<br>`benches/primitives.rs`<br>`benches/randomized_element_tree.rs` |


### gpui-fast-web

| Set | Files |
| --- | --- |
| Differing | `src/events.rs`<br>`src/fast/ime_edit.rs`<br>`src/fast/ime_keys.rs`<br>`src/fast/ime_position.rs`<br>`src/fast/mod.rs`<br>`src/fast/wgpu_context.rs`<br>`src/gpui_web.rs`<br>`src/platform.rs`<br>`src/window.rs` |
| Archive-only | `LICENSE`<br>`README.md` |
| Git-only | `LICENSE-APACHE`<br>`examples/hello_web/.cargo/config.toml`<br>`examples/hello_web/.gitignore`<br>`examples/hello_web/Cargo.toml`<br>`examples/hello_web/LICENSE-APACHE`<br>`examples/hello_web/dynamic_fonts.rs`<br>`examples/hello_web/font_fallback_test.rs`<br>`examples/hello_web/gallery.js`<br>`examples/hello_web/http_client_test.rs`<br>`examples/hello_web/index.html`<br>`examples/hello_web/main.rs`<br>`examples/hello_web/queue_test.rs`<br>`examples/hello_web/rust-toolchain.toml`<br>`examples/hello_web/test_canvas_fallback.mjs`<br>`examples/hello_web/test_http_client.mjs`<br>`examples/hello_web/test_queue.mjs`<br>`examples/hello_web/trunk.toml` |


### gpui-fast-wgpu

| Set | Files |
| --- | --- |
| Differing | `src/fast/atlas.rs`<br>`src/fast/bind_groups.rs`<br>`src/fast/composition.rs`<br>`src/fast/dynamic_textures.rs`<br>`src/fast/dynamic_textures/tests.rs`<br>`src/fast/frame.rs`<br>`src/fast/frame/tests.rs`<br>`src/fast/globals.rs`<br>`src/fast/layers/composite.rs`<br>`src/fast/layers/mod.rs`<br>`src/fast/layers/raster.rs`<br>`src/fast/layers/rounded_clip_texture_tests.rs`<br>`src/fast/layers/tests.rs`<br>`src/fast/layers/tile_cache.rs`<br>`src/fast/mod.rs`<br>`src/fast/pass_state.rs`<br>`src/fast/rounded_clip.rs`<br>`src/gpui_wgpu.rs`<br>`src/wgpu_atlas.rs`<br>`src/wgpu_context.rs`<br>`src/wgpu_renderer.rs` |
| Archive-only | `LICENSE`<br>`README.md` |
| Git-only | `LICENSE-APACHE`<br>`benches/layout_line.rs` |


### gpui-fast-windows

| Set | Files |
| --- | --- |
| Differing | `build.rs`<br>`src/direct_manipulation.rs`<br>`src/direct_write.rs`<br>`src/directx_renderer.rs`<br>`src/events.rs`<br>`src/fast/class_names.rs`<br>`src/fast/composition.rs`<br>`src/fast/composition_scene.rs`<br>`src/fast/device_recovery.rs`<br>`src/fast/device_wake.rs`<br>`src/fast/draw_state.rs`<br>`src/fast/font_fallback.rs`<br>`src/fast/frame.rs`<br>`src/fast/frame_schedule.rs`<br>`src/fast/globals.rs`<br>`src/fast/layers/composite.rs`<br>`src/fast/layers/mod.rs`<br>`src/fast/layers/raster.rs`<br>`src/fast/layers/tests.rs`<br>`src/fast/layers/tile_cache.rs`<br>`src/fast/mod.rs`<br>`src/fast/native_tests.rs`<br>`src/fast/rounded_clip.rs`<br>`src/fast/rounded_clip_shader_build.rs`<br>`src/gpui_windows.rs`<br>`src/platform.rs`<br>`src/shaders.hlsl`<br>`src/window.rs` |
| Archive-only | `LICENSE`<br>`README.md` |
| Git-only | `LICENSE-APACHE` |


### gpui-kit

| Set | Files |
| --- | --- |
| Differing | none |
| Archive-only | none |
| Git-only | none |


### gpui-kit-assets

| Set | Files |
| --- | --- |
| Differing | none |
| Archive-only | none |
| Git-only | none |



## Verified folders

Counts include every committed file against the pristine authenticated archive, without ignored files. Cargo-generated `.cargo-checksum.json` is normally RustUI-only. Percentages divide byte-identical `.rs` files by all committed `.rs` files in the RustUI folder. “Other” means a vendored package carrying approved RustUI changes.

Compiled sources are committed directly. `gpui-fast-macos` has `build=false`, so the dry run needs no materialization. `scripts/refresh_owned_fast_sources.py` and the approved replay stack maintain/verify committed source; Cargo does not invoke them to replay patches. Assets generate two Rust modules through committed build.rs; Fast Apple generates shader inputs. These ordinary generation steps are distinct from patch replay.

| RustUI path | Package/version | Role | Default macOS | Upstream Git folder | Identical / modified / RustUI-only / upstream-only | Identical .rs / total | Verified |
| --- | --- | --- | --- | --- | --- | --- | --- |
| crates/rustui-gpui | gpui-pre 0.3.12 | RustUI-owned crate | False | crates/gpui | 152 / 12 / 1 / 0 | 137 / 148 (92.57%) | True |
| crates/rustui-gpui-base | gpui-base 0.9.1 | RustUI-owned crate | True | crates/base | 212 / 16 / 2 / 0 | 197 / 213 (92.49%) | True |
| crates/rustui-gpui-component | gpui-component 0.9.1 | RustUI-owned crate | True | crates/component | 260 / 27 / 7 / 0 | 235 / 266 (88.35%) | True |
| crates/rustui-gpui-fast | gpui-fast 0.1.14 | RustUI-owned crate | True | crates/gpui | 163 / 22 / 16 / 0 | 157 / 193 (81.35%) | True |
| crates/rustui-gpui-fast-apple | gpui-fast-apple 0.1.14 | RustUI-owned crate | True | crates/gpui_apple | 42 / 10 / 40 / 0 | 38 / 84 (45.24%) | True |
| crates/rustui-gpui-fast-macos | gpui-fast-macos 0.1.14 | RustUI-owned crate | True | crates/gpui_macos | 13 / 6 / 5 / 0 | 9 / 18 (50.0%) | True |
| crates/rustui-gpui-fast-macros | gpui-fast-macros 0.1.14 | RustUI-owned crate | True | crates/gpui_macros | 17 / 0 / 1 / 0 | 12 / 12 (100.0%) | True |
| crates/rustui-gpui-fast-platform | gpui-fast-platform 0.1.14 | RustUI-owned crate | True | crates/gpui_platform | 5 / 1 / 1 / 0 | 1 / 1 (100.0%) | True |
| crates/rustui-gpui-kit-assets | gpui-kit-assets 0.9.1 | RustUI-owned crate | True | crates/assets | 1847 / 1 / 1 / 0 | 9 / 9 (100.0%) | True |
| crates/rustui-gpui-linux | gpui-pre-linux 0.3.12 | RustUI-owned crate | False | crates/gpui_linux | 31 / 1 / 1 / 0 | 28 / 28 (100.0%) | True |
| crates/rustui-gpui-web | gpui-pre-web 0.3.12 | RustUI-owned crate | False | crates/gpui_web | 15 / 5 / 1 / 0 | 12 / 16 (75.0%) | True |
| crates/rustui-gpui-wgpu | gpui-pre-wgpu 0.3.12 | RustUI-owned crate | False | crates/gpui_wgpu | 12 / 2 / 1 / 0 | 5 / 6 (83.33%) | True |
| crates/rustui-gpui-windows | gpui-pre-windows 0.3.12 | RustUI-owned crate | False | crates/gpui_windows | 25 / 2 / 1 / 0 | 20 / 21 (95.24%) | True |
| vendor/gpui-base-0.9.1 | gpui-base 0.9.1 | other: vendored copy with approved RustUI changes | False | crates/base | 213 / 15 / 2 / 0 | 198 / 213 (92.96%) | True |
| vendor/gpui-component-0.9.1 | gpui-component 0.9.1 | other: vendored copy with approved RustUI changes | False | crates/component | 260 / 27 / 7 / 0 | 235 / 266 (88.35%) | True |
| vendor/gpui-component-macros-0.9.1 | gpui-component-macros 0.9.1 | pristine vendored copy | True | crates/component-macros | 8 / 0 / 1 / 0 | 3 / 3 (100.0%) | True |
| vendor/gpui-fast-0.1.14 | gpui-fast 0.1.14 | other: vendored copy with approved RustUI changes | False | crates/gpui | 164 / 21 / 16 / 0 | 157 / 193 (81.35%) | True |
| vendor/gpui-fast-apple-0.1.14 | gpui-fast-apple 0.1.14 | other: vendored copy with approved RustUI changes | False | crates/gpui_apple | 43 / 9 / 40 / 0 | 38 / 84 (45.24%) | True |
| vendor/gpui-fast-linux-0.1.14 | gpui-fast-linux 0.1.14 | pristine vendored copy | False | crates/gpui_linux | 42 / 0 / 1 / 0 | 37 / 37 (100.0%) | True |
| vendor/gpui-fast-macos-0.1.14 | gpui-fast-macos 0.1.14 | other: vendored copy with approved RustUI changes | False | crates/gpui_macos | 14 / 5 / 5 / 0 | 9 / 18 (50.0%) | True |
| vendor/gpui-fast-macros-0.1.14 | gpui-fast-macros 0.1.14 | pristine vendored copy | False | crates/gpui_macros | 17 / 0 / 1 / 0 | 12 / 12 (100.0%) | True |
| vendor/gpui-fast-platform-0.1.14 | gpui-fast-platform 0.1.14 | pristine vendored copy | False | crates/gpui_platform | 6 / 0 / 1 / 0 | 1 / 1 (100.0%) | True |
| vendor/gpui-fast-web-0.1.14 | gpui-fast-web 0.1.14 | other: vendored copy with approved RustUI changes | False | crates/gpui_web | 25 / 1 / 1 / 0 | 20 / 21 (95.24%) | True |
| vendor/gpui-fast-wgpu-0.1.14 | gpui-fast-wgpu 0.1.14 | other: vendored copy with approved RustUI changes | False | crates/gpui_wgpu | 30 / 1 / 1 / 0 | 21 / 22 (95.45%) | True |
| vendor/gpui-fast-windows-0.1.14 | gpui-fast-windows 0.1.14 | pristine vendored copy | False | crates/gpui_windows | 47 / 0 / 1 / 0 | 40 / 40 (100.0%) | True |
| vendor/gpui-kit-0.9.1 | gpui-kit 0.9.1 | pristine vendored copy | False | crates/kit | 55 / 0 / 1 / 0 | 48 / 48 (100.0%) | True |
| vendor/gpui-kit-assets-0.9.1 | gpui-kit-assets 0.9.1 | other: vendored copy with approved RustUI changes | False | crates/assets | 1847 / 1 / 1 / 0 | 9 / 9 (100.0%) | True |
| vendor/gpui-pre-0.3.12 | gpui-pre 0.3.12 | other: vendored copy with approved RustUI changes | False | crates/gpui | 153 / 11 / 1 / 0 | 137 / 148 (92.57%) | True |
| vendor/gpui-pre-apple-0.3.12 | gpui-pre-apple 0.3.12 | other: vendored copy with approved RustUI changes | False | crates/gpui_apple | 19 / 1 / 1 / 0 | 14 / 15 (93.33%) | True |
| vendor/gpui-pre-bench-metrics-0.3.12 | gpui-pre-bench-metrics 0.3.12 | pristine vendored copy | False | crates/bench_metrics | 5 / 0 / 1 / 0 | 1 / 1 (100.0%) | True |
| vendor/gpui-pre-collections-0.3.12 | gpui-pre-collections 0.3.12 | pristine vendored copy | True | crates/collections | 7 / 0 / 1 / 0 | 3 / 3 (100.0%) | True |
| vendor/gpui-pre-derive-refineable-0.3.12 | gpui-pre-derive-refineable 0.3.12 | pristine vendored copy | True | crates/refineable/derive_refineable | 5 / 0 / 1 / 0 | 1 / 1 (100.0%) | True |
| vendor/gpui-pre-http-client-0.3.12 | gpui-pre-http-client 0.3.12 | pristine vendored copy | True | crates/http_client | 6 / 0 / 1 / 0 | 2 / 2 (100.0%) | True |
| vendor/gpui-pre-http-client-tls-0.3.12 | gpui-pre-http-client-tls 0.3.12 | pristine vendored copy | False | crates/http_client_tls | 5 / 0 / 1 / 0 | 1 / 1 (100.0%) | True |
| vendor/gpui-pre-ios-0.3.12 | gpui-pre-ios 0.3.12 | pristine vendored copy | False | crates/gpui_ios | 16 / 0 / 1 / 0 | 10 / 10 (100.0%) | True |
| vendor/gpui-pre-linux-0.3.12 | gpui-pre-linux 0.3.12 | pristine vendored copy | False | crates/gpui_linux | 32 / 0 / 1 / 0 | 28 / 28 (100.0%) | True |
| vendor/gpui-pre-macos-0.3.12 | gpui-pre-macos 0.3.12 | other: vendored copy with approved RustUI changes | False | crates/gpui_macos | 13 / 2 / 1 / 0 | 9 / 11 (81.82%) | True |
| vendor/gpui-pre-macros-0.3.12 | gpui-pre-macros 0.3.12 | pristine vendored copy | True | crates/gpui_macros | 20 / 0 / 1 / 0 | 16 / 16 (100.0%) | True |
| vendor/gpui-pre-platform-0.3.12 | gpui-pre-platform 0.3.12 | pristine vendored copy | False | crates/gpui_platform | 9 / 0 / 1 / 0 | 5 / 5 (100.0%) | True |
| vendor/gpui-pre-refineable-0.3.12 | gpui-pre-refineable 0.3.12 | pristine vendored copy | True | crates/refineable | 5 / 0 / 1 / 0 | 1 / 1 (100.0%) | True |
| vendor/gpui-pre-reqwest-0.12.15 | gpui-pre-reqwest 0.12.15 | pristine vendored copy | False | (repository root; archive .cargo_vcs_info.json path_in_vcs="") | 82 / 0 / 1 / 0 | 67 / 67 (100.0%) | True |
| vendor/gpui-pre-reqwest-client-0.3.12 | gpui-pre-reqwest-client 0.3.12 | pristine vendored copy | False | crates/reqwest_client | 5 / 0 / 1 / 0 | 1 / 1 (100.0%) | True |
| vendor/gpui-pre-scheduler-0.3.12 | gpui-pre-scheduler 0.3.12 | pristine vendored copy | True | crates/scheduler | 9 / 0 / 1 / 0 | 5 / 5 (100.0%) | True |
| vendor/gpui-pre-shared-string-0.3.12 | gpui-pre-shared-string 0.3.12 | pristine vendored copy | True | crates/gpui_shared_string | 5 / 0 / 1 / 0 | 1 / 1 (100.0%) | True |
| vendor/gpui-pre-sum-tree-0.3.12 | gpui-pre-sum-tree 0.3.12 | pristine vendored copy | True | crates/sum_tree | 8 / 0 / 1 / 0 | 4 / 4 (100.0%) | True |
| vendor/gpui-pre-util-0.3.12 | gpui-pre-util 0.3.12 | pristine vendored copy | True | crates/gpui_util | 6 / 0 / 1 / 0 | 2 / 2 (100.0%) | True |
| vendor/gpui-pre-web-0.3.12 | gpui-pre-web 0.3.12 | other: vendored copy with approved RustUI changes | False | crates/gpui_web | 16 / 4 / 1 / 0 | 12 / 16 (75.0%) | True |
| vendor/gpui-pre-wgpu-0.3.12 | gpui-pre-wgpu 0.3.12 | other: vendored copy with approved RustUI changes | False | crates/gpui_wgpu | 13 / 1 / 1 / 0 | 5 / 6 (83.33%) | True |
| vendor/gpui-pre-windows-0.3.12 | gpui-pre-windows 0.3.12 | other: vendored copy with approved RustUI changes | False | crates/gpui_windows | 26 / 1 / 1 / 0 | 20 / 21 (95.24%) | True |
| vendor/gpui-pre-ztracing-0.3.12 | gpui-pre-ztracing 0.3.12 | pristine vendored copy | True | crates/ztracing | 7 / 0 / 1 / 0 | 3 / 3 (100.0%) | True |
| vendor/gpui-pre-ztracing-macro-0.3.12 | gpui-pre-ztracing-macro 0.3.12 | pristine vendored copy | True | crates/ztracing_macro | 5 / 0 / 1 / 0 | 1 / 1 (100.0%) | True |


### Owned-folder creation and initial copy source

The oldest `git log --diff-filter=A --format='%H %s' -- <folder>/Cargo.toml` entry is recorded. Copy evidence is the source mapping in that creation commit’s verifier/manifest. Older initial versions differ from the current baseline; current content comparison is against the authenticated version in the map.

| Folder | Creation commit and ticket | Copy evidence in that commit |
| --- | --- | --- |
| crates/rustui-gpui | 8614d69c4a75b8a9a5e62743114312a675d78734 T11a: own pinned GPUI core source | [{"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "OWNED_VENDOR_COPIES = {\n    \"crates/rustui-gpui\": \"vendor/gpui-pre-0.3.9\",\n}"}] |
| crates/rustui-gpui-base | 3b0303e1c6682e46c5f36be8d869c5a63a5b52ae T11c: own GPUI Base, Component, and block sources | [{"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-gpui-apple\": \"vendor/gpui-pre-apple-0.3.9\",\n    \"crates/rustui-gpui-base\": \"vendor/gpui-base-0.7.3\",\n    \"crates/rustui-gpui-component\": \"vendor/gpui-component-0.7.3\","}] |
| crates/rustui-gpui-component | 3b0303e1c6682e46c5f36be8d869c5a63a5b52ae T11c: own GPUI Base, Component, and block sources | [{"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-gpui-base\": \"vendor/gpui-base-0.7.3\",\n    \"crates/rustui-gpui-component\": \"vendor/gpui-component-0.7.3\",\n    \"crates/rustui-block\": \"vendor/block-0.1.6\","}] |
| crates/rustui-gpui-fast | 844a0ea392371bd20e3df5f8f941882f48148eaa FA-2: Own the macOS GPUI Fast package graph | [{"source_file": "patches/approved/fast/owned-fast-sources.json", "lines": "      \"vendor\": \"vendor/gpui-fast-0.1.14\",\n      \"owned\": \"crates/rustui-gpui-fast\",\n      \"files\": {"}, {"source_file": "patches/approved/fast/owned-fast-sources.json", "lines": "      \"vendor\": \"vendor/gpui-fast-platform-0.1.14\",\n      \"owned\": \"crates/rustui-gpui-fast-platform\",\n      \"files\": {"}, {"source_file": "patches/approved/fast/owned-fast-sources.json", "lines": "      \"vendor\": \"vendor/gpui-fast-macos-0.1.14\",\n      \"owned\": \"crates/rustui-gpui-fast-macos\",\n      \"files\": {"}, {"source_file": "patches/approved/fast/owned-fast-sources.json", "lines": "      \"vendor\": \"vendor/gpui-fast-apple-0.1.14\",\n      \"owned\": \"crates/rustui-gpui-fast-apple\",\n      \"files\": {"}, {"source_file": "patches/approved/fast/owned-fast-sources.json", "lines": "      \"vendor\": \"vendor/gpui-fast-macros-0.1.14\",\n      \"owned\": \"crates/rustui-gpui-fast-macros\",\n      \"files\": {"}, {"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "OWNED_VENDOR_COPIES = {\n    \"crates/rustui-gpui-fast\": \"vendor/gpui-fast-0.1.14\",\n    \"crates/rustui-gpui-fast-platform\": \"vendor/gpui-fast-platform-0.1.14\","}, {"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-gpui-fast\": \"vendor/gpui-fast-0.1.14\",\n    \"crates/rustui-gpui-fast-platform\": \"vendor/gpui-fast-platform-0.1.14\",\n    \"crates/rustui-gpui-fast-macos\": \"vendor/gpui-fast-macos-0.1.14\","}, {"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-gpui-fast-platform\": \"vendor/gpui-fast-platform-0.1.14\",\n    \"crates/rustui-gpui-fast-macos\": \"vendor/gpui-fast-macos-0.1.14\",\n    \"crates/rustui-gpui-fast-apple\": \"vendor/gpui-fast-apple-0.1.14\","}, {"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-gpui-fast-macos\": \"vendor/gpui-fast-macos-0.1.14\",\n    \"crates/rustui-gpui-fast-apple\": \"vendor/gpui-fast-apple-0.1.14\",\n    \"crates/rustui-gpui-fast-macros\": \"vendor/gpui-fast-macros-0.1.14\","}, {"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-gpui-fast-apple\": \"vendor/gpui-fast-apple-0.1.14\",\n    \"crates/rustui-gpui-fast-macros\": \"vendor/gpui-fast-macros-0.1.14\",\n"}] |
| crates/rustui-gpui-fast-apple | 844a0ea392371bd20e3df5f8f941882f48148eaa FA-2: Own the macOS GPUI Fast package graph | [{"source_file": "patches/approved/fast/owned-fast-sources.json", "lines": "      \"vendor\": \"vendor/gpui-fast-apple-0.1.14\",\n      \"owned\": \"crates/rustui-gpui-fast-apple\",\n      \"files\": {"}, {"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-gpui-fast-macos\": \"vendor/gpui-fast-macos-0.1.14\",\n    \"crates/rustui-gpui-fast-apple\": \"vendor/gpui-fast-apple-0.1.14\",\n    \"crates/rustui-gpui-fast-macros\": \"vendor/gpui-fast-macros-0.1.14\","}] |
| crates/rustui-gpui-fast-macos | 844a0ea392371bd20e3df5f8f941882f48148eaa FA-2: Own the macOS GPUI Fast package graph | [{"source_file": "patches/approved/fast/owned-fast-sources.json", "lines": "      \"vendor\": \"vendor/gpui-fast-macos-0.1.14\",\n      \"owned\": \"crates/rustui-gpui-fast-macos\",\n      \"files\": {"}, {"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-gpui-fast-platform\": \"vendor/gpui-fast-platform-0.1.14\",\n    \"crates/rustui-gpui-fast-macos\": \"vendor/gpui-fast-macos-0.1.14\",\n    \"crates/rustui-gpui-fast-apple\": \"vendor/gpui-fast-apple-0.1.14\","}] |
| crates/rustui-gpui-fast-macros | 844a0ea392371bd20e3df5f8f941882f48148eaa FA-2: Own the macOS GPUI Fast package graph | [{"source_file": "patches/approved/fast/owned-fast-sources.json", "lines": "      \"vendor\": \"vendor/gpui-fast-macros-0.1.14\",\n      \"owned\": \"crates/rustui-gpui-fast-macros\",\n      \"files\": {"}, {"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-gpui-fast-apple\": \"vendor/gpui-fast-apple-0.1.14\",\n    \"crates/rustui-gpui-fast-macros\": \"vendor/gpui-fast-macros-0.1.14\",\n"}] |
| crates/rustui-gpui-fast-platform | 844a0ea392371bd20e3df5f8f941882f48148eaa FA-2: Own the macOS GPUI Fast package graph | [{"source_file": "patches/approved/fast/owned-fast-sources.json", "lines": "      \"vendor\": \"vendor/gpui-fast-platform-0.1.14\",\n      \"owned\": \"crates/rustui-gpui-fast-platform\",\n      \"files\": {"}, {"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-gpui-fast\": \"vendor/gpui-fast-0.1.14\",\n    \"crates/rustui-gpui-fast-platform\": \"vendor/gpui-fast-platform-0.1.14\",\n    \"crates/rustui-gpui-fast-macos\": \"vendor/gpui-fast-macos-0.1.14\","}] |
| crates/rustui-gpui-kit-assets | 4ffcb860de5fcdcbd0129829f512d9195c022845 wip: T11 owned GPUI chain (incomplete, not for main) | [{"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-objc-foundation\": \"vendor/objc-foundation-0.1.1\",\n    \"crates/rustui-gpui-kit-assets\": \"vendor/gpui-kit-assets-0.7.3\",\n    \"crates/rustui-gpui-linux\": \"vendor/gpui-pre-linux-0.3.9\","}] |
| crates/rustui-gpui-linux | 4ffcb860de5fcdcbd0129829f512d9195c022845 wip: T11 owned GPUI chain (incomplete, not for main) | [{"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-gpui-kit-assets\": \"vendor/gpui-kit-assets-0.7.3\",\n    \"crates/rustui-gpui-linux\": \"vendor/gpui-pre-linux-0.3.9\",\n    \"crates/rustui-gpui-web\": \"vendor/gpui-pre-web-0.3.9\","}] |
| crates/rustui-gpui-web | 4ffcb860de5fcdcbd0129829f512d9195c022845 wip: T11 owned GPUI chain (incomplete, not for main) | [{"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-gpui-linux\": \"vendor/gpui-pre-linux-0.3.9\",\n    \"crates/rustui-gpui-web\": \"vendor/gpui-pre-web-0.3.9\",\n    \"crates/rustui-gpui-wgpu\": \"vendor/gpui-pre-wgpu-0.3.9\","}] |
| crates/rustui-gpui-wgpu | 4ffcb860de5fcdcbd0129829f512d9195c022845 wip: T11 owned GPUI chain (incomplete, not for main) | [{"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-gpui-web\": \"vendor/gpui-pre-web-0.3.9\",\n    \"crates/rustui-gpui-wgpu\": \"vendor/gpui-pre-wgpu-0.3.9\",\n    \"crates/rustui-gpui-windows\": \"vendor/gpui-pre-windows-0.3.9\","}] |
| crates/rustui-gpui-windows | 4ffcb860de5fcdcbd0129829f512d9195c022845 wip: T11 owned GPUI chain (incomplete, not for main) | [{"source_file": "scripts/verify_owned_gpui_sources.py", "lines": "    \"crates/rustui-gpui-wgpu\": \"vendor/gpui-pre-wgpu-0.3.9\",\n    \"crates/rustui-gpui-windows\": \"vendor/gpui-pre-windows-0.3.9\",\n}"}] |



### Provenance of gpui-pre source folders

For 23 baseline gpui-pre packages, the authenticated archive metadata identifies its original Zed package and full revision. The actual Cargo.toml at that revision was retrieved through GitHub, and its `[package].name` was verified against `zed-crate`. The recursive tree was complete (`truncated=false`). The separately versioned reqwest archive records repository-root `path_in_vcs` and a dirty source snapshot; its package archive, not an asserted pristine Git tree, is the authoritative baseline.

| Published package | Zed package | Git folder | Zed revision | Manifest blob |
| --- | --- | --- | --- | --- |
| gpui-pre | gpui | crates/gpui | d2a4fb6ded7c470be25d1541281da3882495b65b | f215c006fd68fe6651ee1c2fe7495c93a412f926 |
| gpui-pre-apple | gpui_apple | crates/gpui_apple | d2a4fb6ded7c470be25d1541281da3882495b65b | 488d1dcab158ae66b560bf4b5d02cf3afd5df18b |
| gpui-pre-bench-metrics | bench_metrics | crates/bench_metrics | d2a4fb6ded7c470be25d1541281da3882495b65b | 51af2709060b0a2492ea8326b0aa7a84f1fa220e |
| gpui-pre-collections | collections | crates/collections | d2a4fb6ded7c470be25d1541281da3882495b65b | 2a86e88d4f669e54a5db96fb6fa18c2a08625cdc |
| gpui-pre-derive-refineable | derive_refineable | crates/refineable/derive_refineable | d2a4fb6ded7c470be25d1541281da3882495b65b | 2efd0a690b3f505156d9cf3b590c10ae9eb27de8 |
| gpui-pre-http-client | http_client | crates/http_client | d2a4fb6ded7c470be25d1541281da3882495b65b | 7e3ad20b247e2740a74cf2b2d31d4c3a9e0715c9 |
| gpui-pre-http-client-tls | http_client_tls | crates/http_client_tls | d2a4fb6ded7c470be25d1541281da3882495b65b | 6e9790286f259187bc9e542af57678dfa3544fdc |
| gpui-pre-ios | gpui_ios | crates/gpui_ios | d2a4fb6ded7c470be25d1541281da3882495b65b | bc5ad869700d90077c0a80e366b4fb5b6781f05e |
| gpui-pre-linux | gpui_linux | crates/gpui_linux | d2a4fb6ded7c470be25d1541281da3882495b65b | a91818acd0e2a83c17775a7606db663dfb1feee1 |
| gpui-pre-macos | gpui_macos | crates/gpui_macos | d2a4fb6ded7c470be25d1541281da3882495b65b | b4f9ddee9cea3c2b1ca566d94303d5d0e262b393 |
| gpui-pre-macros | gpui_macros | crates/gpui_macros | d2a4fb6ded7c470be25d1541281da3882495b65b | aae1830289de606d0b0d547e2b01524ee8c7f61c |
| gpui-pre-platform | gpui_platform | crates/gpui_platform | d2a4fb6ded7c470be25d1541281da3882495b65b | d0b6bcaf742b511d6660005e3374337af9e9ea41 |
| gpui-pre-refineable | refineable | crates/refineable | d2a4fb6ded7c470be25d1541281da3882495b65b | 98bfd84bb81c27139d82ccc90f4662cb5a3bbe36 |
| gpui-pre-reqwest-client | reqwest_client | crates/reqwest_client | d2a4fb6ded7c470be25d1541281da3882495b65b | 4dfdb33384d019859d7e0959469fea0474aea244 |
| gpui-pre-scheduler | scheduler | crates/scheduler | d2a4fb6ded7c470be25d1541281da3882495b65b | 714bcc9d6b1f2218e7b2523a2cb27abfa7640dce |
| gpui-pre-shared-string | gpui_shared_string | crates/gpui_shared_string | d2a4fb6ded7c470be25d1541281da3882495b65b | 4d8787e5b8e5d6c3e02bb38eb11589f78aa37d91 |
| gpui-pre-sum-tree | sum_tree | crates/sum_tree | d2a4fb6ded7c470be25d1541281da3882495b65b | fc94adc371b78dc4c06d807f31c81bd4ecdc4bf8 |
| gpui-pre-util | gpui_util | crates/gpui_util | d2a4fb6ded7c470be25d1541281da3882495b65b | 5586f369208373ca1df53684a4dc33550a6c778f |
| gpui-pre-web | gpui_web | crates/gpui_web | d2a4fb6ded7c470be25d1541281da3882495b65b | 4018a96329bf81ad4f4918c6350fb9226db36ae4 |
| gpui-pre-wgpu | gpui_wgpu | crates/gpui_wgpu | d2a4fb6ded7c470be25d1541281da3882495b65b | 600d0083d86efad4de8806c05b2faa0c81fbb78b |
| gpui-pre-windows | gpui_windows | crates/gpui_windows | d2a4fb6ded7c470be25d1541281da3882495b65b | 37e4a2f7f22c4c02211f67dfd13c0682f04fbb65 |
| gpui-pre-ztracing | ztracing | crates/ztracing | d2a4fb6ded7c470be25d1541281da3882495b65b | 55c8bd415352a20ba984edfbfbff6dfe14d4d72e |
| gpui-pre-ztracing-macro | ztracing_macro | crates/ztracing_macro | d2a4fb6ded7c470be25d1541281da3882495b65b | 78feebb87300bf972494bdb3976b3adda5348c99 |


### Every modified or RustUI-only Rust file

Approved-patch attribution uses parsed old/new header paths normalized to authenticated package identities. Each listed patch was checked to contain the corresponding package-relative file. The source gate also verifies exact approved-stack replay and owned-copy restoration. A blank optimization set means the file is explained by approved changes outside the requested optimization groups; it does not mean unexplained.

| File | Change | Approved patch attribution | Optimization names |
| --- | --- | --- | --- |
| crates/rustui-gpui/src/app/test_context.rs | modified | patches/approved/kit09/gpui-macos-anchored-popup-v1-kit09.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui/src/elements/div.rs | modified | patches/approved/kit09/a11y-grid-readonly-sort-v1-kit09.patch<br>patches/approved/kit09/gpui-primary-mousedown-click-v2.patch<br>patches/approved/kit09/gpui-tree-aria-disabled-v1-kit08.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui/src/key_dispatch.rs | modified | patches/approved/kit09/t13-modal-focus-recovery-v1-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui/src/platform.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch<br>patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch<br>patches/approved/kit09/gpui-macos-anchored-popup-v1-kit09.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui/src/platform/test/window.rs | modified | patches/approved/kit09/gpui-macos-anchored-popup-v1-kit09.patch<br>patches/approved/kit09/gpui-pre-test-a11y-activation-v1.patch | none of the named optimization groups |
| crates/rustui-gpui/src/tab_stop.rs | modified | patches/approved/kit09/t17-inert-focus-scope-v1-kit08-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui/src/text_system/line.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch<br>patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui/src/text_system/line_layout.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch<br>patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui/src/window.rs | modified | patches/approved/kit09/gpui-macos-anchored-popup-v1-kit09.patch<br>patches/approved/kit09/gpui-pre-web-accessible-name-v1.patch<br>patches/approved/kit09/t13-modal-focus-recovery-v1-kit09.patch<br>patches/approved/kit09/t17-inert-focus-scope-v1-kit08-kit09.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui/src/window/a11y.rs | modified | patches/approved/kit09/g10-parent-node-id-v1.patch | none of the named optimization groups |
| crates/rustui-gpui/src/window/a11y/debug.rs | modified | patches/approved/kit09/a11y-grid-readonly-sort-v1-kit09.patch<br>patches/approved/kit09/g10-labelled-by-tree-v1-kit08.patch<br>patches/approved/kit09/r15-test-tree-disabled-v1-kit08.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-base/src/calendar.rs | modified | patches/approved/fast/gpui-base-calendar-date-limits-v1-kit08.patch<br>patches/approved/fast/gpui-calendar-keyboard-v1.patch<br>patches/approved/fast/gpui-calendar-multi-month-heading-v1-kit08.patch<br>patches/approved/fast/gpui-calendar-rtl-v1-kit08.patch<br>patches/approved/kit09/gpui-base-calendar-date-limits-v1-kit08.patch<br>patches/approved/kit09/gpui-calendar-keyboard-v1.patch<br>patches/approved/kit09/gpui-calendar-multi-month-heading-v1-kit08.patch<br>patches/approved/kit09/gpui-calendar-rtl-v1-kit08.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-base/src/input/base/element.rs | modified | patches/approved/fast/gpui-input-placeholder-color-v1-kit09.patch<br>patches/approved/kit09/gpui-input-placeholder-color-v1-kit09.patch<br>patches/approved/v060-kit/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-native-owner-proof-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-oracles-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-first-frame-editor-reuse-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch<br>patches/approved/v060-kit/release-kit-observer-separation.patch | G5 latency profile; Stage G damage and scroll shift |
| crates/rustui-gpui-base/src/input/base/layout.rs | modified | patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch | G5 latency profile |
| crates/rustui-gpui-base/src/input/base/state.rs | modified | patches/approved/fast/gpui-base-input-validation-description-v1-kit09.patch<br>patches/approved/kit09/gpui-base-input-validation-description-v1-kit09.patch<br>patches/approved/v060-kit/gpui-fast-draw-first-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-input-scoped-demand-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-native-owner-proof-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-async-colours-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-enter-cheap-first-default-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-enter-cheap-first-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-first-frame-editor-reuse-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch<br>patches/approved/v060-kit/release-kit-observer-separation.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | Enter cheap-first; G5 latency profile; P-series; Stage G damage and scroll shift |
| crates/rustui-gpui-base/src/input/base/tab_stops.rs | modified | patches/approved/fast/rustui-bidi-tab-layout-fast-v1.patch<br>patches/approved/fast/rustui-bidi-tab-layout-test-fast-v1.patch<br>patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-base/src/input/editor/display_map/inline_line.rs | modified | patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch | G5 latency profile |
| crates/rustui-gpui-base/src/input/editor/display_map/text_wrapper.rs | modified | patches/approved/v060-kit/gpui-kit-first-frame-editor-reuse-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch | G5 latency profile |
| crates/rustui-gpui-base/src/input/editor/highlighting.rs | modified | patches/approved/fast/gpui-input-placeholder-color-v1-kit09.patch<br>patches/approved/kit09/gpui-input-placeholder-color-v1-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-base/src/input/mod.rs | modified | patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-first-frame-editor-reuse-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch<br>patches/approved/v060-kit/release-kit-observer-separation.patch | G5 latency profile |
| crates/rustui-gpui-base/src/resizable/panel.rs | modified | patches/approved/fast/gpui-base-resize-first-move-v1-kit08.patch<br>patches/approved/fast/gpui-base-resize-first-move-v3-kit08.patch<br>patches/approved/kit09/gpui-base-resize-first-move-v1-kit08.patch<br>patches/approved/kit09/gpui-base-resize-first-move-v3-kit08.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-base/src/scroll_bounce.rs | modified | patches/approved/fast/gpui-base-scroll-bounce-oracle-v1-fast.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-base/src/slider.rs | modified | patches/approved/fast/gpui-base-slider-endpoint-v1-kit09.patch<br>patches/approved/fast/gpui-base-slider-first-move-v1.patch<br>patches/approved/fast/gpui-base-slider-set-value-v2-kit09.patch<br>patches/approved/fast/gpui-base-slider-zero-track-v1.patch<br>patches/approved/kit09/gpui-base-slider-endpoint-v1-kit09.patch<br>patches/approved/kit09/gpui-base-slider-first-move-v1.patch<br>patches/approved/kit09/gpui-base-slider-set-value-v2-kit09.patch<br>patches/approved/kit09/gpui-base-slider-zero-track-v1.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-base/src/text/inline.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-base/src/toolbar.rs | modified | patches/approved/fast/gpui-toolbar-rtl-v1-kit09.patch<br>patches/approved/kit09/gpui-toolbar-rtl-v1-kit09.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-base/src/tree.rs | modified | patches/approved/fast/gpui-component-tree-accessible-name-v1-kit08.patch<br>patches/approved/fast/gpui-tree-aria-disabled-row-v1-kit08.patch<br>patches/approved/fast/gpui-tree-aria-level-v1-kit08.patch<br>patches/approved/fast/gpui-tree-disabled-keyboard-v2.patch<br>patches/approved/fast/r15-tree-disabled-focus-v1.patch<br>patches/approved/kit09/gpui-component-tree-accessible-name-v1-kit08.patch<br>patches/approved/kit09/gpui-tree-aria-disabled-row-v1-kit08.patch<br>patches/approved/kit09/gpui-tree-aria-level-v1-kit08.patch<br>patches/approved/kit09/gpui-tree-disabled-keyboard-v2.patch<br>patches/approved/kit09/r15-tree-disabled-focus-v1.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-base/src/input/base/prepaint_reuse.rs | rustui_only | patches/approved/v060-kit/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch | G5 latency profile; Stage G damage and scroll shift |
| crates/rustui-gpui-component/src/dialog/dialog.rs | modified | patches/approved/kit09/gpui-component-tracked-dialog-focus-v1-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/diff/state.rs | modified | patches/approved/fast/gpui-component-web-syntax-runtime-v1-kit08.patch<br>patches/approved/kit09/gpui-component-web-syntax-runtime-v1-kit08.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/highlighter/highlighter.rs | modified | patches/approved/fast/gpui-component-web-syntax-runtime-v1-kit08.patch<br>patches/approved/kit09/gpui-component-web-syntax-runtime-v1-kit08.patch<br>patches/approved/v060-kit/gpui-component-rust-empty-injections-v1-kit09.patch<br>patches/approved/v060-kit/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-async-colours-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-colour-edit-mapping-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-injection-ranges-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-counter-v1-kit09.patch | G5 latency profile; L9 highlighter |
| crates/rustui-gpui-component/src/highlighter/input_adapter.rs | modified | patches/approved/v060-kit/gpui-fast-draw-first-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-native-scheduler-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-async-colours-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-colour-edit-mapping-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-injection-ranges-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-oracles-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-first-frame-editor-reuse-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-cache-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-counter-v1-kit09.patch<br>patches/approved/v060-kit/release-kit-observer-separation.patch | G5 latency profile; L9 highlighter |
| crates/rustui-gpui-component/src/input/input.rs | modified | patches/approved/fast/gpui-base-input-validation-description-v1-kit09.patch<br>patches/approved/fast/gpui-input-placeholder-color-v1-kit09.patch<br>patches/approved/kit09/gpui-base-input-validation-description-v1-kit09.patch<br>patches/approved/kit09/gpui-input-placeholder-color-v1-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/input/mod.rs | modified | patches/approved/v060-kit/gpui-kit-enter-cheap-first-v1-kit09.patch | Enter cheap-first; P-series |
| crates/rustui-gpui-component/src/input/syntax_context.rs | modified | patches/approved/fast/gpui-component-web-syntax-runtime-v3-kit08.patch<br>patches/approved/kit09/gpui-component-web-syntax-runtime-v3-kit08.patch<br>patches/approved/v060-kit/gpui-kit-enter-cheap-first-v1-kit09.patch | Enter cheap-first; P-series |
| crates/rustui-gpui-component/src/lib.rs | modified | patches/approved/kit09/gpui-component-tracked-dialog-focus-v1-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/list/list.rs | modified | patches/approved/fast/gpui-component-select-popup-rtl-v1-kit08.patch<br>patches/approved/fast/gpui-selectable-list-semantics-v2.patch<br>patches/approved/kit09/gpui-component-select-popup-rtl-v1-kit08.patch<br>patches/approved/kit09/gpui-selectable-list-semantics-v2.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/menu/dropdown_menu.rs | modified | patches/approved/fast/r15b-dropdown-menu-refresh-v1.patch<br>patches/approved/kit09/r15b-dropdown-menu-refresh-v1.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/menu/menu_item.rs | modified | patches/approved/fast/r15b-menu-item-disabled-v1-kit09.patch<br>patches/approved/kit09/r15b-menu-item-disabled-v1-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/menu/popup_menu.rs | modified | patches/approved/fast/gpui-component-popup-menu-disabled-confirm-v1-kit08.patch<br>patches/approved/fast/r15b-popup-menu-recovery-v1-kit09.patch<br>patches/approved/kit09/gpui-component-popup-menu-disabled-confirm-v1-kit08.patch<br>patches/approved/kit09/r15b-popup-menu-recovery-v1-kit09.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/root.rs | modified | patches/approved/kit09/gpui-component-tracked-dialog-focus-v1-kit09.patch<br>patches/approved/kit09/t13-modal-focus-recovery-v1-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/searchable_list/adapter.rs | modified | patches/approved/fast/gpui-component-select-popup-rtl-v1-kit08.patch<br>patches/approved/kit09/gpui-component-select-popup-rtl-v1-kit08.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/searchable_list/item.rs | modified | patches/approved/fast/gpui-component-select-popup-rtl-v1-kit08.patch<br>patches/approved/kit09/gpui-component-select-popup-rtl-v1-kit08.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/select.rs | modified | patches/approved/fast/gpui-component-select-rtl-alignment-v1.patch<br>patches/approved/fast/gpui-component-select-rtl-alignment-v2-kit08.patch<br>patches/approved/fast/gpui-component-select-rtl-alignment-v3-kit08.patch<br>patches/approved/fast/gpui-component-select-rtl-auto-width-v4-kit08.patch<br>patches/approved/fast/gpui-component-select-rtl-auto-width-v6-kit08.patch<br>patches/approved/kit09/gpui-component-select-rtl-alignment-v1.patch<br>patches/approved/kit09/gpui-component-select-rtl-alignment-v2-kit08.patch<br>patches/approved/kit09/gpui-component-select-rtl-alignment-v3-kit08.patch<br>patches/approved/kit09/gpui-component-select-rtl-auto-width-v4-kit08.patch<br>patches/approved/kit09/gpui-component-select-rtl-auto-width-v6-kit08.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/sheet.rs | modified | patches/approved/kit09/gpui-component-sheet-close-accessibility-v1-kit09.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/sidebar/menu.rs | modified | patches/approved/fast/gpui-component-sidebar-disabled-a11y-v1-kit09.patch<br>patches/approved/kit09/gpui-component-sidebar-disabled-a11y-v1-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/table/data_table.rs | modified | patches/approved/fast/gpui-component-table-delegate-accessibility-v1-kit09.patch<br>patches/approved/kit09/gpui-component-table-delegate-accessibility-v1-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/table/state.rs | modified | patches/approved/fast/gpui-component-table-delegate-accessibility-v1-kit09.patch<br>patches/approved/kit09/gpui-component-table-delegate-accessibility-v1-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/time/calendar.rs | modified | patches/approved/fast/gpui-calendar-rtl-v1-kit08.patch<br>patches/approved/fast/gpui-component-calendar-fr-ar-v1-kit09.patch<br>patches/approved/kit09/gpui-calendar-rtl-v1-kit08.patch<br>patches/approved/kit09/gpui-component-calendar-fr-ar-v1-kit09.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/time/date_picker.rs | modified | patches/approved/fast/gpui-calendar-keyboard-v1.patch<br>patches/approved/fast/gpui-calendar-rtl-v1-kit08.patch<br>patches/approved/fast/gpui-component-date-picker-accessibility-v1.patch<br>patches/approved/fast/gpui-component-date-picker-localization-v2-kit08.patch<br>patches/approved/fast/gpui-component-date-picker-rtl-alignment-v1-kit08.patch<br>patches/approved/kit09/gpui-calendar-keyboard-v1.patch<br>patches/approved/kit09/gpui-calendar-rtl-v1-kit08.patch<br>patches/approved/kit09/gpui-component-date-picker-accessibility-v1.patch<br>patches/approved/kit09/gpui-component-date-picker-localization-v2-kit08.patch<br>patches/approved/kit09/gpui-component-date-picker-rtl-alignment-v1-kit08.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/toolbar.rs | modified | patches/approved/fast/gpui-toolbar-rtl-v1-kit09.patch<br>patches/approved/kit09/gpui-toolbar-rtl-v1-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/tree.rs | modified | patches/approved/fast/gpui-component-tree-accessible-name-v1-kit08.patch<br>patches/approved/kit09/gpui-component-tree-accessible-name-v1-kit08.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/window_ext.rs | modified | patches/approved/kit09/gpui-component-tracked-dialog-focus-v1-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/highlighter/draw_first_background.rs | rustui_only | patches/approved/v060-kit/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-async-colours-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-colour-edit-mapping-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-injection-ranges-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-oracles-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-cache-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-counter-v1-kit09.patch | G5 latency profile; L9 highlighter |
| crates/rustui-gpui-component/src/highlighter/draw_first_cache.rs | rustui_only | patches/approved/v060-kit/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-async-colours-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-colour-edit-mapping-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-cache-v1-kit09.patch | G5 latency profile |
| crates/rustui-gpui-component/src/highlighter/draw_first_folds.rs | rustui_only | patches/approved/v060-kit/gpui-kit-fold-cache-boundaries-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-cache-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-counter-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-unchanged-row-reuse-v1-kit09.patch | G5 latency profile |
| crates/rustui-gpui-component/src/highlighter/rust_empty.rs | rustui_only | patches/approved/v060-kit/gpui-component-rust-empty-injections-v1-kit09.patch<br>patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-injection-ranges-v1-fast.patch | G5 latency profile; L9 highlighter |
| crates/rustui-gpui-component/src/highlighter/rust_empty_tests.rs | rustui_only | patches/approved/v060-kit/gpui-component-rust-empty-injections-v1-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-component/src/highlighter/rust_injection_ranges.rs | rustui_only | patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-injection-ranges-v1-fast.patch | G5 latency profile; L9 highlighter |
| crates/rustui-gpui-fast/src/app.rs | modified | patches/approved/v060-fast/gpui-fast-draw-first-v1-fast.patch | G5 latency profile |
| crates/rustui-gpui-fast/src/app/test_context.rs | modified | patches/approved/fast/gpui-macos-anchored-popup-v1-fast.patch<br>patches/approved/fast/gpui-test-window-a11y-default-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast/src/elements/div.rs | modified | patches/approved/fast/a11y-grid-readonly-sort-v1-fast.patch<br>patches/approved/fast/gpui-fast-accessibility-parent-click-v1-fast.patch<br>patches/approved/fast/gpui-tree-aria-disabled-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast/src/elements/uniform_list.rs | modified | patches/approved/v060-fast/gpui-fast-damage-scroll-declared-v1-fast.patch<br>patches/approved/v060-fast/gpui-kit-draw-first-oracles-v1-kit09.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | G5 latency profile; Stage G damage and scroll shift |
| crates/rustui-gpui-fast/src/fast/a11y.rs | modified | patches/approved/fast/gpui-test-support-a11y-activation-v1-fast.patch | none of the named optimization groups |
| crates/rustui-gpui-fast/src/fast/glyphs.rs | modified | patches/approved/v060-fast/gpui-fast-g-r2b-disjoint-hover-order-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast/src/fast/interactivity.rs | modified | patches/approved/fast/a11y-grid-readonly-sort-v1-fast.patch<br>patches/approved/fast/gpui-tree-aria-disabled-v1-fast.patch | none of the named optimization groups |
| crates/rustui-gpui-fast/src/fast/mod.rs | modified | patches/approved/v060-fast/gpui-fast-buffered-frame-recorder-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-required-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| crates/rustui-gpui-fast/src/fast/rounded_clip_scene.rs | modified | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast/src/fast/tab_stop.rs | modified | patches/approved/fast/t17-inert-focus-scope-v1-fast.patch | none of the named optimization groups |
| crates/rustui-gpui-fast/src/gpui.rs | modified | patches/approved/v060-fast/gpui-fast-damage-frame-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-required-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | G5 latency profile; Stage G damage and scroll shift |
| crates/rustui-gpui-fast/src/key_dispatch.rs | modified | patches/approved/fast/t13-modal-focus-recovery-v1-fast.patch | none of the named optimization groups |
| crates/rustui-gpui-fast/src/platform.rs | modified | patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch<br>patches/approved/fast/gpui-macos-anchored-popup-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-frame-ahead-view-link-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-immediate-present-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-order-safety-v1-fast.patch | G5 latency profile |
| crates/rustui-gpui-fast/src/platform/test/window.rs | modified | patches/approved/fast/gpui-macos-anchored-popup-v1-fast.patch | none of the named optimization groups |
| crates/rustui-gpui-fast/src/scene.rs | modified | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast/src/subscription.rs | modified | patches/approved/v060-fast/gpui-fast-native-owner-proof-v1-fast.patch | G5 latency profile |
| crates/rustui-gpui-fast/src/text_system/line.rs | modified | patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch | none of the named optimization groups |
| crates/rustui-gpui-fast/src/text_system/line_layout.rs | modified | patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch | none of the named optimization groups |
| crates/rustui-gpui-fast/src/window.rs | modified | patches/approved/fast/gpui-frame-phases-v1-fast.patch<br>patches/approved/fast/gpui-frame-recorder-v1-fast.patch<br>patches/approved/fast/gpui-macos-anchored-popup-v1-fast.patch<br>patches/approved/fast/t13-modal-focus-recovery-v1-fast.patch<br>patches/approved/fast/t17-inert-focus-scope-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-buffered-frame-recorder-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-required-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| crates/rustui-gpui-fast/src/window/a11y.rs | modified | patches/approved/fast/gpui-fast-accessibility-parent-click-v1-fast.patch | none of the named optimization groups |
| crates/rustui-gpui-fast/src/window/a11y/debug.rs | modified | patches/approved/fast/a11y-grid-readonly-sort-v1-fast.patch<br>patches/approved/fast/gpui-fast-test-tree-disabled-v1-fast.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-fast/src/fast/change_present.rs | rustui_only | patches/approved/v060-fast/gpui-fast-change-coalescing-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-input-scoped-demand-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-native-scheduler-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | G5 latency profile |
| crates/rustui-gpui-fast/src/fast/damage/declared.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast/src/fast/damage/mod.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast/src/fast/damage/replay.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-declared-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2-paint-order-provenance-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2d-view-provenance-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2d-view-signatures-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast/src/fast/damage/scroll.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-declared-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast/src/fast/edit_present.rs | rustui_only | patches/approved/v060-fast/gpui-fast-draw-first-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-native-scheduler-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | G5 latency profile |
| crates/rustui-gpui-fast/src/fast/frame_pacing.rs | rustui_only | patches/approved/v060-fast/gpui-fast-frame-ahead-view-link-v1-fast.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | G5 latency profile |
| crates/rustui-gpui-fast/src/fast/frame_recorder.rs | rustui_only | patches/approved/v060-fast/gpui-fast-buffered-frame-recorder-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast/src/fast/g5_profile.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g5-profile-default-v1-fast.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | G5 latency profile |
| crates/rustui-gpui-fast/src/fast/immediate_present.rs | rustui_only | patches/approved/v060-fast/gpui-fast-change-coalescing-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-draw-first-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-frame-ahead-view-link-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-immediate-present-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-input-scoped-demand-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-native-scheduler-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-order-safety-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | G5 latency profile |
| crates/rustui-gpui-fast/src/fast/latency_breakdown.rs | rustui_only | patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | none of the named optimization groups |
| crates/rustui-gpui-fast/src/fast/native_scheduler.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-input-scoped-demand-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-native-scheduler-v1-fast.patch | G5 latency profile |
| crates/rustui-gpui-fast/src/fast/owner_present.rs | rustui_only | patches/approved/v060-fast/gpui-fast-native-owner-proof-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-native-owner-readers-v1-fast.patch | G5 latency profile |
| crates/rustui-gpui-fast/src/fast/present_hint.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-frame-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-required-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast/src/fast/present_order.rs | rustui_only | patches/approved/v060-fast/gpui-fast-change-coalescing-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-order-safety-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-apple/src/display_link.rs | modified | patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-apple/src/fast/composition.rs | modified | patches/approved/v060-fast/gpui-fast-g-fs2-texture-budget-v1-fast.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-apple/src/fast/layers/tests.rs | modified | patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-apple/src/fast/mod.rs | modified | patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-apple/src/fast/paths.rs | modified | patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-apple/src/fast/rounded_clip.rs | modified | patches/approved/v060-fast/gpui-fast-damage-plan-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/metal_atlas.rs | modified | patches/approved/v060-fast/gpui-fast-damage-plan-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/metal_renderer.rs | modified | patches/approved/v060-fast/release-fast-observer-separation.patch | display sync |
| crates/rustui-gpui-fast-apple/src/fast/damage/allocation_probe.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r2d-view-signatures-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/budget.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-fs2-texture-budget-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-apple/src/fast/damage/cpu.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/diagnosis.rs | rustui_only | patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-apple/src/fast/damage/encode.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/frame.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-frame-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-partial-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-verify-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/frame/backoff.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/frame/proof.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-frame-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-partial-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-verify-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-fs2-texture-budget-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2b-disjoint-hover-order-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2d-view-generation-proof-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2d-view-signatures-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-late-drawable-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/frame/proof/backoff.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/frame/proof/policy.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/frame/proof/scroll.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-declared-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/inputs.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-plan-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-verify-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/log.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/metrics.rs | rustui_only | patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-apple/src/fast/damage/mod.rs | rustui_only | patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-apple/src/fast/damage/order_probe.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r2-paint-order-provenance-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2b-disjoint-hover-order-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/partial.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-partial-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/plan.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-plan-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/plan/cache.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2d-view-generation-proof-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2d-view-signatures-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/plan/declared.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/plan/fixed.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/plan/hover_order.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r2b-disjoint-hover-order-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/plan/scroll.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-declared-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/plan/scroll_declared.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-declared-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/plan/views.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r2d-view-signatures-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/retained.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-frame-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/ring.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/shaders.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-partial-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-shaders-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/shift.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-declared-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/verify.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-verify-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/damage/view_sizes.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r2d-view-provenance-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| crates/rustui-gpui-fast-apple/src/fast/frame_pacing.rs | rustui_only | patches/approved/v060-fast/gpui-fast-frame-ahead-view-link-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | G5 latency profile |
| crates/rustui-gpui-fast-apple/src/fast/immediate_present.rs | rustui_only | patches/approved/v060-fast/gpui-fast-immediate-present-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-order-safety-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | G5 latency profile |
| crates/rustui-gpui-fast-apple/src/fast/late_drawable.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-late-drawable-v1-fast.patch | G5 latency profile |
| crates/rustui-gpui-fast-apple/src/fast/layers/fixtures/occluders.rs | rustui_only | patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-apple/src/fast/layers/fixtures/rounded_clip.rs | rustui_only | patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-apple/src/fast/present_order.rs | rustui_only | patches/approved/v060-fast/gpui-fast-p2-refresh-slot-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-order-safety-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-standalone-present-order-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | P-series |
| crates/rustui-gpui-fast-apple/src/fast/presented.rs | rustui_only | patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-macos/src/display_link.rs | modified | patches/approved/v060-fast/gpui-fast-frame-ahead-view-link-v1-fast.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-macos/src/fast/composition.rs | modified | patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-order-safety-v1-fast.patch | G5 latency profile; display sync |
| crates/rustui-gpui-fast-macos/src/fast/mod.rs | modified | patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| crates/rustui-gpui-fast-macos/src/platform.rs | modified | patches/approved/fast/gpui-macos-anchored-popup-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-native-scheduler-v1-fast.patch | G5 latency profile |
| crates/rustui-gpui-fast-macos/src/window.rs | modified | patches/approved/fast/gpui-macos-anchored-popup-v1-fast.patch<br>patches/approved/fast/gpui-macos-popup-child-teardown-v1-fast.patch<br>patches/approved/fast/gpui-macos-popup-defer-frame-v1-fast.patch<br>patches/approved/v060-fast/release-fast-native-focus-forwarder.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | display sync |
| crates/rustui-gpui-fast-macos/src/fast/display_sync.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch | G5 latency profile; display sync |
| crates/rustui-gpui-fast-macos/src/fast/frame_pacing.rs | rustui_only | patches/approved/v060-fast/gpui-fast-frame-ahead-view-link-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-p2-refresh-slot-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | G5 latency profile; P-series |
| crates/rustui-gpui-fast-macos/src/fast/immediate_present.rs | rustui_only | patches/approved/v060-fast/gpui-fast-immediate-present-v1-fast.patch | G5 latency profile |
| crates/rustui-gpui-fast-macos/src/fast/present_order.rs | rustui_only | patches/approved/v060-fast/gpui-fast-present-order-safety-v1-fast.patch | none of the named optimization groups |
| crates/rustui-gpui-web/src/ime_mirror.rs | modified | patches/approved/kit09/gpui-pre-web-accessible-name-v1.patch | none of the named optimization groups |
| crates/rustui-gpui-web/src/run_replacements.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-web/src/text_system.rs | modified | patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-web/src/window.rs | modified | patches/approved/kit09/gpui-pre-web-accessible-name-v1.patch | none of the named optimization groups |
| crates/rustui-gpui-wgpu/src/cosmic_text_system.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch<br>patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch | none of the named optimization groups |
| crates/rustui-gpui-windows/src/direct_write.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch | none of the named optimization groups |
| vendor/gpui-base-0.9.1/src/calendar.rs | modified | patches/approved/fast/gpui-base-calendar-date-limits-v1-kit08.patch<br>patches/approved/fast/gpui-calendar-keyboard-v1.patch<br>patches/approved/fast/gpui-calendar-multi-month-heading-v1-kit08.patch<br>patches/approved/fast/gpui-calendar-rtl-v1-kit08.patch<br>patches/approved/kit09/gpui-base-calendar-date-limits-v1-kit08.patch<br>patches/approved/kit09/gpui-calendar-keyboard-v1.patch<br>patches/approved/kit09/gpui-calendar-multi-month-heading-v1-kit08.patch<br>patches/approved/kit09/gpui-calendar-rtl-v1-kit08.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-base-0.9.1/src/input/base/element.rs | modified | patches/approved/fast/gpui-input-placeholder-color-v1-kit09.patch<br>patches/approved/kit09/gpui-input-placeholder-color-v1-kit09.patch<br>patches/approved/v060-kit/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-native-owner-proof-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-oracles-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-first-frame-editor-reuse-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch<br>patches/approved/v060-kit/release-kit-observer-separation.patch | G5 latency profile; Stage G damage and scroll shift |
| vendor/gpui-base-0.9.1/src/input/base/layout.rs | modified | patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch | G5 latency profile |
| vendor/gpui-base-0.9.1/src/input/base/state.rs | modified | patches/approved/fast/gpui-base-input-validation-description-v1-kit09.patch<br>patches/approved/kit09/gpui-base-input-validation-description-v1-kit09.patch<br>patches/approved/v060-kit/gpui-fast-draw-first-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-input-scoped-demand-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-native-owner-proof-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-async-colours-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-enter-cheap-first-default-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-enter-cheap-first-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-first-frame-editor-reuse-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch<br>patches/approved/v060-kit/release-kit-observer-separation.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | Enter cheap-first; G5 latency profile; P-series; Stage G damage and scroll shift |
| vendor/gpui-base-0.9.1/src/input/base/tab_stops.rs | modified | patches/approved/fast/rustui-bidi-tab-layout-fast-v1.patch<br>patches/approved/fast/rustui-bidi-tab-layout-test-fast-v1.patch<br>patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch | none of the named optimization groups |
| vendor/gpui-base-0.9.1/src/input/editor/display_map/inline_line.rs | modified | patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch | G5 latency profile |
| vendor/gpui-base-0.9.1/src/input/editor/display_map/text_wrapper.rs | modified | patches/approved/v060-kit/gpui-kit-first-frame-editor-reuse-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch | G5 latency profile |
| vendor/gpui-base-0.9.1/src/input/editor/highlighting.rs | modified | patches/approved/fast/gpui-input-placeholder-color-v1-kit09.patch<br>patches/approved/kit09/gpui-input-placeholder-color-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-base-0.9.1/src/input/mod.rs | modified | patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-first-frame-editor-reuse-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch<br>patches/approved/v060-kit/release-kit-observer-separation.patch | G5 latency profile |
| vendor/gpui-base-0.9.1/src/resizable/panel.rs | modified | patches/approved/fast/gpui-base-resize-first-move-v1-kit08.patch<br>patches/approved/fast/gpui-base-resize-first-move-v3-kit08.patch<br>patches/approved/kit09/gpui-base-resize-first-move-v1-kit08.patch<br>patches/approved/kit09/gpui-base-resize-first-move-v3-kit08.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-base-0.9.1/src/slider.rs | modified | patches/approved/fast/gpui-base-slider-endpoint-v1-kit09.patch<br>patches/approved/fast/gpui-base-slider-first-move-v1.patch<br>patches/approved/fast/gpui-base-slider-set-value-v2-kit09.patch<br>patches/approved/fast/gpui-base-slider-zero-track-v1.patch<br>patches/approved/kit09/gpui-base-slider-endpoint-v1-kit09.patch<br>patches/approved/kit09/gpui-base-slider-first-move-v1.patch<br>patches/approved/kit09/gpui-base-slider-set-value-v2-kit09.patch<br>patches/approved/kit09/gpui-base-slider-zero-track-v1.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-base-0.9.1/src/text/inline.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch | none of the named optimization groups |
| vendor/gpui-base-0.9.1/src/toolbar.rs | modified | patches/approved/fast/gpui-toolbar-rtl-v1-kit09.patch<br>patches/approved/kit09/gpui-toolbar-rtl-v1-kit09.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-base-0.9.1/src/tree.rs | modified | patches/approved/fast/gpui-component-tree-accessible-name-v1-kit08.patch<br>patches/approved/fast/gpui-tree-aria-disabled-row-v1-kit08.patch<br>patches/approved/fast/gpui-tree-aria-level-v1-kit08.patch<br>patches/approved/fast/gpui-tree-disabled-keyboard-v2.patch<br>patches/approved/fast/r15-tree-disabled-focus-v1.patch<br>patches/approved/kit09/gpui-component-tree-accessible-name-v1-kit08.patch<br>patches/approved/kit09/gpui-tree-aria-disabled-row-v1-kit08.patch<br>patches/approved/kit09/gpui-tree-aria-level-v1-kit08.patch<br>patches/approved/kit09/gpui-tree-disabled-keyboard-v2.patch<br>patches/approved/kit09/r15-tree-disabled-focus-v1.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-base-0.9.1/src/input/base/prepaint_reuse.rs | rustui_only | patches/approved/v060-kit/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch | G5 latency profile; Stage G damage and scroll shift |
| vendor/gpui-component-0.9.1/src/dialog/dialog.rs | modified | patches/approved/kit09/gpui-component-tracked-dialog-focus-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/diff/state.rs | modified | patches/approved/fast/gpui-component-web-syntax-runtime-v1-kit08.patch<br>patches/approved/kit09/gpui-component-web-syntax-runtime-v1-kit08.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/highlighter/highlighter.rs | modified | patches/approved/fast/gpui-component-web-syntax-runtime-v1-kit08.patch<br>patches/approved/kit09/gpui-component-web-syntax-runtime-v1-kit08.patch<br>patches/approved/v060-kit/gpui-component-rust-empty-injections-v1-kit09.patch<br>patches/approved/v060-kit/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-async-colours-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-colour-edit-mapping-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-injection-ranges-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-counter-v1-kit09.patch | G5 latency profile; L9 highlighter |
| vendor/gpui-component-0.9.1/src/highlighter/input_adapter.rs | modified | patches/approved/v060-kit/gpui-fast-draw-first-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-native-scheduler-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-async-colours-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-colour-edit-mapping-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-injection-ranges-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-oracles-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-first-frame-editor-reuse-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-cache-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-counter-v1-kit09.patch<br>patches/approved/v060-kit/release-kit-observer-separation.patch | G5 latency profile; L9 highlighter |
| vendor/gpui-component-0.9.1/src/input/input.rs | modified | patches/approved/fast/gpui-base-input-validation-description-v1-kit09.patch<br>patches/approved/fast/gpui-input-placeholder-color-v1-kit09.patch<br>patches/approved/kit09/gpui-base-input-validation-description-v1-kit09.patch<br>patches/approved/kit09/gpui-input-placeholder-color-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/input/mod.rs | modified | patches/approved/v060-kit/gpui-kit-enter-cheap-first-v1-kit09.patch | Enter cheap-first; P-series |
| vendor/gpui-component-0.9.1/src/input/syntax_context.rs | modified | patches/approved/fast/gpui-component-web-syntax-runtime-v3-kit08.patch<br>patches/approved/kit09/gpui-component-web-syntax-runtime-v3-kit08.patch<br>patches/approved/v060-kit/gpui-kit-enter-cheap-first-v1-kit09.patch | Enter cheap-first; P-series |
| vendor/gpui-component-0.9.1/src/lib.rs | modified | patches/approved/kit09/gpui-component-tracked-dialog-focus-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/list/list.rs | modified | patches/approved/fast/gpui-component-select-popup-rtl-v1-kit08.patch<br>patches/approved/fast/gpui-selectable-list-semantics-v2.patch<br>patches/approved/kit09/gpui-component-select-popup-rtl-v1-kit08.patch<br>patches/approved/kit09/gpui-selectable-list-semantics-v2.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/menu/dropdown_menu.rs | modified | patches/approved/fast/r15b-dropdown-menu-refresh-v1.patch<br>patches/approved/kit09/r15b-dropdown-menu-refresh-v1.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/menu/menu_item.rs | modified | patches/approved/fast/r15b-menu-item-disabled-v1-kit09.patch<br>patches/approved/kit09/r15b-menu-item-disabled-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/menu/popup_menu.rs | modified | patches/approved/fast/gpui-component-popup-menu-disabled-confirm-v1-kit08.patch<br>patches/approved/fast/r15b-popup-menu-recovery-v1-kit09.patch<br>patches/approved/kit09/gpui-component-popup-menu-disabled-confirm-v1-kit08.patch<br>patches/approved/kit09/r15b-popup-menu-recovery-v1-kit09.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/root.rs | modified | patches/approved/kit09/gpui-component-tracked-dialog-focus-v1-kit09.patch<br>patches/approved/kit09/t13-modal-focus-recovery-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/searchable_list/adapter.rs | modified | patches/approved/fast/gpui-component-select-popup-rtl-v1-kit08.patch<br>patches/approved/kit09/gpui-component-select-popup-rtl-v1-kit08.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/searchable_list/item.rs | modified | patches/approved/fast/gpui-component-select-popup-rtl-v1-kit08.patch<br>patches/approved/kit09/gpui-component-select-popup-rtl-v1-kit08.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/select.rs | modified | patches/approved/fast/gpui-component-select-rtl-alignment-v1.patch<br>patches/approved/fast/gpui-component-select-rtl-alignment-v2-kit08.patch<br>patches/approved/fast/gpui-component-select-rtl-alignment-v3-kit08.patch<br>patches/approved/fast/gpui-component-select-rtl-auto-width-v4-kit08.patch<br>patches/approved/fast/gpui-component-select-rtl-auto-width-v6-kit08.patch<br>patches/approved/kit09/gpui-component-select-rtl-alignment-v1.patch<br>patches/approved/kit09/gpui-component-select-rtl-alignment-v2-kit08.patch<br>patches/approved/kit09/gpui-component-select-rtl-alignment-v3-kit08.patch<br>patches/approved/kit09/gpui-component-select-rtl-auto-width-v4-kit08.patch<br>patches/approved/kit09/gpui-component-select-rtl-auto-width-v6-kit08.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/sheet.rs | modified | patches/approved/kit09/gpui-component-sheet-close-accessibility-v1-kit09.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/sidebar/menu.rs | modified | patches/approved/fast/gpui-component-sidebar-disabled-a11y-v1-kit09.patch<br>patches/approved/kit09/gpui-component-sidebar-disabled-a11y-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/table/data_table.rs | modified | patches/approved/fast/gpui-component-table-delegate-accessibility-v1-kit09.patch<br>patches/approved/kit09/gpui-component-table-delegate-accessibility-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/table/state.rs | modified | patches/approved/fast/gpui-component-table-delegate-accessibility-v1-kit09.patch<br>patches/approved/kit09/gpui-component-table-delegate-accessibility-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/time/calendar.rs | modified | patches/approved/fast/gpui-calendar-rtl-v1-kit08.patch<br>patches/approved/fast/gpui-component-calendar-fr-ar-v1-kit09.patch<br>patches/approved/kit09/gpui-calendar-rtl-v1-kit08.patch<br>patches/approved/kit09/gpui-component-calendar-fr-ar-v1-kit09.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/time/date_picker.rs | modified | patches/approved/fast/gpui-calendar-keyboard-v1.patch<br>patches/approved/fast/gpui-calendar-rtl-v1-kit08.patch<br>patches/approved/fast/gpui-component-date-picker-accessibility-v1.patch<br>patches/approved/fast/gpui-component-date-picker-localization-v2-kit08.patch<br>patches/approved/fast/gpui-component-date-picker-rtl-alignment-v1-kit08.patch<br>patches/approved/kit09/gpui-calendar-keyboard-v1.patch<br>patches/approved/kit09/gpui-calendar-rtl-v1-kit08.patch<br>patches/approved/kit09/gpui-component-date-picker-accessibility-v1.patch<br>patches/approved/kit09/gpui-component-date-picker-localization-v2-kit08.patch<br>patches/approved/kit09/gpui-component-date-picker-rtl-alignment-v1-kit08.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/toolbar.rs | modified | patches/approved/fast/gpui-toolbar-rtl-v1-kit09.patch<br>patches/approved/kit09/gpui-toolbar-rtl-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/tree.rs | modified | patches/approved/fast/gpui-component-tree-accessible-name-v1-kit08.patch<br>patches/approved/kit09/gpui-component-tree-accessible-name-v1-kit08.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/window_ext.rs | modified | patches/approved/kit09/gpui-component-tracked-dialog-focus-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/highlighter/draw_first_background.rs | rustui_only | patches/approved/v060-kit/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-async-colours-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-colour-edit-mapping-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-injection-ranges-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-oracles-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-cache-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-counter-v1-kit09.patch | G5 latency profile; L9 highlighter |
| vendor/gpui-component-0.9.1/src/highlighter/draw_first_cache.rs | rustui_only | patches/approved/v060-kit/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-async-colours-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-colour-edit-mapping-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-cache-v1-kit09.patch | G5 latency profile |
| vendor/gpui-component-0.9.1/src/highlighter/draw_first_folds.rs | rustui_only | patches/approved/v060-kit/gpui-kit-fold-cache-boundaries-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-cache-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-revision-counter-v1-kit09.patch<br>patches/approved/v060-kit/gpui-kit-fold-unchanged-row-reuse-v1-kit09.patch | G5 latency profile |
| vendor/gpui-component-0.9.1/src/highlighter/rust_empty.rs | rustui_only | patches/approved/v060-kit/gpui-component-rust-empty-injections-v1-kit09.patch<br>patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-kit/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-injection-ranges-v1-fast.patch | G5 latency profile; L9 highlighter |
| vendor/gpui-component-0.9.1/src/highlighter/rust_empty_tests.rs | rustui_only | patches/approved/v060-kit/gpui-component-rust-empty-injections-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-component-0.9.1/src/highlighter/rust_injection_ranges.rs | rustui_only | patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-kit/gpui-kit-draw-first-injection-ranges-v1-fast.patch | G5 latency profile; L9 highlighter |
| vendor/gpui-fast-0.1.14/src/app.rs | modified | patches/approved/v060-fast/gpui-fast-draw-first-v1-fast.patch | G5 latency profile |
| vendor/gpui-fast-0.1.14/src/app/test_context.rs | modified | patches/approved/fast/gpui-macos-anchored-popup-v1-fast.patch<br>patches/approved/fast/gpui-test-window-a11y-default-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-0.1.14/src/elements/div.rs | modified | patches/approved/fast/a11y-grid-readonly-sort-v1-fast.patch<br>patches/approved/fast/gpui-fast-accessibility-parent-click-v1-fast.patch<br>patches/approved/fast/gpui-tree-aria-disabled-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-0.1.14/src/elements/uniform_list.rs | modified | patches/approved/v060-fast/gpui-fast-damage-scroll-declared-v1-fast.patch<br>patches/approved/v060-fast/gpui-kit-draw-first-oracles-v1-kit09.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | G5 latency profile; Stage G damage and scroll shift |
| vendor/gpui-fast-0.1.14/src/fast/a11y.rs | modified | patches/approved/fast/gpui-test-support-a11y-activation-v1-fast.patch | none of the named optimization groups |
| vendor/gpui-fast-0.1.14/src/fast/glyphs.rs | modified | patches/approved/v060-fast/gpui-fast-g-r2b-disjoint-hover-order-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-0.1.14/src/fast/interactivity.rs | modified | patches/approved/fast/a11y-grid-readonly-sort-v1-fast.patch<br>patches/approved/fast/gpui-tree-aria-disabled-v1-fast.patch | none of the named optimization groups |
| vendor/gpui-fast-0.1.14/src/fast/mod.rs | modified | patches/approved/v060-fast/gpui-fast-buffered-frame-recorder-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-required-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| vendor/gpui-fast-0.1.14/src/fast/rounded_clip_scene.rs | modified | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-0.1.14/src/fast/tab_stop.rs | modified | patches/approved/fast/t17-inert-focus-scope-v1-fast.patch | none of the named optimization groups |
| vendor/gpui-fast-0.1.14/src/gpui.rs | modified | patches/approved/v060-fast/gpui-fast-damage-frame-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-required-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | G5 latency profile; Stage G damage and scroll shift |
| vendor/gpui-fast-0.1.14/src/key_dispatch.rs | modified | patches/approved/fast/t13-modal-focus-recovery-v1-fast.patch | none of the named optimization groups |
| vendor/gpui-fast-0.1.14/src/platform.rs | modified | patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch<br>patches/approved/fast/gpui-macos-anchored-popup-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-frame-ahead-view-link-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-immediate-present-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-order-safety-v1-fast.patch | G5 latency profile |
| vendor/gpui-fast-0.1.14/src/platform/test/window.rs | modified | patches/approved/fast/gpui-macos-anchored-popup-v1-fast.patch | none of the named optimization groups |
| vendor/gpui-fast-0.1.14/src/scene.rs | modified | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-0.1.14/src/subscription.rs | modified | patches/approved/v060-fast/gpui-fast-native-owner-proof-v1-fast.patch | G5 latency profile |
| vendor/gpui-fast-0.1.14/src/text_system/line.rs | modified | patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch | none of the named optimization groups |
| vendor/gpui-fast-0.1.14/src/text_system/line_layout.rs | modified | patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch | none of the named optimization groups |
| vendor/gpui-fast-0.1.14/src/window.rs | modified | patches/approved/fast/gpui-frame-phases-v1-fast.patch<br>patches/approved/fast/gpui-frame-recorder-v1-fast.patch<br>patches/approved/fast/gpui-macos-anchored-popup-v1-fast.patch<br>patches/approved/fast/t13-modal-focus-recovery-v1-fast.patch<br>patches/approved/fast/t17-inert-focus-scope-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-buffered-frame-recorder-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-required-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| vendor/gpui-fast-0.1.14/src/window/a11y.rs | modified | patches/approved/fast/gpui-fast-accessibility-parent-click-v1-fast.patch | none of the named optimization groups |
| vendor/gpui-fast-0.1.14/src/window/a11y/debug.rs | modified | patches/approved/fast/a11y-grid-readonly-sort-v1-fast.patch<br>patches/approved/fast/gpui-fast-test-tree-disabled-v1-fast.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-fast-0.1.14/src/fast/change_present.rs | rustui_only | patches/approved/v060-fast/gpui-fast-change-coalescing-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-input-scoped-demand-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-native-scheduler-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | G5 latency profile |
| vendor/gpui-fast-0.1.14/src/fast/damage/declared.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-0.1.14/src/fast/damage/mod.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-0.1.14/src/fast/damage/replay.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-declared-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2-paint-order-provenance-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2d-view-provenance-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2d-view-signatures-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-0.1.14/src/fast/damage/scroll.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-declared-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-0.1.14/src/fast/edit_present.rs | rustui_only | patches/approved/v060-fast/gpui-fast-draw-first-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-native-scheduler-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | G5 latency profile |
| vendor/gpui-fast-0.1.14/src/fast/frame_pacing.rs | rustui_only | patches/approved/v060-fast/gpui-fast-frame-ahead-view-link-v1-fast.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | G5 latency profile |
| vendor/gpui-fast-0.1.14/src/fast/frame_recorder.rs | rustui_only | patches/approved/v060-fast/gpui-fast-buffered-frame-recorder-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-0.1.14/src/fast/g5_profile.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g5-profile-default-v1-fast.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | G5 latency profile |
| vendor/gpui-fast-0.1.14/src/fast/immediate_present.rs | rustui_only | patches/approved/v060-fast/gpui-fast-change-coalescing-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-draw-first-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-frame-ahead-view-link-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-immediate-present-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-input-scoped-demand-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-native-scheduler-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-order-safety-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | G5 latency profile |
| vendor/gpui-fast-0.1.14/src/fast/latency_breakdown.rs | rustui_only | patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | none of the named optimization groups |
| vendor/gpui-fast-0.1.14/src/fast/native_scheduler.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-input-scoped-demand-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-native-scheduler-v1-fast.patch | G5 latency profile |
| vendor/gpui-fast-0.1.14/src/fast/owner_present.rs | rustui_only | patches/approved/v060-fast/gpui-fast-native-owner-proof-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-native-owner-readers-v1-fast.patch | G5 latency profile |
| vendor/gpui-fast-0.1.14/src/fast/present_hint.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-frame-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-required-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-0.1.14/src/fast/present_order.rs | rustui_only | patches/approved/v060-fast/gpui-fast-change-coalescing-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-order-safety-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-fast-apple-0.1.14/src/display_link.rs | modified | patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| vendor/gpui-fast-apple-0.1.14/src/fast/composition.rs | modified | patches/approved/v060-fast/gpui-fast-g-fs2-texture-budget-v1-fast.patch | none of the named optimization groups |
| vendor/gpui-fast-apple-0.1.14/src/fast/layers/tests.rs | modified | patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-fast-apple-0.1.14/src/fast/mod.rs | modified | patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| vendor/gpui-fast-apple-0.1.14/src/fast/paths.rs | modified | patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| vendor/gpui-fast-apple-0.1.14/src/fast/rounded_clip.rs | modified | patches/approved/v060-fast/gpui-fast-damage-plan-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/metal_atlas.rs | modified | patches/approved/v060-fast/gpui-fast-damage-plan-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/metal_renderer.rs | modified | patches/approved/v060-fast/release-fast-observer-separation.patch | display sync |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/allocation_probe.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r2d-view-signatures-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/budget.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-fs2-texture-budget-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/cpu.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/diagnosis.rs | rustui_only | patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | none of the named optimization groups |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/encode.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/frame.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-frame-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-partial-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-verify-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/frame/backoff.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/frame/proof.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-frame-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-partial-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-verify-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-fs2-texture-budget-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2b-disjoint-hover-order-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2d-view-generation-proof-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2d-view-signatures-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-late-drawable-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/frame/proof/backoff.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/frame/proof/policy.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/frame/proof/scroll.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-declared-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/inputs.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-plan-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-verify-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/log.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/metrics.rs | rustui_only | patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/mod.rs | rustui_only | patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/order_probe.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r2-paint-order-provenance-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2b-disjoint-hover-order-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/partial.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-partial-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-plan-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan/cache.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2d-view-generation-proof-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2d-view-signatures-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan/declared.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan/fixed.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan/hover_order.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r2b-disjoint-hover-order-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan/scroll.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-declared-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan/scroll_declared.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-declared-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan/views.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r2d-view-signatures-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/retained.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-frame-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/ring.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/shaders.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-partial-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-shaders-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/shift.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-scroll-declared-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-damage-scroll-shift-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/verify.rs | rustui_only | patches/approved/v060-fast/gpui-fast-damage-verify-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/damage/view_sizes.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g-r2d-view-provenance-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | Stage G damage and scroll shift |
| vendor/gpui-fast-apple-0.1.14/src/fast/frame_pacing.rs | rustui_only | patches/approved/v060-fast/gpui-fast-frame-ahead-view-link-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | G5 latency profile |
| vendor/gpui-fast-apple-0.1.14/src/fast/immediate_present.rs | rustui_only | patches/approved/v060-fast/gpui-fast-immediate-present-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-order-safety-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | G5 latency profile |
| vendor/gpui-fast-apple-0.1.14/src/fast/late_drawable.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-late-drawable-v1-fast.patch | G5 latency profile |
| vendor/gpui-fast-apple-0.1.14/src/fast/layers/fixtures/occluders.rs | rustui_only | patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-fast-apple-0.1.14/src/fast/layers/fixtures/rounded_clip.rs | rustui_only | patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-fast-apple-0.1.14/src/fast/present_order.rs | rustui_only | patches/approved/v060-fast/gpui-fast-p2-refresh-slot-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-order-safety-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-standalone-present-order-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | P-series |
| vendor/gpui-fast-apple-0.1.14/src/fast/presented.rs | rustui_only | patches/approved/v060-fast/release-fast-observer-separation.patch | none of the named optimization groups |
| vendor/gpui-fast-macos-0.1.14/src/display_link.rs | modified | patches/approved/v060-fast/gpui-fast-frame-ahead-view-link-v1-fast.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-fast-macos-0.1.14/src/fast/composition.rs | modified | patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-present-order-safety-v1-fast.patch | G5 latency profile; display sync |
| vendor/gpui-fast-macos-0.1.14/src/fast/mod.rs | modified | patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-fast-macos-0.1.14/src/platform.rs | modified | patches/approved/fast/gpui-macos-anchored-popup-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-native-scheduler-v1-fast.patch | G5 latency profile |
| vendor/gpui-fast-macos-0.1.14/src/window.rs | modified | patches/approved/fast/gpui-macos-anchored-popup-v1-fast.patch<br>patches/approved/fast/gpui-macos-popup-child-teardown-v1-fast.patch<br>patches/approved/fast/gpui-macos-popup-defer-frame-v1-fast.patch<br>patches/approved/v060-fast/release-fast-native-focus-forwarder.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch | display sync |
| vendor/gpui-fast-macos-0.1.14/src/fast/display_sync.rs | rustui_only | patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch | G5 latency profile; display sync |
| vendor/gpui-fast-macos-0.1.14/src/fast/frame_pacing.rs | rustui_only | patches/approved/v060-fast/gpui-fast-frame-ahead-view-link-v1-fast.patch<br>patches/approved/v060-fast/gpui-fast-p2-refresh-slot-v1-fast.patch<br>patches/approved/v060-fast/release-fast-observer-separation.patch<br>patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch | G5 latency profile; P-series |
| vendor/gpui-fast-macos-0.1.14/src/fast/immediate_present.rs | rustui_only | patches/approved/v060-fast/gpui-fast-immediate-present-v1-fast.patch | G5 latency profile |
| vendor/gpui-fast-macos-0.1.14/src/fast/present_order.rs | rustui_only | patches/approved/v060-fast/gpui-fast-present-order-safety-v1-fast.patch | none of the named optimization groups |
| vendor/gpui-fast-web-0.1.14/src/text_system.rs | modified | patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch | none of the named optimization groups |
| vendor/gpui-fast-wgpu-0.1.14/src/cosmic_text_system.rs | modified | patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch | none of the named optimization groups |
| vendor/gpui-pre-0.3.12/src/app/test_context.rs | modified | patches/approved/kit09/gpui-macos-anchored-popup-v1-kit09.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-pre-0.3.12/src/elements/div.rs | modified | patches/approved/kit09/a11y-grid-readonly-sort-v1-kit09.patch<br>patches/approved/kit09/gpui-primary-mousedown-click-v2.patch<br>patches/approved/kit09/gpui-tree-aria-disabled-v1-kit08.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-pre-0.3.12/src/key_dispatch.rs | modified | patches/approved/kit09/t13-modal-focus-recovery-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-pre-0.3.12/src/platform.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch<br>patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch<br>patches/approved/kit09/gpui-macos-anchored-popup-v1-kit09.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-pre-0.3.12/src/platform/test/window.rs | modified | patches/approved/kit09/gpui-macos-anchored-popup-v1-kit09.patch<br>patches/approved/kit09/gpui-pre-test-a11y-activation-v1.patch | none of the named optimization groups |
| vendor/gpui-pre-0.3.12/src/tab_stop.rs | modified | patches/approved/kit09/t17-inert-focus-scope-v1-kit08-kit09.patch | none of the named optimization groups |
| vendor/gpui-pre-0.3.12/src/text_system/line.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch<br>patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch | none of the named optimization groups |
| vendor/gpui-pre-0.3.12/src/text_system/line_layout.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch<br>patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch | none of the named optimization groups |
| vendor/gpui-pre-0.3.12/src/window.rs | modified | patches/approved/kit09/gpui-macos-anchored-popup-v1-kit09.patch<br>patches/approved/kit09/gpui-pre-web-accessible-name-v1.patch<br>patches/approved/kit09/t13-modal-focus-recovery-v1-kit09.patch<br>patches/approved/kit09/t17-inert-focus-scope-v1-kit08-kit09.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-pre-0.3.12/src/window/a11y.rs | modified | patches/approved/kit09/g10-parent-node-id-v1.patch | none of the named optimization groups |
| vendor/gpui-pre-0.3.12/src/window/a11y/debug.rs | modified | patches/approved/kit09/a11y-grid-readonly-sort-v1-kit09.patch<br>patches/approved/kit09/g10-labelled-by-tree-v1-kit08.patch<br>patches/approved/kit09/r15-test-tree-disabled-v1-kit08.patch<br>patches/approved/v060-kit/release-kit-workspace-format.patch | none of the named optimization groups |
| vendor/gpui-pre-apple-0.3.12/src/text_system.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch | none of the named optimization groups |
| vendor/gpui-pre-macos-0.3.12/src/platform.rs | modified | patches/approved/kit09/gpui-macos-anchored-popup-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-pre-macos-0.3.12/src/window.rs | modified | patches/approved/kit09/gpui-macos-anchored-popup-v1-kit09.patch<br>patches/approved/kit09/gpui-macos-focused-element-forwarder-v1-kit08.patch<br>patches/approved/kit09/gpui-macos-map-or-default-v1-kit09.patch<br>patches/approved/kit09/gpui-macos-popup-child-teardown-v1-kit09.patch | none of the named optimization groups |
| vendor/gpui-pre-web-0.3.12/src/ime_mirror.rs | modified | patches/approved/kit09/gpui-pre-web-accessible-name-v1.patch | none of the named optimization groups |
| vendor/gpui-pre-web-0.3.12/src/run_replacements.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch | none of the named optimization groups |
| vendor/gpui-pre-web-0.3.12/src/text_system.rs | modified | patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch | none of the named optimization groups |
| vendor/gpui-pre-web-0.3.12/src/window.rs | modified | patches/approved/kit09/gpui-pre-web-accessible-name-v1.patch | none of the named optimization groups |
| vendor/gpui-pre-wgpu-0.3.12/src/cosmic_text_system.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch<br>patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch | none of the named optimization groups |
| vendor/gpui-pre-windows-0.3.12/src/direct_write.rs | modified | patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch | none of the named optimization groups |


### Optimization evidence

| Name | Evidence and attribution rule | Owned .rs files |
| --- | --- | --- |
| G5 latency profile | Approved G5/draw-first/native-scheduler/prepaint patches and their changed hunks; docs/perf/G5-SUMMARY.md | 34 |
| display sync | Changed patch hunks reference the NO_DISPLAY_SYNC / experimental_display_sync controls; docs/RELEASE-0.6.0.md | 4 |
| borrow-text | Commit 77133004fd120114f79b029da4cbad79b2b2f2cc changes crates/rustui/src/components/advanced/code_editor.rs, outside the three upstream families; therefore zero mapped family files. The optimization is explicitly accounted for, not silently dropped. | 0 |
| Enter cheap-first | Approved enter-cheap-first patches and RUSTUI_P4_ENTER_CHEAP_FIRST; docs/perf/P4-4-enter.md | 3 |
| L9 highlighter | Approved scoped-injection patches plus G5-L9 commit 2f5a4f134fbcc696df483aed98c736e076ad1368 and docs/perf/G5-L9-injection-reuse.md | 5 |
| Stage G damage and scroll shift | Approved damage/G-R patches; the patch target identifies each affected file. Damage remains opt-in as recorded in docs/RELEASE-0.6.0.md. | 45 |
| P-series | Approved P2 refresh-slot and P4 Enter changes, identified by ticket/control names; no timing budget is changed. | 5 |


## Exact path normalization

1. Parse every real `diff --git` and plain unified `---` / `+++` header in all 187 approved patch files. Decode Git quoting, strip one leading `a/` or `b/`, and exclude `/dev/null` as an addition/deletion sentinel (33 occurrences). Do not read path-like text inside a hunk as a file header.
2. Strip the longest verified crate-root prefix, including its crate folder. Preserve the remaining path byte-for-byte as the path inside the package. Replace the folder identity with the authenticated published package name; do not mechanically replace hyphens/underscores or infer identity from a similar name.
3. Current roots use the verified crate map. Eight retired roots resolve through the exact R100 Cargo.toml rename, with equal original/current Git blobs, and the same authenticated package checksum. The six non-family packages appearing in patch headers have separately authenticated index/archive checksums; they are auxiliary normalization entries, not newly adopted dependencies or new vendor-crates branches.
4. Upstream paths use the Git folders proven by the archive/Git comparison and the helper mappings below. For each commit, verify the nearest mapped manifest’s actual package identity. Read old paths against its parent and new paths against the commit, including BOTH sides of every rename. The nested derive-refineable package wins over its enclosing package.
5. Normalize every modified or RustUI-only file in an owned mapped crate, including Cargo/metadata/shader files as well as all Rust files; the owned-file overlap includes all file types, beyond the narrower `.rs` attribution requirement.
6. Match exact `(package, path inside package)` pairs. Unmapped upstream paths are possible conflicts, never a clean none. A row without known overlaps but with unmapped paths says `possible conflict` in its overlap cells. Root workspace files, sites/examples, and crates RustUI does not use remain explicit possible conflicts.

| Retired root | Current archive root | Authenticated package/version | R100 manifest blob |
| --- | --- | --- | --- |
| crates/rustui-block | archive/pre-fast/crates/rustui-block | block 0.1.6 | eee0f72255fd9ca40c019ad15ccf9ecef8605ef0 |
| crates/rustui-cocoa | archive/pre-fast/crates/rustui-cocoa | cocoa 0.26.1 | 3b5d7e186ff646151f61e43e483abc3e647d506a |
| crates/rustui-cocoa-foundation | archive/pre-fast/crates/rustui-cocoa-foundation | cocoa-foundation 0.2.1 | 813dcb5f7fe8ae37d930c21eb588c99ddbc925c7 |
| crates/rustui-gpui-apple | archive/pre-fast/crates/rustui-gpui-apple | gpui-pre-apple 0.3.12 | 626b90934313cd5d4045e6deb846839143393e80 |
| crates/rustui-gpui-macos | archive/pre-fast/crates/rustui-gpui-macos | gpui-pre-macos 0.3.12 | badf6dad543af3ccfc980703aad8842b852a075e |
| crates/rustui-gpui-platform | archive/pre-fast/crates/rustui-gpui-platform | gpui-pre-platform 0.3.12 | 23f1ce159ddd43ab71924da10b2f5861ecbd8efe |
| crates/rustui-metal | archive/pre-fast/crates/rustui-metal | metal 0.33.0 | 38ecee82b8d7b49e0946451c08424d5b3b6eda58 |
| crates/rustui-objc-foundation | archive/pre-fast/crates/rustui-objc-foundation | objc-foundation 0.1.1 | ef6e8fafcc1d3505805ea68a538031c849593386 |


| Auxiliary vendor root | Package/version | Authenticated crates.io checksum |
| --- | --- | --- |
| vendor/block-0.1.6 | block 0.1.6 | 0d8c1fef690941d3e7788d328517591fecc684c084084702d6ff1641e993699a |
| vendor/cocoa-0.26.1 | cocoa 0.26.1 | ad36507aeb7e16159dfe68db81ccc27571c3ccd4b76fb2fb72fc59e7a4b1b64c |
| vendor/cocoa-foundation-0.2.1 | cocoa-foundation 0.2.1 | 81411967c50ee9a1fc11365f8c585f863a22a9697c89239c452292c40ba79b0d |
| vendor/metal-0.33.0 | metal 0.33.0 | c7047791b5bc903b8cd963014b355f71dc9864a9a0b727057676c1dcae5cbc15 |
| vendor/objc-foundation-0.1.1 | objc-foundation 0.1.1 | 1add1b659e36c9607c7aab864a76c7a4c2760cd0cd2e120f3fb8b952c7e22bf9 |
| vendor/cosmic-text-0.19.0 | cosmic-text 0.19.0 | be17b688510d934ce13f48a2beba700e11583e281e0fda99c22bb256a14eda73 |


### Upstream helper mapping evidence

These Fast-repository helper folders map to gpui-pre dependencies by authenticated publication metadata, actual original/Fast manifest identities and byte-identical Rust source. Fast publication folders retain their Fast identity; they are not also assigned to legacy gpui-pre core/platform packages.

| Fast Git folder | Published package | Identical Rust files |
| --- | --- | --- |
| crates/bench_metrics | gpui-pre-bench-metrics | 1 |
| crates/collections | gpui-pre-collections | 3 |
| crates/refineable/derive_refineable | gpui-pre-derive-refineable | 1 |
| crates/http_client | gpui-pre-http-client | 2 |
| crates/http_client_tls | gpui-pre-http-client-tls | 1 |
| crates/gpui_ios | gpui-pre-ios | 10 |
| crates/refineable | gpui-pre-refineable | 1 |
| crates/reqwest_client | gpui-pre-reqwest-client | 1 |
| crates/scheduler | gpui-pre-scheduler | 5 |
| crates/gpui_shared_string | gpui-pre-shared-string | 1 |
| crates/sum_tree | gpui-pre-sum-tree | 4 |
| crates/gpui_util | gpui-pre-util | 2 |
| crates/ztracing | gpui-pre-ztracing | 3 |
| crates/ztracing_macro | gpui-pre-ztracing-macro | 1 |


## Recalculated overlap-v2 — provisional, blocked

The original R-PRE-1 CSVs are unchanged. New files retain their SHA, release and primary category and add upgrade steps: A = Fast through 0.1.16 / Kit 0.10.0; B = Fast through 0.1.19 / Kit 0.11.0; C = Fast 0.1.20 / Kit 0.12.0. All intervening Fast tags are included in their step.

| Library | git non-merge commits | CSV rows | Commits with known overlap | Commits with possible-conflict paths |
| --- | --- | --- | --- | --- |
| fast | 146 | 146 | 65 | 46 |
| kit | 265 | 265 | 125 | 122 |


Counts of patches, owned files and optimization-tagged files below are unique sets within each step, not numbers of match incidences. Optimization-tagged files are distinct normalized file identities; vendor/owned copies of the same package-relative file count once. Possible-conflict commits may also have known overlaps.

| Step | Commits | Overlapping commits | Distinct patches | Owned files | Optimization-tagged files | Possible-conflict commits | Unmapped upstream paths |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A | 136 | 57 | 138 | 53 | 14 | 49 | 172 |
| B | 125 | 58 | 111 | 51 | 21 | 55 | 123 |
| C | 150 | 75 | 108 | 45 | 13 | 64 | 142 |


### Unmapped approved patch paths

| Patch file | Raw path | Reason |
| --- | --- | --- |
| none | none | All 1,900 non-null patch/header pairs map; 33 /dev/null sentinels excluded. |


### Unmapped upstream paths — possible conflicts

Every unique library/path is listed below; the overlap-v2 CSV records the full per-commit path sets. These paths are not guessed to be disjoint from RustUI.

| Library | Raw upstream path | Commits | Reason |
| --- | --- | --- | --- |
| fast | .github/workflows/ci.yml | 2 | Outside the authenticated package-folder mappings; possible conflict |
| fast | Cargo.lock | 2 | Outside the authenticated package-folder mappings; possible conflict |
| fast | Cargo.toml | 2 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/gpui_perf/examples/native_webview.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/path/src/abs_path.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/path/src/path_component.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/path/src/rel_path.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/util/src/fs.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/util/src/libc_type.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/util/src/markdown.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/util/src/path_list.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/util/src/paths.rs | 6 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/util/src/shell.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/util/src/util.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/util_macros/Cargo.toml | 1 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/util_macros/src/util_macros.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/zlog/src/filter.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| fast | crates/zlog/src/zlog.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| fast | docs/architecture.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| fast | docs/scroll-layers.md | 4 | Outside the authenticated package-folder mappings; possible conflict |
| fast | docs/upstream-sync.md | 4 | Outside the authenticated package-folder mappings; possible conflict |
| fast | release.toml | 3 | Outside the authenticated package-folder mappings; possible conflict |
| fast | script/prepare-release.ts | 2 | Outside the authenticated package-folder mappings; possible conflict |
| fast | script/release-common.ts | 1 | Outside the authenticated package-folder mappings; possible conflict |
| fast | script/release.test.ts | 2 | Outside the authenticated package-folder mappings; possible conflict |
| fast | script/upstream-allowlist | 22 | Outside the authenticated package-folder mappings; possible conflict |
| kit | .claude-plugin/marketplace.json | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | .claude-plugin/plugin.json | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | .github/workflows/ci.yml | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | .theme-schema.json | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | Cargo.lock | 18 | Outside the authenticated package-folder mappings; possible conflict |
| kit | Cargo.toml | 10 | Outside the authenticated package-folder mappings; possible conflict |
| kit | README.md | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | README.zh-CN.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | _typos.toml | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/fps/Cargo.toml | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/fps/src/gpu/windows.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/Cargo.toml | 8 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/README.md | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/component-inventory.json | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/components/shell/controls/action.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/components/shell/controls/mod.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/components/shell/controls/support.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/components/shell/controls/text.rs | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/components/shell/data_table/mod.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/components/shell/delegate_select/mod.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/components/shell/display/clipboard.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/components/shell/lifecycle/tooltip.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/components/shell/navigation/sidebar.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/components/shell/retained_forms/mod.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/components/shell/structured/common.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/components/shell/typed_child.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/components/shell/typed_compound/mod.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/components/shell/window_effects/mod.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/engine/quickjs/dock_api.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/engine/quickjs/entity_api.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/engine/quickjs/host.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/engine/quickjs/mod.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/engine/quickjs/scheduler.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/entities.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/host/bundle.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/materialize.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/materialize/components/accordion.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/materialize/components/list.rs | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/materialize/components/pagination.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/materialize/components/resizable.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/materialize/components/virtual_list.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/materialize/text_view.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/path.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/plugin.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/process.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/root.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/runtime.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/style.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/tests/render.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/value.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/view.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/src/watch.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/tests/integration/basic_public_host.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/tests/integration/chat_host.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/tests/integration/command_host.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/tests/integration/lazy_overlay_host.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/tests/integration/navigation_host.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/tests/integration/state_release_host.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/tests/integration/story_gallery_host.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/shell/tests/types/fluent.ts | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story-web/Cargo.toml | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story-web/www/src/main.js | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/Cargo.toml | 5 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/app_menus.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/gallery.rs | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/lib.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/calendar_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/checkbox_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/clipboard_story.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/combobox_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/command_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/data_table_story.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/date_picker_story.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/description_list_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/dialog_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/diff_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/dock_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/dropdown_button_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/editor_diff_story.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/editor_story.rs | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/hover_card_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/input_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/kbd_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/label_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/layout_direction_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/live_region_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/menu_story.rs | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/mod.rs | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/pagination_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/popover_story.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/scrollbar_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/settings_story.rs | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/sheet_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/sidebar_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/slider_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/table_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/tabs_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/tag_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/textarea_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/theme_story/color_theme_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/theme_story/mapper.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/time_field_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/tree_story.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/stories/virtual_list_story.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/story/src/title_bar.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/webview/Cargo.toml | 8 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/webview/src/composition.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/webview/src/lib.rs | 6 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/webview/src/linux.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | crates/webview/src/windows.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | docs/README.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | docs/gpui-shell.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/ai_recipes/Cargo.toml | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/app_assets/Cargo.toml | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/brush/Cargo.toml | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/brush/src/main.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/dialog_overlay/Cargo.toml | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/dock/Cargo.toml | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/editor/Cargo.toml | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/editor/src/main.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/focus_trap/Cargo.toml | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/focus_trap/src/main.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/fps_monitor/Cargo.toml | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/hello_world/Cargo.toml | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/hello_world/src/main.rs | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/html/Cargo.toml | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/input/Cargo.toml | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/input/src/main.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/js_story/catalog.js | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/js_story/fixtures/verify-coverage.mjs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/js_story/stories/coverage.js | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/js_story/stories/foundations.js | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/js_story/stories/layouts.js | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/js_story/stories/registered.js | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/js_story/stories/status.js | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/large-text/Cargo.toml | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/link_tooltip/src/main.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/markdown/Cargo.toml | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/markdown/src/main.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/markdown_table/Cargo.toml | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/markdown_table/src/main.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/sidebar/Cargo.toml | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/sidebar/src/main.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/speech/Cargo.toml | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/speech/README.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/speech/src/main.rs | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/stream-markdown/Cargo.toml | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/syntect/Cargo.toml | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/system_monitor/Cargo.toml | 5 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/system_monitor/src/main.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/table_in_scrollable/Cargo.toml | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/table_in_scrollable/src/main.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/text_max_lines/Cargo.toml | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/text_max_lines/src/main.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/text_selection/Cargo.toml | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/text_selection/src/main.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/tig/Cargo.toml | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/tig/src/main.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/tooltip_top_edge/Cargo.toml | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/tooltip_top_edge/src/main.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/touch_selection/Cargo.toml | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/touch_selection/src/main.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/webview/Cargo.toml | 5 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/webview/src/main.rs | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/window_title/Cargo.toml | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | examples/window_title/src/main.rs | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | script/bump-gpui.ts | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | script/check-ai | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | skills/gpui-kit-design-guides/references/design-guides.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | skills/gpui-kit/references/coding-guides.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | skills/gpui-kit/references/usage.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/base/primitives/editor.md | 5 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/base/primitives/number-input.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/base/primitives/scrollbar.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/base/primitives/slider.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/base/primitives/textarea.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/base/text-selection.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/button.md | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/calendar.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/checkbox.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/clipboard.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/combobox.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/command.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/data-table.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/date-picker.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/diff.md | 7 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/editor.md | 12 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/input.md | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/kbd.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/label.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/list.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/menu.md | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/message-scroller.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/number-input.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/popover.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/radio.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/select.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/settings.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/sidebar.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/slider.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/speech.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/table.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/tabs.md | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/time-field.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/tooltip.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/component/tree.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/docs/accessibility.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/docs/action.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/docs/event.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/docs/faq.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/docs/getting-started.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/docs/index.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/docs/installation.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/docs/test.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/docs/text-system.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/docs/webview.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/shell/getting-started.md | 3 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/src/layouts/BaseLayout.astro | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/src/lib/analytics.ts | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/src/lib/nsmetry/README.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/src/lib/nsmetry/core.ts | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/src/lib/nsmetry/index.ts | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/base/primitives/editor.md | 5 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/base/primitives/number-input.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/base/primitives/scrollbar.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/base/primitives/textarea.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/base/text-selection.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/button.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/calendar.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/checkbox.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/clipboard.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/combobox.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/command.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/data-table.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/date-picker.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/diff.md | 6 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/editor.md | 12 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/input.md | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/kbd.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/label.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/list.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/menu.md | 4 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/message-scroller.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/notification.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/number-input.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/popover.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/radio.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/select.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/settings.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/sidebar.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/slider.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/speech.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/table.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/tabs.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/time-field.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/tooltip.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/component/tree.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/docs/accessibility.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/docs/action.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/docs/event.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/docs/faq.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/docs/getting-started.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/docs/index.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/docs/installation.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/docs/test.md | 1 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/docs/text-system.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/docs/webview.md | 2 | Outside the authenticated package-folder mappings; possible conflict |
| kit | website/zh-CN/shell/getting-started.md | 3 | Outside the authenticated package-folder mappings; possible conflict |


## Verification and recovery

- `cargo metadata --format-version 1 --locked --offline`: exit 0.
- Default aarch64 macOS normal/build graph: exit 0.
- All three upgrade-pair assertions: matched.
- 125 vendor commit trees/messages/parent chains: verified; 37 branches pushed.
- `scripts/verify-release.sh source`: exit 0.
- `scripts/check.sh`: exit 0; 1,879 passed, 0 failed, 7 ignored across seven library groups (1,463 / 11 / 86 / 7 / 40 / 272 / 0 passed).
- Overlap coverage: Fast 146 git / 146 CSV; Kit 265 git / 265 CSV. All 314 file-attribution associations cross-checked against both supported patch formats.

The owner authorized recovery from the earlier wrong-directory stop on 2 Dec 2026 (received 23:15:37 UTC). The original unresolved diff and diagnostics remain preserved; the corrected scratch merge passed its resolved-result checks. An exploratory unmatched glob was corrected by explicit-path discovery. The first overlap generator omitted plain unified patches; its internal association check caught that implementation error before any CSV was written. The parser was corrected once and its full comparison passed. The new CSVs were normalized to LF after the whitespace check caught the CSV writer’s default CRLF endings; the same whitespace check then passed. These execution/generation and formatting errors did not establish a substantive upstream/input validation failure; no check was weakened. See [the dry-run report](../R0-ANCESTRY-DRYRUN.md).
