# Verified crate map and upstream overlap

**Corrected finding.** The earlier audit identified six Kit commits whose paths inside the independent `gpui-base-examples` package had inherited the parent package identity. The owner authorized correction on 3 Dec 2026. The normalizer now uses the nearest actual package manifest for every old/new tree context. All six corrected cases pass a/b/c and appear in `outside_rustui_paths`; their historical finding table is retained below.

| Upstream commit | Release | Actual nearest package |
| --- | --- | --- |
| `f697c3133d55c64fa8a5b67926147fb3dadd276d` | v0.10.0 | gpui-base-examples |
| `69dab1accf3570bf3c0974bc32241bb031cc0b1b` | v0.11.0 | gpui-base-examples |
| `da0850fb837b0514bb6835c091846a0c62ad8cae` | v0.11.0 | gpui-base-examples |
| `e97fe438129c5e4ccab504f2e6fafd9a4e396bba` | v0.11.0 | gpui-base-examples |
| `87db56f32b63d2052ed0fa536f78765507108891` | v0.12.0 | gpui-base-examples |
| `7fa360ad951364126c9d76b4842e2765b054c19f` | v0.12.0 | gpui-base-examples |

The correction also handles the nested `gpui-base-examples-wasm` package. The complete nearest-package audit passed **411 commits (146 Fast + 265 Kit), 1,904 path contexts, 216 outside-classification evidence records, 0 errors**. No failed check or acceptance condition was waived.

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

1. Parse real `diff --git` and plain unified `---` / `+++` headers in all 187 approved patches. Decode Git quoting, strip one leading `a/` or `b/`, and exclude the 33 `/dev/null` sentinels. All 1,900 non-null patch/header pairs remain mapped.
2. Resolve current/archived RustUI roots through the verified crate map and unchanged-manifest/checksum provenance below. Strip the verified crate root and preserve the path inside the package; never infer identity by replacing underscores/hyphens or by a similar name.
3. For EVERY upstream path, find the NEAREST Cargo.toml with a `[package]` section in that exact Git tree. Workspace-only manifests are skipped. Added/modified paths use the commit tree; deleted paths and old rename/copy paths use the parent tree; new rename/copy paths use the commit tree. A nested manifest always takes precedence over its parent, whether or not that nested package is in the crate map.
4. Map a package only when the nearest directory and actual manifest identity match a content/provenance-verified upstream package root. An unverified package never inherits an enclosing verified root.
5. For any remaining package, evaluate a/b/c per inventory commit and resolved tree context. (a) Its declared package name is absent from BOTH Cargo.lock and fresh `cargo metadata --format-version 1 --locked --offline` run on main. (b) Compare EVERY blob returned by `git ls-tree -r <tree commit> -- <package dir>` against every blob in `git ls-tree -r origin/main`, at any path, including archives. A shared blob or unreadable/non-blob entry prevents a positive outside result. (c) None of the 1,900 mapped approved-header pairs is under that directory. This checks stripped raw paths, projections through verified upstream-root mappings, and conservatively any header with the same declared package identity.
6. Only a/b/c all PASS produces `outside_rustui_paths`, formatted `<declared-package>:<raw-upstream-path>`. Such paths contribute neither overlap nor possible conflict. Failed or unavailable evidence retains the raw path as a possible conflict. A path with no package manifest cannot pass these checks and remains uncertain.
7. Match verified `(published package, path inside package)` keys against approved patches and every modified/RustUI-only owned file, including metadata and shaders. Use exact sets and both rename sides. Optimization names retain their approved hunk/ticket evidence.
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


## Corrected overlap-v2

The original R-PRE-1 CSVs remain unchanged. Both overlap-v2 CSVs now include `outside_rustui_paths`. Their primary category, release and SHA remain those of R-PRE-1. Upgrade steps: A = Fast through 0.1.16 / Kit 0.10.0; B = Fast through 0.1.19 / Kit 0.11.0; C = Fast 0.1.20 / Kit 0.12.0.

| Library | git commits | CSV rows | Overlapping commits | Possible-conflict commits | Commit/patch pairs | Distinct patches |
| --- | --- | --- | --- | --- | --- | --- |
| fast | 146 | 146 | 65 | 34 | 446 | 34 |
| kit | 265 | 265 | 125 | 103 | 1302 | 113 |

Patches, owned files, optimization files and path counts are distinct sets within each step. Optimization files are normalized identities, counting vendor/owned duplicates once. A commit can contain both a known overlap and other uncertain or outside paths. Uncertain-path totals retain library identity, so equal path spellings in Fast and Kit count separately.

| Step | Commits | Overlapping commits | Patches | Owned files | Optimization files | Possible-conflict commits | Possible-conflict paths (library/path) | Outside paths |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A | 136 | 57 | 138 | 53 | 14 | 41 | 68 | 106 |
| B | 125 | 58 | 111 | 51 | 21 | 42 | 42 | 87 |
| C | 150 | 75 | 108 | 45 | 13 | 54 | 68 | 78 |


### Outside-RustUI packages — positive evidence

Main evidence snapshot: `eaf4bd71ba24b337e19fb33cb025c28b936cdbee`. Fresh metadata was collected on main. All 216 package/commit records below passed a/b/c; no classification is based solely on absence from the crate map. The following counts are unique raw paths per package across the full ranges, while context counts identify separately checked package/commit snapshots.

| Package | a: absent lock+metadata | b: no shared main blob | c: no patch header | Unique outside paths | Package/commit contexts |
| --- | --- | --- | --- | --- | --- |
| app_assets | PASS | PASS | PASS | 1 | 3 |
| dialog_overlay | PASS | PASS | PASS | 1 | 4 |
| example-brush | PASS | PASS | PASS | 2 | 4 |
| example-dock | PASS | PASS | PASS | 1 | 3 |
| example-editor | PASS | PASS | PASS | 2 | 5 |
| example-html | PASS | PASS | PASS | 1 | 3 |
| example-large-text | PASS | PASS | PASS | 1 | 3 |
| example-link-tooltip | PASS | PASS | PASS | 1 | 1 |
| example-markdown | PASS | PASS | PASS | 2 | 5 |
| example-stream-markdown | PASS | PASS | PASS | 1 | 3 |
| example-syntect | PASS | PASS | PASS | 1 | 3 |
| example-tig | PASS | PASS | PASS | 2 | 3 |
| focus_trap | PASS | PASS | PASS | 2 | 4 |
| fps_monitor | PASS | PASS | PASS | 1 | 4 |
| gpui-base-examples | PASS | PASS | PASS | 2 | 6 |
| gpui-base-examples-wasm | PASS | PASS | PASS | 2 | 6 |
| gpui-component-story | PASS | PASS | PASS | 43 | 38 |
| gpui-component-story-web | PASS | PASS | PASS | 2 | 4 |
| gpui-fps | PASS | PASS | PASS | 2 | 5 |
| gpui-kit-recipes | PASS | PASS | PASS | 1 | 3 |
| gpui-shell | PASS | PASS | PASS | 49 | 21 |
| gpui-webview | PASS | PASS | PASS | 5 | 12 |
| gpui_perf | PASS | PASS | PASS | 1 | 1 |
| hello_world | PASS | PASS | PASS | 2 | 6 |
| input | PASS | PASS | PASS | 2 | 4 |
| markdown_table | PASS | PASS | PASS | 2 | 3 |
| path | PASS | PASS | PASS | 3 | 3 |
| sidebar | PASS | PASS | PASS | 2 | 4 |
| speech | PASS | PASS | PASS | 3 | 6 |
| system_monitor | PASS | PASS | PASS | 2 | 5 |
| table_in_scrollable | PASS | PASS | PASS | 2 | 3 |
| text_max_lines | PASS | PASS | PASS | 2 | 4 |
| text_selection | PASS | PASS | PASS | 2 | 4 |
| tooltip_top_edge | PASS | PASS | PASS | 2 | 4 |
| touch_selection | PASS | PASS | PASS | 2 | 4 |
| util | PASS | PASS | PASS | 7 | 8 |
| util_macros | PASS | PASS | PASS | 2 | 1 |
| webview | PASS | PASS | PASS | 2 | 6 |
| window_title | PASS | PASS | PASS | 2 | 5 |
| zlog | PASS | PASS | PASS | 2 | 2 |


### Evidence for every package and commit

For b, file count covers the entire package directory, not only changed files; all shared-blob counts are zero. For c, every candidate directory was checked against all 1,900 mapped header pairs; every matching-header count is zero. Context is the inventory commit for new paths or the actual parent for old/deleted paths. Full native command outputs and audit records remain preserved locally; raw logs are not committed.

| Library | Inventory commit | Tree context | Nearest Cargo.toml | Declared package | a | b: files / shared | c: matching headers | Outside changed paths |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| fast | 0508f6622278e5b4b2ac613d406b0eac436d0b38 | 0508f6622278e5b4b2ac613d406b0eac436d0b38 | crates/util/Cargo.toml | util | PASS | PASS: 23 / 0 | PASS: 0 | 1 |
| fast | 19cb5d32ca341b7abc5c1bbbf19b457f006fb9df | 19cb5d32ca341b7abc5c1bbbf19b457f006fb9df | crates/path/Cargo.toml | path | PASS | PASS: 7 / 0 | PASS: 0 | 1 |
| fast | 222e2d393b0ca7afb82a798e17f6c0b72a4fa9ac | 222e2d393b0ca7afb82a798e17f6c0b72a4fa9ac | crates/util/Cargo.toml | util | PASS | PASS: 23 / 0 | PASS: 0 | 1 |
| fast | 36b741d3415c9627f8d8d7814020235db2ef8233 | 36b741d3415c9627f8d8d7814020235db2ef8233 | crates/path/Cargo.toml | path | PASS | PASS: 7 / 0 | PASS: 0 | 1 |
| fast | 3da97102aeb303061f9c2f59521d9b25bda3931d | 3da97102aeb303061f9c2f59521d9b25bda3931d | crates/util/Cargo.toml | util | PASS | PASS: 24 / 0 | PASS: 0 | 1 |
| fast | 4933861b2da127584606f67478e6dd0ab5640df2 | 4933861b2da127584606f67478e6dd0ab5640df2 | crates/gpui_perf/Cargo.toml | gpui_perf | PASS | PASS: 37 / 0 | PASS: 0 | 1 |
| fast | 98b18a1758957065f978d6dd83c1a0dfb12c9da2 | 98b18a1758957065f978d6dd83c1a0dfb12c9da2 | crates/path/Cargo.toml | path | PASS | PASS: 7 / 0 | PASS: 0 | 2 |
| fast | 98b18a1758957065f978d6dd83c1a0dfb12c9da2 | 98b18a1758957065f978d6dd83c1a0dfb12c9da2 | crates/util/Cargo.toml | util | PASS | PASS: 24 / 0 | PASS: 0 | 4 |
| fast | 98b18a1758957065f978d6dd83c1a0dfb12c9da2 | 98b18a1758957065f978d6dd83c1a0dfb12c9da2 | crates/util_macros/Cargo.toml | util_macros | PASS | PASS: 3 / 0 | PASS: 0 | 2 |
| fast | 98b18a1758957065f978d6dd83c1a0dfb12c9da2 | 98b18a1758957065f978d6dd83c1a0dfb12c9da2 | crates/zlog/Cargo.toml | zlog | PASS | PASS: 7 / 0 | PASS: 0 | 2 |
| fast | 9f27ab183959b778c169358e3bcaccd319778ab2 | 9f27ab183959b778c169358e3bcaccd319778ab2 | crates/util/Cargo.toml | util | PASS | PASS: 24 / 0 | PASS: 0 | 1 |
| fast | a40ebddec090c14c2c208d29c22bd4891d7c877b | a40ebddec090c14c2c208d29c22bd4891d7c877b | crates/zlog/Cargo.toml | zlog | PASS | PASS: 7 / 0 | PASS: 0 | 1 |
| fast | acb34c91e740a64a1bea969992389bd1c2b95dda | acb34c91e740a64a1bea969992389bd1c2b95dda | crates/util/Cargo.toml | util | PASS | PASS: 24 / 0 | PASS: 0 | 2 |
| fast | c7d8a96f6b1089e800717da7e6fd61d733a17379 | c7d8a96f6b1089e800717da7e6fd61d733a17379 | crates/util/Cargo.toml | util | PASS | PASS: 24 / 0 | PASS: 0 | 2 |
| fast | f7ba3a3e537638ee38188621276cd2fe94fc909e | f7ba3a3e537638ee38188621276cd2fe94fc909e | crates/util/Cargo.toml | util | PASS | PASS: 23 / 0 | PASS: 0 | 1 |
| kit | 0400b342e096086ae6412f0f8ee755152b44431f | 0400b342e096086ae6412f0f8ee755152b44431f | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 22 |
| kit | 0400b342e096086ae6412f0f8ee755152b44431f | 0400b342e096086ae6412f0f8ee755152b44431f | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 118 / 0 | PASS: 0 | 14 |
| kit | 0400b342e096086ae6412f0f8ee755152b44431f | 0400b342e096086ae6412f0f8ee755152b44431f | crates/webview/Cargo.toml | gpui-webview | PASS | PASS: 6 / 0 | PASS: 0 | 2 |
| kit | 0400b342e096086ae6412f0f8ee755152b44431f | 0400b342e096086ae6412f0f8ee755152b44431f | examples/brush/Cargo.toml | example-brush | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 0400b342e096086ae6412f0f8ee755152b44431f | 0400b342e096086ae6412f0f8ee755152b44431f | examples/editor/Cargo.toml | example-editor | PASS | PASS: 4 / 0 | PASS: 0 | 1 |
| kit | 0400b342e096086ae6412f0f8ee755152b44431f | 0400b342e096086ae6412f0f8ee755152b44431f | examples/markdown/Cargo.toml | example-markdown | PASS | PASS: 3 / 0 | PASS: 0 | 1 |
| kit | 0400b342e096086ae6412f0f8ee755152b44431f | 0400b342e096086ae6412f0f8ee755152b44431f | examples/system_monitor/Cargo.toml | system_monitor | PASS | PASS: 3 / 0 | PASS: 0 | 2 |
| kit | 0400b342e096086ae6412f0f8ee755152b44431f | 0400b342e096086ae6412f0f8ee755152b44431f | examples/webview/Cargo.toml | webview | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 05da4d38476cf4431a628625086639ff63f8b859 | 05da4d38476cf4431a628625086639ff63f8b859 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 1 |
| kit | 0c6eb6a50d7f6b7efa9c9e84e7fafac096de66c4 | 0c6eb6a50d7f6b7efa9c9e84e7fafac096de66c4 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 1 |
| kit | 0d9850db25e23e388153d8a0b4af48364e795f8d | 0d9850db25e23e388153d8a0b4af48364e795f8d | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 9 |
| kit | 0e6605d289df803a4ae444e45b17e55b2e57b178 | 0e6605d289df803a4ae444e45b17e55b2e57b178 | crates/webview/Cargo.toml | gpui-webview | PASS | PASS: 7 / 0 | PASS: 0 | 1 |
| kit | 146eaf025d8bb4f0f20119b4d64c4917940bd9ad | 146eaf025d8bb4f0f20119b4d64c4917940bd9ad | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 1 |
| kit | 1539e07abd38589626697f0b24e3d6bf46f5df71 | 1539e07abd38589626697f0b24e3d6bf46f5df71 | crates/webview/Cargo.toml | gpui-webview | PASS | PASS: 6 / 0 | PASS: 0 | 1 |
| kit | 15dff1398b3044d76ac88556a59b51547215d17a | 15dff1398b3044d76ac88556a59b51547215d17a | crates/fps/Cargo.toml | gpui-fps | PASS | PASS: 18 / 0 | PASS: 0 | 1 |
| kit | 15dff1398b3044d76ac88556a59b51547215d17a | 15dff1398b3044d76ac88556a59b51547215d17a | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 1 |
| kit | 1c7e9717c4a6db6b9c264ae5e121b11883e6938c | 1c7e9717c4a6db6b9c264ae5e121b11883e6938c | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 2 |
| kit | 2a6a1ba3cbf6eb2308552fd6808b709c33335801 | 2a6a1ba3cbf6eb2308552fd6808b709c33335801 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | 33ee6127160d49289ef3f6649a5d925b972e52db | 33ee6127160d49289ef3f6649a5d925b972e52db | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | examples/dialog_overlay/Cargo.toml | dialog_overlay | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | examples/focus_trap/Cargo.toml | focus_trap | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | examples/hello_world/Cargo.toml | hello_world | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | examples/input/Cargo.toml | input | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | examples/sidebar/Cargo.toml | sidebar | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | examples/speech/Cargo.toml | speech | PASS | PASS: 7 / 0 | PASS: 0 | 1 |
| kit | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | examples/system_monitor/Cargo.toml | system_monitor | PASS | PASS: 3 / 0 | PASS: 0 | 1 |
| kit | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | examples/text_max_lines/Cargo.toml | text_max_lines | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | examples/text_selection/Cargo.toml | text_selection | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | examples/tooltip_top_edge/Cargo.toml | tooltip_top_edge | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | examples/touch_selection/Cargo.toml | touch_selection | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | examples/webview/Cargo.toml | webview | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | examples/window_title/Cargo.toml | window_title | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 3724f2519634811739589858c3e2a976cd5769c6 | 3724f2519634811739589858c3e2a976cd5769c6 | examples/hello_world/Cargo.toml | hello_world | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 38db332574cc8fa7d0eafe4ffb9c1be2d96c3402 | 38db332574cc8fa7d0eafe4ffb9c1be2d96c3402 | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 1 |
| kit | 5a781a5ceb16d39b72693aced0c25f724209d39c | 5a781a5ceb16d39b72693aced0c25f724209d39c | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | 5aedca6062d9531c7be80e97c577d72cf4569004 | 5aedca6062d9531c7be80e97c577d72cf4569004 | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 2 |
| kit | 604655e142a56968191b725ed40562c733be4aa1 | 604655e142a56968191b725ed40562c733be4aa1 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 1 |
| kit | 61081a4e05e75b61517da3b86f5749afc0a5dee1 | 61081a4e05e75b61517da3b86f5749afc0a5dee1 | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 1 |
| kit | 6808964c3a5e0ef970e47b696e8a800575cb21a7 | 6808964c3a5e0ef970e47b696e8a800575cb21a7 | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 1 |
| kit | 6808964c3a5e0ef970e47b696e8a800575cb21a7 | 6808964c3a5e0ef970e47b696e8a800575cb21a7 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 5 |
| kit | 69dab1accf3570bf3c0974bc32241bb031cc0b1b | 69dab1accf3570bf3c0974bc32241bb031cc0b1b | crates/base/examples/native/Cargo.toml | gpui-base-examples | PASS | PASS: 4 / 0 | PASS: 0 | 1 |
| kit | 69dab1accf3570bf3c0974bc32241bb031cc0b1b | 69dab1accf3570bf3c0974bc32241bb031cc0b1b | crates/base/examples/wasm/Cargo.toml | gpui-base-examples-wasm | PASS | PASS: 10 / 0 | PASS: 0 | 1 |
| kit | 69dab1accf3570bf3c0974bc32241bb031cc0b1b | 69dab1accf3570bf3c0974bc32241bb031cc0b1b | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 3 |
| kit | 69dab1accf3570bf3c0974bc32241bb031cc0b1b | 69dab1accf3570bf3c0974bc32241bb031cc0b1b | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 3 |
| kit | 69dab1accf3570bf3c0974bc32241bb031cc0b1b | 69dab1accf3570bf3c0974bc32241bb031cc0b1b | examples/editor/Cargo.toml | example-editor | PASS | PASS: 4 / 0 | PASS: 0 | 2 |
| kit | 69ed44aae0175921e62846f012a39dfee1c33d72 | 69ed44aae0175921e62846f012a39dfee1c33d72 | examples/speech/Cargo.toml | speech | PASS | PASS: 7 / 0 | PASS: 0 | 2 |
| kit | 69fd60956555ce95e962f04251bc9f5767b25f83 | 69fd60956555ce95e962f04251bc9f5767b25f83 | examples/hello_world/Cargo.toml | hello_world | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 69fd60956555ce95e962f04251bc9f5767b25f83 | 69fd60956555ce95e962f04251bc9f5767b25f83 | examples/window_title/Cargo.toml | window_title | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 6e508b5e58994de79a9bf88e29565984d8a530de | 6e508b5e58994de79a9bf88e29565984d8a530de | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 1 |
| kit | 6e88eb6b05ca84dc8838c7f1db7d7ab7453944a8 | 6e88eb6b05ca84dc8838c7f1db7d7ab7453944a8 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | 6f7f4d96982c476fc0cb3491c6c4d775371554f1 | 6f7f4d96982c476fc0cb3491c6c4d775371554f1 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 1 |
| kit | 6ff80efecaa4aca989c0b5e46089ba4b7753631e | 6ff80efecaa4aca989c0b5e46089ba4b7753631e | crates/fps/Cargo.toml | gpui-fps | PASS | PASS: 18 / 0 | PASS: 0 | 1 |
| kit | 6ff80efecaa4aca989c0b5e46089ba4b7753631e | 6ff80efecaa4aca989c0b5e46089ba4b7753631e | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 1 |
| kit | 6ff80efecaa4aca989c0b5e46089ba4b7753631e | 6ff80efecaa4aca989c0b5e46089ba4b7753631e | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | 6ff80efecaa4aca989c0b5e46089ba4b7753631e | 6ff80efecaa4aca989c0b5e46089ba4b7753631e | crates/webview/Cargo.toml | gpui-webview | PASS | PASS: 7 / 0 | PASS: 0 | 1 |
| kit | 72f28383c7b96090de4a2b0de72f92fccd8b4cba | 72f28383c7b96090de4a2b0de72f92fccd8b4cba | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | 735d72e9b289bbd3560158be63518ea36b8406a1 | 735d72e9b289bbd3560158be63518ea36b8406a1 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | 73e6431081a1ff8b810013b63d39a6d9d76259e6 | 73e6431081a1ff8b810013b63d39a6d9d76259e6 | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 1 |
| kit | 73e6431081a1ff8b810013b63d39a6d9d76259e6 | 73e6431081a1ff8b810013b63d39a6d9d76259e6 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 120 / 0 | PASS: 0 | 3 |
| kit | 7f0a3505592cd1f500b129ebb9b6cbae174cc355 | 7f0a3505592cd1f500b129ebb9b6cbae174cc355 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | crates/base/examples/native/Cargo.toml | gpui-base-examples | PASS | PASS: 4 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | crates/base/examples/wasm/Cargo.toml | gpui-base-examples-wasm | PASS | PASS: 10 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | crates/fps/Cargo.toml | gpui-fps | PASS | PASS: 18 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 2 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | crates/story-web/Cargo.toml | gpui-component-story-web | PASS | PASS: 24 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | crates/webview/Cargo.toml | gpui-webview | PASS | PASS: 7 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/ai_recipes/Cargo.toml | gpui-kit-recipes | PASS | PASS: 12 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/app_assets/Cargo.toml | app_assets | PASS | PASS: 5 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/brush/Cargo.toml | example-brush | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/dialog_overlay/Cargo.toml | dialog_overlay | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/dock/Cargo.toml | example-dock | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/editor/Cargo.toml | example-editor | PASS | PASS: 4 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/focus_trap/Cargo.toml | focus_trap | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/fps_monitor/Cargo.toml | fps_monitor | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/hello_world/Cargo.toml | hello_world | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/html/Cargo.toml | example-html | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/input/Cargo.toml | input | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/large-text/Cargo.toml | example-large-text | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/markdown/Cargo.toml | example-markdown | PASS | PASS: 3 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/markdown_table/Cargo.toml | markdown_table | PASS | PASS: 3 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/sidebar/Cargo.toml | sidebar | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/speech/Cargo.toml | speech | PASS | PASS: 7 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/stream-markdown/Cargo.toml | example-stream-markdown | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/syntect/Cargo.toml | example-syntect | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/system_monitor/Cargo.toml | system_monitor | PASS | PASS: 3 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/table_in_scrollable/Cargo.toml | table_in_scrollable | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/text_max_lines/Cargo.toml | text_max_lines | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/text_selection/Cargo.toml | text_selection | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/tig/Cargo.toml | example-tig | PASS | PASS: 10 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/tooltip_top_edge/Cargo.toml | tooltip_top_edge | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/touch_selection/Cargo.toml | touch_selection | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/webview/Cargo.toml | webview | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | 7fa360ad951364126c9d76b4842e2765b054c19f | examples/window_title/Cargo.toml | window_title | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 82f1c1dc1f2970d93f1adfe10cbd772516c21ce7 | 82f1c1dc1f2970d93f1adfe10cbd772516c21ce7 | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 1 |
| kit | 82f1c1dc1f2970d93f1adfe10cbd772516c21ce7 | 82f1c1dc1f2970d93f1adfe10cbd772516c21ce7 | crates/webview/Cargo.toml | gpui-webview | PASS | PASS: 7 / 0 | PASS: 0 | 1 |
| kit | 82f1c1dc1f2970d93f1adfe10cbd772516c21ce7 | 82f1c1dc1f2970d93f1adfe10cbd772516c21ce7 | examples/webview/Cargo.toml | webview | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | 87db56f32b63d2052ed0fa536f78765507108891 | 87db56f32b63d2052ed0fa536f78765507108891 | crates/base/examples/native/Cargo.toml | gpui-base-examples | PASS | PASS: 4 / 0 | PASS: 0 | 1 |
| kit | 87db56f32b63d2052ed0fa536f78765507108891 | 87db56f32b63d2052ed0fa536f78765507108891 | crates/base/examples/wasm/Cargo.toml | gpui-base-examples-wasm | PASS | PASS: 10 / 0 | PASS: 0 | 1 |
| kit | 87db56f32b63d2052ed0fa536f78765507108891 | 87db56f32b63d2052ed0fa536f78765507108891 | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 1 |
| kit | 8e612899af9bbda0a56ce8fe62579ea03eae9d5d | 8e612899af9bbda0a56ce8fe62579ea03eae9d5d | crates/webview/Cargo.toml | gpui-webview | PASS | PASS: 6 / 0 | PASS: 0 | 2 |
| kit | 96a5a9420e7765e43565352ea999bc359f64de34 | 96a5a9420e7765e43565352ea999bc359f64de34 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | 9bcad2367f095d85b4e1f64ca4b47eec1d13e1f5 | 9bcad2367f095d85b4e1f64ca4b47eec1d13e1f5 | crates/base/examples/wasm/Cargo.toml | gpui-base-examples-wasm | PASS | PASS: 10 / 0 | PASS: 0 | 1 |
| kit | 9bcad2367f095d85b4e1f64ca4b47eec1d13e1f5 | 9bcad2367f095d85b4e1f64ca4b47eec1d13e1f5 | crates/story-web/Cargo.toml | gpui-component-story-web | PASS | PASS: 24 / 0 | PASS: 0 | 1 |
| kit | 9d70dc57d7152442855e0d4064e518d9dc238554 | 9d70dc57d7152442855e0d4064e518d9dc238554 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | a3f473e855ae8041351ed962bc5186a885c3d612 | a3f473e855ae8041351ed962bc5186a885c3d612 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 1 |
| kit | b52a45bf3d86008b9514851c02e1b02edefc8ecc | b52a45bf3d86008b9514851c02e1b02edefc8ecc | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 1 |
| kit | ba23f13ed2978cb8489668f62556eabe89878632 | ba23f13ed2978cb8489668f62556eabe89878632 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | c751b7c649a88fe3779ab46013959d26a4ed0e73 | c751b7c649a88fe3779ab46013959d26a4ed0e73 | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 2 |
| kit | c751b7c649a88fe3779ab46013959d26a4ed0e73 | c751b7c649a88fe3779ab46013959d26a4ed0e73 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | c7bdd8a243b06a0649501af4d7bfffef3d63317a | c7bdd8a243b06a0649501af4d7bfffef3d63317a | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | d05399b1242ab7de4c96841a4be2542c8dd56b65 | d05399b1242ab7de4c96841a4be2542c8dd56b65 | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 3 |
| kit | d05399b1242ab7de4c96841a4be2542c8dd56b65 | d05399b1242ab7de4c96841a4be2542c8dd56b65 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 4 |
| kit | d1781b02932b74eca2c66c0368eb1b3487484bc2 | d1781b02932b74eca2c66c0368eb1b3487484bc2 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 1 |
| kit | d699f8609352322bc3d0919d4f68830a88eead22 | d699f8609352322bc3d0919d4f68830a88eead22 | examples/markdown/Cargo.toml | example-markdown | PASS | PASS: 3 / 0 | PASS: 0 | 1 |
| kit | d758da0fc195fe9d70e372a9fb44052de3329dcb | d758da0fc195fe9d70e372a9fb44052de3329dcb | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 1 |
| kit | d7c4cdbbcda18157cfe3095a6931f9f525a5198d | d7c4cdbbcda18157cfe3095a6931f9f525a5198d | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 1 |
| kit | da0850fb837b0514bb6835c091846a0c62ad8cae | da0850fb837b0514bb6835c091846a0c62ad8cae | crates/base/examples/native/Cargo.toml | gpui-base-examples | PASS | PASS: 4 / 0 | PASS: 0 | 1 |
| kit | da0850fb837b0514bb6835c091846a0c62ad8cae | da0850fb837b0514bb6835c091846a0c62ad8cae | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 1 |
| kit | da0850fb837b0514bb6835c091846a0c62ad8cae | da0850fb837b0514bb6835c091846a0c62ad8cae | crates/webview/Cargo.toml | gpui-webview | PASS | PASS: 7 / 0 | PASS: 0 | 1 |
| kit | da0850fb837b0514bb6835c091846a0c62ad8cae | da0850fb837b0514bb6835c091846a0c62ad8cae | examples/fps_monitor/Cargo.toml | fps_monitor | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | dc765f8867554f456d7587ecb877d90b9aaa7334 | dc765f8867554f456d7587ecb877d90b9aaa7334 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | e605e22499959728c5e076fbe876fc8523e2a3cf | e605e22499959728c5e076fbe876fc8523e2a3cf | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 3 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | crates/base/examples/native/Cargo.toml | gpui-base-examples | PASS | PASS: 4 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | crates/base/examples/wasm/Cargo.toml | gpui-base-examples-wasm | PASS | PASS: 10 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | crates/fps/Cargo.toml | gpui-fps | PASS | PASS: 18 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 10 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | crates/story-web/Cargo.toml | gpui-component-story-web | PASS | PASS: 24 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | crates/webview/Cargo.toml | gpui-webview | PASS | PASS: 7 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/ai_recipes/Cargo.toml | gpui-kit-recipes | PASS | PASS: 12 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/app_assets/Cargo.toml | app_assets | PASS | PASS: 5 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/brush/Cargo.toml | example-brush | PASS | PASS: 2 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/dialog_overlay/Cargo.toml | dialog_overlay | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/dock/Cargo.toml | example-dock | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/editor/Cargo.toml | example-editor | PASS | PASS: 4 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/focus_trap/Cargo.toml | focus_trap | PASS | PASS: 2 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/fps_monitor/Cargo.toml | fps_monitor | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/hello_world/Cargo.toml | hello_world | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/html/Cargo.toml | example-html | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/input/Cargo.toml | input | PASS | PASS: 2 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/large-text/Cargo.toml | example-large-text | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/link_tooltip/Cargo.toml | example-link-tooltip | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/markdown/Cargo.toml | example-markdown | PASS | PASS: 3 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/markdown_table/Cargo.toml | markdown_table | PASS | PASS: 3 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/sidebar/Cargo.toml | sidebar | PASS | PASS: 2 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/speech/Cargo.toml | speech | PASS | PASS: 7 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/stream-markdown/Cargo.toml | example-stream-markdown | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/syntect/Cargo.toml | example-syntect | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/system_monitor/Cargo.toml | system_monitor | PASS | PASS: 3 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/table_in_scrollable/Cargo.toml | table_in_scrollable | PASS | PASS: 2 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/text_max_lines/Cargo.toml | text_max_lines | PASS | PASS: 2 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/text_selection/Cargo.toml | text_selection | PASS | PASS: 2 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/tig/Cargo.toml | example-tig | PASS | PASS: 10 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/tooltip_top_edge/Cargo.toml | tooltip_top_edge | PASS | PASS: 2 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/touch_selection/Cargo.toml | touch_selection | PASS | PASS: 2 / 0 | PASS: 0 | 2 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/webview/Cargo.toml | webview | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | examples/window_title/Cargo.toml | window_title | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | eaf5ee6c9549549f44c54b22ab5cbf1b0d22ad9a | eaf5ee6c9549549f44c54b22ab5cbf1b0d22ad9a | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | ed9756a3c1642d7cedd00d253e446a3f61b4f697 | ed9756a3c1642d7cedd00d253e446a3f61b4f697 | crates/webview/Cargo.toml | gpui-webview | PASS | PASS: 7 / 0 | PASS: 0 | 3 |
| kit | f1d1f5a6f709340fd02db8a78a7bc5d018b487be | f1d1f5a6f709340fd02db8a78a7bc5d018b487be | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 1 |
| kit | f1d90722e95ffd0bbf504f77166083b4e0af8fd4 | f1d90722e95ffd0bbf504f77166083b4e0af8fd4 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 1 |
| kit | f6806143900875290734145b8cfbe32ea2bcdb19 | f6806143900875290734145b8cfbe32ea2bcdb19 | crates/webview/Cargo.toml | gpui-webview | PASS | PASS: 7 / 0 | PASS: 0 | 2 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | crates/base/examples/native/Cargo.toml | gpui-base-examples | PASS | PASS: 4 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | crates/base/examples/wasm/Cargo.toml | gpui-base-examples-wasm | PASS | PASS: 10 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | crates/fps/Cargo.toml | gpui-fps | PASS | PASS: 18 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | crates/shell/Cargo.toml | gpui-shell | PASS | PASS: 232 / 0 | PASS: 0 | 10 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | crates/story-web/Cargo.toml | gpui-component-story-web | PASS | PASS: 24 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | crates/webview/Cargo.toml | gpui-webview | PASS | PASS: 6 / 0 | PASS: 0 | 2 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/ai_recipes/Cargo.toml | gpui-kit-recipes | PASS | PASS: 12 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/app_assets/Cargo.toml | app_assets | PASS | PASS: 5 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/brush/Cargo.toml | example-brush | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/dialog_overlay/Cargo.toml | dialog_overlay | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/dock/Cargo.toml | example-dock | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/editor/Cargo.toml | example-editor | PASS | PASS: 4 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/focus_trap/Cargo.toml | focus_trap | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/fps_monitor/Cargo.toml | fps_monitor | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/hello_world/Cargo.toml | hello_world | PASS | PASS: 2 / 0 | PASS: 0 | 2 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/html/Cargo.toml | example-html | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/input/Cargo.toml | input | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/large-text/Cargo.toml | example-large-text | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/markdown/Cargo.toml | example-markdown | PASS | PASS: 3 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/markdown_table/Cargo.toml | markdown_table | PASS | PASS: 3 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/sidebar/Cargo.toml | sidebar | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/speech/Cargo.toml | speech | PASS | PASS: 7 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/stream-markdown/Cargo.toml | example-stream-markdown | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/syntect/Cargo.toml | example-syntect | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/system_monitor/Cargo.toml | system_monitor | PASS | PASS: 3 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/table_in_scrollable/Cargo.toml | table_in_scrollable | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/text_max_lines/Cargo.toml | text_max_lines | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/text_selection/Cargo.toml | text_selection | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/tig/Cargo.toml | example-tig | PASS | PASS: 10 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/tooltip_top_edge/Cargo.toml | tooltip_top_edge | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/touch_selection/Cargo.toml | touch_selection | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/webview/Cargo.toml | webview | PASS | PASS: 2 / 0 | PASS: 0 | 1 |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | f697c3133d55c64fa8a5b67926147fb3dadd276d | examples/window_title/Cargo.toml | window_title | PASS | PASS: 2 / 0 | PASS: 0 | 2 |
| kit | f6a56119c27da0ec79cb67e292f224eb5186eb82 | f6a56119c27da0ec79cb67e292f224eb5186eb82 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 119 / 0 | PASS: 0 | 1 |
| kit | f807c1b2c49ef25ddfbe73e465e33b8a5fa5632e | f807c1b2c49ef25ddfbe73e465e33b8a5fa5632e | examples/speech/Cargo.toml | speech | PASS | PASS: 7 / 0 | PASS: 0 | 2 |
| kit | fd099511d72e60d7f5a46e965a170e30f16ae4df | fd099511d72e60d7f5a46e965a170e30f16ae4df | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |
| kit | fead71b842550042052aff7afee15917e4558612 | fead71b842550042052aff7afee15917e4558612 | crates/story/Cargo.toml | gpui-component-story | PASS | PASS: 121 / 0 | PASS: 0 | 1 |


### Paths that stayed uncertain

**131 distinct library/path pairs** remain possible conflicts. They have no nearest package section, so a/b/c is unavailable. The per-commit CSV lists every such raw path; none is silently assigned outside RustUI.

| Library | Raw path | Commits | Reason |
| --- | --- | --- | --- |
| fast | .github/workflows/ci.yml | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| fast | Cargo.lock | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| fast | Cargo.toml | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| fast | docs/architecture.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| fast | docs/scroll-layers.md | 4 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| fast | docs/upstream-sync.md | 4 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| fast | release.toml | 3 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| fast | script/prepare-release.ts | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| fast | script/release-common.ts | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| fast | script/release.test.ts | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| fast | script/upstream-allowlist | 22 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | .claude-plugin/marketplace.json | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | .claude-plugin/plugin.json | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | .github/workflows/ci.yml | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | .theme-schema.json | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | Cargo.lock | 18 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | Cargo.toml | 10 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | README.md | 3 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | README.zh-CN.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | _typos.toml | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | docs/README.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | docs/gpui-shell.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | examples/js_story/catalog.js | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | examples/js_story/fixtures/verify-coverage.mjs | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | examples/js_story/stories/coverage.js | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | examples/js_story/stories/foundations.js | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | examples/js_story/stories/layouts.js | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | examples/js_story/stories/registered.js | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | examples/js_story/stories/status.js | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | script/bump-gpui.ts | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | script/check-ai | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | skills/gpui-kit-design-guides/references/design-guides.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | skills/gpui-kit/references/coding-guides.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | skills/gpui-kit/references/usage.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/base/primitives/editor.md | 5 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/base/primitives/number-input.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/base/primitives/scrollbar.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/base/primitives/slider.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/base/primitives/textarea.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/base/text-selection.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/button.md | 3 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/calendar.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/checkbox.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/clipboard.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/combobox.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/command.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/data-table.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/date-picker.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/diff.md | 7 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/editor.md | 12 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/input.md | 4 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/kbd.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/label.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/list.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/menu.md | 4 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/message-scroller.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/number-input.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/popover.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/radio.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/select.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/settings.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/sidebar.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/slider.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/speech.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/table.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/tabs.md | 4 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/time-field.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/tooltip.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/component/tree.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/docs/accessibility.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/docs/action.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/docs/event.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/docs/faq.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/docs/getting-started.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/docs/index.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/docs/installation.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/docs/test.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/docs/text-system.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/docs/webview.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/shell/getting-started.md | 3 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/src/layouts/BaseLayout.astro | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/src/lib/analytics.ts | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/src/lib/nsmetry/README.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/src/lib/nsmetry/core.ts | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/src/lib/nsmetry/index.ts | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/base/primitives/editor.md | 5 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/base/primitives/number-input.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/base/primitives/scrollbar.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/base/primitives/textarea.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/base/text-selection.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/button.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/calendar.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/checkbox.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/clipboard.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/combobox.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/command.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/data-table.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/date-picker.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/diff.md | 6 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/editor.md | 12 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/input.md | 4 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/kbd.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/label.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/list.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/menu.md | 4 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/message-scroller.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/notification.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/number-input.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/popover.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/radio.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/select.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/settings.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/sidebar.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/slider.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/speech.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/table.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/tabs.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/time-field.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/tooltip.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/component/tree.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/docs/accessibility.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/docs/action.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/docs/event.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/docs/faq.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/docs/getting-started.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/docs/index.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/docs/installation.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/docs/test.md | 1 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/docs/text-system.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/docs/webview.md | 2 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |
| kit | website/zh-CN/shell/getting-started.md | 3 | No nearest Cargo.toml [package]; a/b/c cannot establish outside RustUI |


### Unavailable a/b/c evidence by commit

| Library | Commit | Nearest manifest / package | a / b / c | Paths |
| --- | --- | --- | --- | --- |
| fast | 0110389d0580333f085d8db6ee55ef00e9436cba | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | 057877a8d19ea4ae4a6acbe04d324c9ed29f9ee2 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | docs/upstream-sync.md<br>script/upstream-allowlist |
| fast | 184e2f3a7ace7ec7ed9812e3c68e1a9a5f02e302 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | 1b6be84be09369f0fc48b391b69f312a24f9c2f0 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | release.toml<br>script/prepare-release.ts<br>script/release.test.ts |
| fast | 1ee637aad731331413bdb0633f485b7b1629abc9 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | 2e2fba0733cad7d280044074cabdd146418dc118 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | docs/architecture.md |
| fast | 2e9c3ddc2f8361b23bc7b63646e358136cae8d6e | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | 2ecbccf201c599411317d8040458f6ccd8e6cb9a | none / none | UNKNOWN / UNKNOWN / UNKNOWN | docs/scroll-layers.md |
| fast | 30f2a94ad7c087b7977cca8ca57ed7a1241db34c | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | 31a0d8f80dd0815a4b28bbafae018e498a3770c0 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | 32c506fbefbf8e6e539769e8f4efb75d18d75807 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | 3ff63cb976ca8fb81d93d14a58a37d2d9fe17e8a | none / none | UNKNOWN / UNKNOWN / UNKNOWN | .github/workflows/ci.yml<br>Cargo.lock<br>Cargo.toml<br>docs/upstream-sync.md |
| fast | 4a2d28046dba74b47c25038532c1c54b741fdd3f | none / none | UNKNOWN / UNKNOWN / UNKNOWN | docs/upstream-sync.md |
| fast | 4a8631a2668721bae4fe9e04851715ce2bb6867d | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | 514c502bb2ec3a963e9d2370aad9b622c7c415de | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | 5437f99d3514d28b67492f4bec948e6ff7a81202 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | 6fcf64a77a0ad1f66abb58ce2cf3d6448d4548a1 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | docs/scroll-layers.md<br>docs/upstream-sync.md |
| fast | 792db9c2d118060b0c7a952c220791080ba615a8 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | 793a29d519d1a3c1d8c22f4a28f4150df6daefaa | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | 820088284e140b1083c9688d998b9593fa542785 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | 9eae2548d314a508cc3c7c03edfe90d47c73ec12 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | release.toml |
| fast | a03659f375c15c9a041cfa771c9f7327c706a25c | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | a5890d86a7f212550d45748b151f852e676ca35c | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock<br>Cargo.toml |
| fast | bbf6dead71bb5dbfd3c3592f7a3d0137d5cf81aa | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/prepare-release.ts<br>script/release.test.ts |
| fast | bf313b428e28f0bfd14aaa7bbd25c4372f4052de | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | c58d957e452ab9836340c12a5f56ed3e9a3bd57f | none / none | UNKNOWN / UNKNOWN / UNKNOWN | docs/scroll-layers.md |
| fast | c96e3e6f0d2820ced3db2964fdd4cc63a7256205 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | cd2e68ff4dd49e147325ea513b8c81c296ad9be6 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | d1d6286f88908b1d4544db69da481688ef391929 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | .github/workflows/ci.yml<br>script/upstream-allowlist |
| fast | e1ed545b0ad01053b89ac600b09fb4136c42101b | none / none | UNKNOWN / UNKNOWN / UNKNOWN | docs/scroll-layers.md |
| fast | e292a711d9b84fa3b6ffd3d52aa9e6e05d5ab6ec | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | e3b6aaed3a60cd9c74c477282039500e4f053b31 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | f786f11d1785863cb29078ce5a68b16e4779c92a | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/upstream-allowlist |
| fast | fd15f82cd04839f1fd5e00111dd0cd9c9fe6468a | none / none | UNKNOWN / UNKNOWN / UNKNOWN | release.toml<br>script/release-common.ts |
| kit | 0400b342e096086ae6412f0f8ee755152b44431f | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.toml |
| kit | 05da4d38476cf4431a628625086639ff63f8b859 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/checkbox.md<br>website/zh-CN/component/checkbox.md |
| kit | 08d37f88e9604c995c985a363f6bcf8a1c3c1a95 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/menu.md<br>website/zh-CN/component/menu.md |
| kit | 0a2a64339c1821e9914e4c19603c0e543f618f7d | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/base/primitives/editor.md<br>website/zh-CN/base/primitives/editor.md |
| kit | 11805c76ac55bcc2ece3ac377a113f70108f6a25 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock |
| kit | 1269039ab402c2801623696407f9ce033b672f42 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/button.md |
| kit | 146eaf025d8bb4f0f20119b4d64c4917940bd9ad | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/base/primitives/editor.md<br>website/component/editor.md<br>website/zh-CN/base/primitives/editor.md<br>website/zh-CN/component/editor.md |
| kit | 15dff1398b3044d76ac88556a59b51547215d17a | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock<br>Cargo.toml |
| kit | 1650d9ed0e7b48db7a91ff0bb99e3f759fba8ec0 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/button.md |
| kit | 184dd8717d4bce81e3e513f56364b956e4596374 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock |
| kit | 1b0a3756419a0a092ad74181289f1648e627f16a | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/base/primitives/slider.md<br>website/component/slider.md |
| kit | 1c59d661e04f95ffa6afa7f751675118689bec63 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/docs/getting-started.md<br>website/zh-CN/docs/getting-started.md |
| kit | 1c7e9717c4a6db6b9c264ae5e121b11883e6938c | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/base/primitives/editor.md<br>website/component/editor.md<br>website/zh-CN/base/primitives/editor.md<br>website/zh-CN/component/editor.md |
| kit | 26f923893d6297ce09b53d8b6f1eff8b1ed42920 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/editor.md<br>website/zh-CN/component/editor.md |
| kit | 2748d5c189e61ab809c606374bc800e05339c6c9 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/diff.md<br>website/zh-CN/component/diff.md |
| kit | 29815946162a745a513c8c9e4ffbf51592751890 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/base/primitives/slider.md |
| kit | 2a6a1ba3cbf6eb2308552fd6808b709c33335801 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/menu.md<br>website/zh-CN/component/menu.md |
| kit | 2ae3aee270d6aebfd07707f914a957e061fe9686 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/base/primitives/textarea.md<br>website/zh-CN/base/primitives/textarea.md |
| kit | 3184c9e56781cd3cf39cacddb8a7d857d9b4e327 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock |
| kit | 33ee6127160d49289ef3f6649a5d925b972e52db | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/popover.md<br>website/zh-CN/component/popover.md |
| kit | 35bbb8cf80e3fa05be05e7a78c90acba645e33ef | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock |
| kit | 38a54f0220024f7394dd07d7e6685688168d64e6 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/tabs.md |
| kit | 38db332574cc8fa7d0eafe4ffb9c1be2d96c3402 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | docs/gpui-shell.md |
| kit | 390a485aba2e8ab92754a23b84eecedf4155b562 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/list.md |
| kit | 3bc930a4264d9802ecb4ae13b10d0a6205e089bd | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/radio.md<br>website/zh-CN/component/radio.md |
| kit | 3c5320b7c0508c288a6be0ddddd9fb38e906f196 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/button.md<br>website/zh-CN/component/button.md |
| kit | 3e5aedb5d08bbc974ea30dc1edf1d286f46ca6b5 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/docs/text-system.md<br>website/zh-CN/docs/text-system.md |
| kit | 5111f17c9dfbc681b68c6b42556c9d55341360f1 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock |
| kit | 5170bcaff72b6367d3481eab45d917d029875ab9 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/editor.md<br>website/component/input.md<br>website/zh-CN/component/editor.md<br>website/zh-CN/component/input.md |
| kit | 553b6a22099db37adac7d7f37583975d40407c20 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/base/primitives/textarea.md<br>website/zh-CN/base/primitives/textarea.md |
| kit | 5a781a5ceb16d39b72693aced0c25f724209d39c | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/settings.md<br>website/zh-CN/component/settings.md |
| kit | 5db731f3de721dc682fe168bb545869f74274cf7 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/input.md<br>website/zh-CN/component/input.md |
| kit | 604655e142a56968191b725ed40562c733be4aa1 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/sidebar.md<br>website/zh-CN/component/sidebar.md |
| kit | 60577183573a2e9545b60689f20e1099b94d3b9a | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/list.md<br>website/zh-CN/component/list.md |
| kit | 6653d1c024b5461461143c90b005d80089cc085f | none / none | UNKNOWN / UNKNOWN / UNKNOWN | _typos.toml |
| kit | 6808964c3a5e0ef970e47b696e8a800575cb21a7 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock<br>examples/js_story/catalog.js<br>examples/js_story/stories/coverage.js<br>examples/js_story/stories/layouts.js |
| kit | 69dab1accf3570bf3c0974bc32241bb031cc0b1b | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock<br>website/component/calendar.md<br>website/component/date-picker.md<br>website/component/time-field.md<br>website/zh-CN/component/calendar.md<br>website/zh-CN/component/date-picker.md<br>website/zh-CN/component/time-field.md |
| kit | 69ed44aae0175921e62846f012a39dfee1c33d72 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/speech.md<br>website/zh-CN/component/speech.md |
| kit | 69fd60956555ce95e962f04251bc9f5767b25f83 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | README.md<br>README.zh-CN.md<br>website/docs/getting-started.md<br>website/docs/index.md<br>website/zh-CN/docs/getting-started.md<br>website/zh-CN/docs/index.md |
| kit | 6d18eece30091f9164f17129a092e94daf21a80b | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/docs/action.md<br>website/zh-CN/docs/action.md |
| kit | 6d7004f557d7da932992768f784b07ae97411fed | none / none | UNKNOWN / UNKNOWN / UNKNOWN | script/bump-gpui.ts |
| kit | 6e508b5e58994de79a9bf88e29565984d8a530de | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/label.md<br>website/docs/accessibility.md<br>website/zh-CN/component/label.md<br>website/zh-CN/docs/accessibility.md |
| kit | 6e88eb6b05ca84dc8838c7f1db7d7ab7453944a8 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/diff.md |
| kit | 6f2a223b2ac71af0e9f654a913ce33227a4ea258 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/docs/action.md<br>website/docs/event.md<br>website/zh-CN/docs/action.md<br>website/zh-CN/docs/event.md |
| kit | 6f7f4d96982c476fc0cb3491c6c4d775371554f1 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/clipboard.md<br>website/zh-CN/component/clipboard.md |
| kit | 6ff80efecaa4aca989c0b5e46089ba4b7753631e | none / none | UNKNOWN / UNKNOWN / UNKNOWN | .github/workflows/ci.yml<br>Cargo.toml<br>README.md<br>script/check-ai |
| kit | 72f28383c7b96090de4a2b0de72f92fccd8b4cba | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/settings.md<br>website/zh-CN/component/settings.md |
| kit | 735d72e9b289bbd3560158be63518ea36b8406a1 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/command.md<br>website/zh-CN/component/command.md |
| kit | 73e6431081a1ff8b810013b63d39a6d9d76259e6 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | examples/js_story/fixtures/verify-coverage.mjs<br>website/component/editor.md<br>website/zh-CN/component/editor.md |
| kit | 7ab77b5a10162068dca484e57b940f7a2e005706 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/docs/text-system.md<br>website/zh-CN/docs/text-system.md |
| kit | 7cd921d493f32ffefc8ddade4c84d781b2a58c23 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | docs/README.md<br>website/docs/faq.md<br>website/zh-CN/docs/faq.md |
| kit | 7f0a3505592cd1f500b129ebb9b6cbae174cc355 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/table.md<br>website/zh-CN/component/table.md |
| kit | 7f62f1929aa0e07bf8f17a99e50a03c0b1561f7a | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock<br>website/component/menu.md<br>website/zh-CN/component/menu.md |
| kit | 7f82f479e43d1a886bccf63bf4eaa8cdeb815ab2 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/editor.md<br>website/zh-CN/component/editor.md |
| kit | 7fa360ad951364126c9d76b4842e2765b054c19f | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock<br>Cargo.toml<br>website/shell/getting-started.md<br>website/zh-CN/shell/getting-started.md |
| kit | 82f1c1dc1f2970d93f1adfe10cbd772516c21ce7 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock<br>website/docs/webview.md<br>website/zh-CN/docs/webview.md |
| kit | 832cfdc0baef92855191dfdbbbcacd75f59d3df0 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/base/primitives/editor.md<br>website/component/editor.md<br>website/zh-CN/base/primitives/editor.md<br>website/zh-CN/component/editor.md |
| kit | 87db56f32b63d2052ed0fa536f78765507108891 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.toml |
| kit | 8d9ec375192e03edc95641004d15be61f8f55626 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/diff.md<br>website/zh-CN/component/diff.md |
| kit | 957ae8b55f1d02ea0f322951a9fa3b3f0cbbb282 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/base/primitives/number-input.md<br>website/component/number-input.md<br>website/zh-CN/base/primitives/number-input.md<br>website/zh-CN/component/number-input.md |
| kit | 96a5a9420e7765e43565352ea999bc359f64de34 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/tabs.md |
| kit | 9b65285a00aed2c9d0e6382cca0c218c0ad8f3a0 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/zh-CN/component/notification.md |
| kit | 9ef02b1f6d9aaf44e0522eeec1448609d69f1554 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | .claude-plugin/marketplace.json<br>.claude-plugin/plugin.json<br>README.md<br>README.zh-CN.md |
| kit | 9fb4b2a64eb43b4c92829a12822627078d2d1931 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/src/layouts/BaseLayout.astro<br>website/src/lib/analytics.ts<br>website/src/lib/nsmetry/README.md<br>website/src/lib/nsmetry/core.ts<br>website/src/lib/nsmetry/index.ts |
| kit | a528ab120bcdf13c75c5649993d48d5cdbb9732a | none / none | UNKNOWN / UNKNOWN / UNKNOWN | skills/gpui-kit-design-guides/references/design-guides.md<br>skills/gpui-kit/references/coding-guides.md |
| kit | a8fe64c9a48ea97963cc8029ccb3efa2482dd051 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/input.md<br>website/zh-CN/component/input.md |
| kit | a9d53719f109a8c6b89cfc9733e90e127fe3be52 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/diff.md<br>website/zh-CN/component/diff.md |
| kit | aa1af8a8acd74f364726043e90417f0412c84026 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock<br>Cargo.toml |
| kit | b285d1cbec212c585ee6bd461e7d387f75dc9b1e | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/message-scroller.md<br>website/zh-CN/component/message-scroller.md |
| kit | b63a46f85225c73d33cee8c374e692bc3c9b74b3 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock |
| kit | c391c89849fa4402ba4c5ee8d8267a354eadd838 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock<br>Cargo.toml |
| kit | c42fa127344bacfe4fd78f3071651223eeb6a7c2 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/zh-CN/component/list.md |
| kit | c751b7c649a88fe3779ab46013959d26a4ed0e73 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/slider.md<br>website/zh-CN/component/slider.md |
| kit | c9174d9d8c98642c6d19025f60d29552d859aa28 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock |
| kit | cbe84bc0727813255dfc993b6f0bde95275b1b05 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/table.md |
| kit | cd2fe14a9e4a5ee42f84d67263c684b25bfb3e76 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/docs/test.md<br>website/zh-CN/docs/test.md |
| kit | cf945af2d6491ff9bc175f3f1656a14793987db2 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/editor.md<br>website/zh-CN/component/editor.md |
| kit | d05399b1242ab7de4c96841a4be2542c8dd56b65 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | examples/js_story/catalog.js<br>examples/js_story/stories/coverage.js<br>examples/js_story/stories/foundations.js<br>examples/js_story/stories/registered.js<br>examples/js_story/stories/status.js<br>website/docs/accessibility.md<br>website/zh-CN/docs/accessibility.md |
| kit | d0ca04a6c6ea4f02b26967e565f3e88c7df35c8d | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/tabs.md<br>website/zh-CN/component/tabs.md |
| kit | d758da0fc195fe9d70e372a9fb44052de3329dcb | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/editor.md<br>website/zh-CN/component/editor.md |
| kit | d7c4cdbbcda18157cfe3095a6931f9f525a5198d | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/base/primitives/scrollbar.md<br>website/component/editor.md<br>website/zh-CN/base/primitives/scrollbar.md<br>website/zh-CN/component/editor.md |
| kit | da0850fb837b0514bb6835c091846a0c62ad8cae | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.toml<br>website/docs/installation.md<br>website/zh-CN/docs/installation.md |
| kit | dc765f8867554f456d7587ecb877d90b9aaa7334 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/kbd.md<br>website/zh-CN/component/kbd.md |
| kit | dec6aeff846a4c81b91ff704bbb38978bdfabdeb | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/diff.md<br>website/zh-CN/component/diff.md |
| kit | e06090d15d1f185a9a9f07b5edfee502c8f24a4b | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/combobox.md<br>website/component/command.md<br>website/component/select.md<br>website/zh-CN/component/combobox.md<br>website/zh-CN/component/command.md<br>website/zh-CN/component/select.md |
| kit | e31a5c4981f060e506d79e4baf495ff0ff4f06d7 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/tooltip.md<br>website/zh-CN/component/tooltip.md |
| kit | e42b4023f4471f986eab5fd053bd00166b1beae5 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/tabs.md<br>website/zh-CN/component/tabs.md |
| kit | e8992dca8ff74be459a8dc00fba65176781fdd13 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/editor.md<br>website/zh-CN/component/editor.md |
| kit | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock<br>Cargo.toml<br>website/shell/getting-started.md<br>website/zh-CN/shell/getting-started.md |
| kit | eaf5ee6c9549549f44c54b22ab5cbf1b0d22ad9a | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/menu.md<br>website/zh-CN/component/menu.md |
| kit | ed9756a3c1642d7cedd00d253e446a3f61b4f697 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock |
| kit | f1d90722e95ffd0bbf504f77166083b4e0af8fd4 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/input.md<br>website/zh-CN/component/input.md |
| kit | f5796528113e5018c9085a3e60f5a35073eb5b3e | none / none | UNKNOWN / UNKNOWN / UNKNOWN | skills/gpui-kit/references/usage.md |
| kit | f6806143900875290734145b8cfbe32ea2bcdb19 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/docs/webview.md<br>website/zh-CN/docs/webview.md |
| kit | f697c3133d55c64fa8a5b67926147fb3dadd276d | none / none | UNKNOWN / UNKNOWN / UNKNOWN | Cargo.lock<br>Cargo.toml<br>website/shell/getting-started.md<br>website/zh-CN/shell/getting-started.md |
| kit | f6a56119c27da0ec79cb67e292f224eb5186eb82 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | .theme-schema.json<br>website/component/combobox.md<br>website/zh-CN/component/combobox.md |
| kit | f807c1b2c49ef25ddfbe73e465e33b8a5fa5632e | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/speech.md<br>website/zh-CN/component/speech.md |
| kit | f8243df95b9158d9b6d842348dcfcd0481a85c2c | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/base/text-selection.md<br>website/zh-CN/base/text-selection.md |
| kit | f8993a53721439f119d492fbf3c57c0b963e33f5 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/base/primitives/editor.md<br>website/component/editor.md<br>website/zh-CN/base/primitives/editor.md<br>website/zh-CN/component/editor.md |
| kit | fa68322721579a04b3d7c96fe1c67958e19b157f | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/data-table.md<br>website/zh-CN/component/data-table.md |
| kit | fa6c72d3384b707792ac1daa37a509845c87214c | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/diff.md<br>website/zh-CN/component/diff.md |
| kit | fae0aa1efb554304973409c7c03a9896e26add98 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/diff.md<br>website/zh-CN/component/diff.md |
| kit | fead71b842550042052aff7afee15917e4558612 | none / none | UNKNOWN / UNKNOWN / UNKNOWN | website/component/tree.md<br>website/zh-CN/component/tree.md |


### Unmapped approved patch paths

| Patch | Raw path | Reason |
| --- | --- | --- |
| none | none | All 1,900 actual header pairs map; 33 absent-side sentinels excluded. |


## Validation and authorization

- Full independent nearest-package audit: **411 commits; 1,904 path contexts; 216 a/b/c records; 0 errors**. It uses native tree/manifest reads and direct per-package `git ls-tree` blob comparisons, separately from the generator.
- Coverage: Fast 146 git / 146 CSV; Kit 265 git / 265 CSV. CSV overlap, outside and uncertainty classifications are checked against the native contexts.
- The pinned source and workspace checks were rerun during this correction: both exit 0; scripts/check.sh reports 1,879 passed, 0 failed and 7 ignored across seven groups.
- The original stopped-head evidence and subsequent recovery evidence remain preserved. The owner’s 3 Dec 2026 authorization permits this correction and completion of PR #3; it waives nothing.
- No RustUI source, Cargo file, approved patch, workflow or R0 layout is changed. The prior two-merge scratch ancestry proof remains evidence only.
