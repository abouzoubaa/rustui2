# Latest dependency resolution

Main baseline `eaf4bd71ba24b337e19fb33cb025c28b936cdbee`. [Cargo sparse index](https://index.crates.io/config.json), stable non-yanked versions. No rust-version is declared for these four releases in either index or published manifest. Missing MSRV is not proof of compiler compatibility. The toolchain selects 1.100.1 while workspace.package.rust-version declares 1.98.0. Cargo resolved for the latter. Toolchain changes require an owner decision.

| Package | Newest stable | Declared MSRV |
| --- | --- | --- |
| gpui-fast | 0.1.20 | undeclared |
| gpui-kit | 0.12.0 | undeclared |
| gpui-component | 0.12.0 | undeclared |
| gpui-pre | 0.3.15 | undeclared |

Kit 0.12.0 workspace requirements:

```toml
gpui = { package = "gpui-pre", version = "=0.3.15" }
gpui-fast = { package = "gpui-fast", version = "0.1.20", features = ["windows-manifest-provided-by-host"] }
```

## Experiment

Started with main’s tracked Cargo.lock, manifests and exact requested features. In a disposable main checkout removed only the two directory-source configuration sections, removed the five owned Fast overrides, replaced the five workspace GPUI paths with exact registry requirements, updated the rustui target-specific pre-web dependency and the lab optional bench-metrics requirement. Retained the cosmic-text override. Main has no block entry under [patch.crates-io]. Ran `rustup run 1.100.1 cargo update -p gpui-pre-bench-metrics` once: the changed exact requirements force the other family changes in that targeted resolution. No global update or build. The gpui-kit facade itself is not in the workspace lock.

## GPUI families

| Package | Old identities removed | New identities added | Nearest GPUI dependency chain (old / new) |
| --- | --- | --- | --- |
| gpui-base | gpui-base 0.9.1 (path) | gpui-base 0.12.0 | gpui-base@0.9.1 / gpui-base@0.12.0 |
| gpui-component | gpui-component 0.9.1 (path) | gpui-component 0.12.0 | gpui-component@0.9.1 / gpui-component@0.12.0 |
| gpui-component-macros | gpui-component-macros 0.9.1 | gpui-component-macros 0.12.0 | gpui-component-macros@0.9.1 / gpui-component-macros@0.12.0 |
| gpui-fast | gpui-fast 0.1.14 (path) | gpui-fast 0.1.20 | gpui-fast@0.1.14 / gpui-fast@0.1.20 |
| gpui-fast-apple | gpui-fast-apple 0.1.14 (path) | gpui-fast-apple 0.1.20 | gpui-fast-apple@0.1.14 / gpui-fast-apple@0.1.20 |
| gpui-fast-linux | gpui-fast-linux 0.1.14 | gpui-fast-linux 0.1.20 | gpui-fast-linux@0.1.14 / gpui-fast-linux@0.1.20 |
| gpui-fast-macos | gpui-fast-macos 0.1.14 (path) | gpui-fast-macos 0.1.20 | gpui-fast-macos@0.1.14 / gpui-fast-macos@0.1.20 |
| gpui-fast-macros | gpui-fast-macros 0.1.14 (path) | gpui-fast-macros 0.1.20 | gpui-fast-macros@0.1.14 / gpui-fast-macros@0.1.20 |
| gpui-fast-platform | gpui-fast-platform 0.1.14 (path) | gpui-fast-platform 0.1.20 | gpui-fast-platform@0.1.14 / gpui-fast-platform@0.1.20 |
| gpui-fast-scheduler | — | gpui-fast-scheduler 0.1.20 | gpui-fast-scheduler@0.1.20 |
| gpui-fast-web | gpui-fast-web 0.1.14 | gpui-fast-web 0.1.20 | gpui-fast-web@0.1.14 / gpui-fast-web@0.1.20 |
| gpui-fast-wgpu | gpui-fast-wgpu 0.1.14 | gpui-fast-wgpu 0.1.20 | gpui-fast-wgpu@0.1.14 / gpui-fast-wgpu@0.1.20 |
| gpui-fast-windows | gpui-fast-windows 0.1.14 | gpui-fast-windows 0.1.20 | gpui-fast-windows@0.1.14 / gpui-fast-windows@0.1.20 |
| gpui-kit-assets | gpui-kit-assets 0.9.1 (path) | gpui-kit-assets 0.12.0 | gpui-kit-assets@0.9.1 / gpui-kit-assets@0.12.0 |
| gpui-pre | gpui-pre 0.3.12 (path), gpui-pre 0.3.12 | gpui-pre 0.3.15 | gpui-pre@0.3.12 / gpui-pre@0.3.12 / gpui-pre@0.3.15 |
| gpui-pre-apple | gpui-pre-apple 0.3.12 | gpui-pre-apple 0.3.15 | gpui-pre-apple@0.3.12 / gpui-pre-apple@0.3.15 |
| gpui-pre-bench-metrics | gpui-pre-bench-metrics 0.3.12 | gpui-pre-bench-metrics 0.3.15 | gpui-pre-bench-metrics@0.3.12 / gpui-pre-bench-metrics@0.3.15 |
| gpui-pre-collections | gpui-pre-collections 0.3.12 | gpui-pre-collections 0.3.15 | gpui-pre-collections@0.3.12 / gpui-pre-collections@0.3.15 |
| gpui-pre-derive-refineable | gpui-pre-derive-refineable 0.3.12 | gpui-pre-derive-refineable 0.3.15 | gpui-pre-derive-refineable@0.3.12 / gpui-pre-derive-refineable@0.3.15 |
| gpui-pre-http-client | gpui-pre-http-client 0.3.12 | gpui-pre-http-client 0.3.15 | gpui-pre-http-client@0.3.12 / gpui-pre-http-client@0.3.15 |
| gpui-pre-ios | gpui-pre-ios 0.3.12 | gpui-pre-ios 0.3.15 | gpui-pre-ios@0.3.12 / gpui-pre-ios@0.3.15 |
| gpui-pre-macros | gpui-pre-macros 0.3.12 | gpui-pre-macros 0.3.15 | gpui-pre-macros@0.3.12 / gpui-pre-macros@0.3.15 |
| gpui-pre-refineable | gpui-pre-refineable 0.3.12 | gpui-pre-refineable 0.3.15 | gpui-pre-refineable@0.3.12 / gpui-pre-refineable@0.3.15 |
| gpui-pre-scheduler | gpui-pre-scheduler 0.3.12 | gpui-pre-scheduler 0.3.15 | gpui-pre-scheduler@0.3.12 / gpui-pre-scheduler@0.3.15 |
| gpui-pre-shared-string | gpui-pre-shared-string 0.3.12 | gpui-pre-shared-string 0.3.15 | gpui-pre-shared-string@0.3.12 / gpui-pre-shared-string@0.3.15 |
| gpui-pre-sum-tree | gpui-pre-sum-tree 0.3.12 | gpui-pre-sum-tree 0.3.15 | gpui-pre-sum-tree@0.3.12 / gpui-pre-sum-tree@0.3.15 |
| gpui-pre-util | gpui-pre-util 0.3.12 | gpui-pre-util 0.3.15 | gpui-pre-util@0.3.12 / gpui-pre-util@0.3.15 |
| gpui-pre-web | gpui-pre-web 0.3.12 (path) | gpui-pre-web 0.3.15 | gpui-pre-web@0.3.12 / gpui-pre-web@0.3.15 |
| gpui-pre-wgpu | gpui-pre-wgpu 0.3.12 (path) | gpui-pre-wgpu 0.3.15 | gpui-pre-wgpu@0.3.12 / gpui-pre-wgpu@0.3.15 |
| gpui-pre-ztracing | gpui-pre-ztracing 0.3.12 | gpui-pre-ztracing 0.3.15 | gpui-pre-ztracing@0.3.12 / gpui-pre-ztracing@0.3.15 |
| gpui-pre-ztracing-macro | gpui-pre-ztracing-macro 0.3.12 | gpui-pre-ztracing-macro 0.3.15 | gpui-pre-ztracing-macro@0.3.12 / gpui-pre-ztracing-macro@0.3.15 |
## Other changed package identities

| Package | Old identities removed | New identities added | Nearest GPUI dependency chain (old / new) |
| --- | --- | --- | --- |
| accesskit | — | accesskit 0.25.2 | gpui-pre@0.3.15 → accesskit@0.25.2 |
| bit-set | bit-set 0.9.1 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → naga@29.0.4 → bit-set@0.9.1 |
| float_next_after | float_next_after 1.0.0 | — | gpui-fast@0.1.14 → lyon@1.0.19 → lyon_tessellation@1.0.22 → float_next_after@1.0.0 |
| foldhash | foldhash 0.1.5 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → wgpu-hal@29.0.4 → gpu-descriptor@0.3.2 → hashbrown@0.15.5 → foldhash@0.1.5 |
| fontdb | — | fontdb 0.24.0 | gpui-fast@0.1.20 → usvg@0.49.0 → fontdb@0.24.0 |
| fsevent-sys | fsevent-sys 4.1.0 | — | gpui-component@0.9.1 → notify@8.2.0 → fsevent-sys@4.1.0 |
| gif | gif 0.13.3 | — | gpui-component@0.9.1 → resvg@0.45.1 → gif@0.13.3 |
| gpu-descriptor | gpu-descriptor 0.3.2 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → wgpu-hal@29.0.4 → gpu-descriptor@0.3.2 |
| gpu-descriptor-types | gpu-descriptor-types 0.2.0 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → wgpu-hal@29.0.4 → gpu-descriptor@0.3.2 → gpu-descriptor-types@0.2.0 |
| harfrust | — | harfrust 0.12.0 | gpui-fast@0.1.20 → usvg@0.49.0 → harfrust@0.12.0 |
| hashbrown | hashbrown 0.15.5 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → wgpu-hal@29.0.4 → gpu-descriptor@0.3.2 → hashbrown@0.15.5 |
| hexf-parse | hexf-parse 0.2.1 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → naga@29.0.4 → hexf-parse@0.2.1 |
| imagesize | imagesize 0.13.0, imagesize 0.14.0 | imagesize 0.15.0 | gpui-component@0.9.1 → resvg@0.45.1 → usvg@0.45.1 → imagesize@0.13.0 / gpui-fast@0.1.14 → usvg@0.46.0 → imagesize@0.14.0 / gpui-fast@0.1.20 → usvg@0.49.0 → imagesize@0.15.0 |
| jiff | — | jiff 1.1.0 | gpui-base@0.12.0 → jiff@1.1.0 |
| jiff-core | — | jiff-core 1.1.0 | gpui-base@0.12.0 → jiff@1.1.0 → jiff-core@1.1.0 |
| jiff-static | — | jiff-static 1.1.0 | gpui-base@0.12.0 → jiff@1.1.0 → jiff-static@1.1.0 |
| jiff-tzdb | — | jiff-tzdb 1.0.0 | gpui-base@0.12.0 → jiff@1.1.0 → jiff-tzdb-platform@1.0.0 → jiff-tzdb@1.0.0 |
| jiff-tzdb-platform | — | jiff-tzdb-platform 1.0.0 | gpui-base@0.12.0 → jiff@1.1.0 → jiff-tzdb-platform@1.0.0 |
| kurbo | kurbo 0.11.3 | — | gpui-component@0.9.1 → resvg@0.45.1 → svgtypes@0.15.3 → kurbo@0.11.3 |
| lyon | lyon 1.0.19 | — | gpui-fast@0.1.14 → lyon@1.0.19 |
| lyon_algorithms | lyon_algorithms 1.0.21 | — | gpui-fast@0.1.14 → lyon@1.0.19 → lyon_algorithms@1.0.21 |
| lyon_tessellation | lyon_tessellation 1.0.22 | — | gpui-fast@0.1.14 → lyon@1.0.19 → lyon_tessellation@1.0.22 |
| naga | naga 29.0.4 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → naga@29.0.4 |
| notify | notify 8.2.0 | notify 9.0.0 | gpui-component@0.9.1 → notify@8.2.0 / gpui-component@0.12.0 → notify@9.0.0 |
| notify-types | notify-types 2.1.0 | notify-types 2.3.1 | gpui-component@0.9.1 → notify@8.2.0 → notify-types@2.1.0 / gpui-component@0.12.0 → notify@9.0.0 → notify-types@2.3.1 |
| objc2-core-services | — | objc2-core-services 0.3.2 | gpui-component@0.12.0 → notify@9.0.0 → objc2-core-services@0.3.2 |
| png | png 0.17.16 | — | gpui-component@0.9.1 → resvg@0.45.1 → tiny-skia@0.11.4 → png@0.17.16 |
| resvg | resvg 0.45.1, resvg 0.46.0 | resvg 0.49.0 | gpui-component@0.9.1 → resvg@0.45.1 / gpui-fast@0.1.14 → resvg@0.46.0 / gpui-component@0.12.0 → resvg@0.49.0 |
| rustybuzz | rustybuzz 0.20.1 | — | gpui-fast@0.1.14 → usvg@0.46.0 → rustybuzz@0.20.1 |
| svgtypes | svgtypes 0.15.3 | — | gpui-component@0.9.1 → resvg@0.45.1 → svgtypes@0.15.3 |
| tiny-skia | tiny-skia 0.11.4 | tiny-skia 0.12.0 | gpui-component@0.9.1 → resvg@0.45.1 → tiny-skia@0.11.4 / gpui-component@0.12.0 → resvg@0.49.0 → tiny-skia@0.12.0 |
| tiny-skia-path | tiny-skia-path 0.11.4 | tiny-skia-path 0.12.0 | gpui-fast@0.1.14 → usvg@0.46.0 → tiny-skia-path@0.11.4 / gpui-fast@0.1.20 → tiny-skia-path@0.12.0 |
| tree-sitter | tree-sitter 0.27.1 | tree-sitter 0.26.13 | gpui-component@0.9.1 → tree-sitter@0.27.1 / gpui-component@0.12.0 → tree-sitter@0.26.13 |
| unicode-bidi-mirroring | unicode-bidi-mirroring 0.4.0 | — | gpui-fast@0.1.14 → usvg@0.46.0 → rustybuzz@0.20.1 → unicode-bidi-mirroring@0.4.0 |
| unicode-ccc | unicode-ccc 0.4.0 | — | gpui-fast@0.1.14 → usvg@0.46.0 → rustybuzz@0.20.1 → unicode-ccc@0.4.0 |
| usvg | usvg 0.45.1, usvg 0.46.0 | usvg 0.49.0 | gpui-component@0.9.1 → resvg@0.45.1 → usvg@0.45.1 / gpui-fast@0.1.14 → usvg@0.46.0 / gpui-fast@0.1.20 → usvg@0.49.0 |
| wgpu | wgpu 29.0.4 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 |
| wgpu-core | wgpu-core 29.0.4 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → wgpu-core@29.0.4 |
| wgpu-core-deps-apple | wgpu-core-deps-apple 29.0.4 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → wgpu-core@29.0.4 → wgpu-core-deps-apple@29.0.4 |
| wgpu-core-deps-emscripten | wgpu-core-deps-emscripten 29.0.4 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → wgpu-core@29.0.4 → wgpu-core-deps-emscripten@29.0.4 |
| wgpu-core-deps-wasm | wgpu-core-deps-wasm 29.0.4 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → wgpu-core@29.0.4 → wgpu-core-deps-wasm@29.0.4 |
| wgpu-core-deps-windows-linux-android | wgpu-core-deps-windows-linux-android 29.0.4 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → wgpu-core@29.0.4 → wgpu-core-deps-windows-linux-android@29.0.4 |
| wgpu-hal | wgpu-hal 29.0.4 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → wgpu-hal@29.0.4 |
| wgpu-naga-bridge | wgpu-naga-bridge 29.0.4 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → wgpu-core@29.0.4 → wgpu-naga-bridge@29.0.4 |
| wgpu-types | wgpu-types 29.0.4 | — | gpui-pre-wgpu@0.3.12 → wgpu@29.0.4 → wgpu-types@29.0.4 |
| windows | windows 0.58.0 | — | gpui-base@0.9.1 → windows@0.58.0 |
| windows-core | windows-core 0.58.0 | — | gpui-base@0.9.1 → windows@0.58.0 → windows-core@0.58.0 |
| windows-implement | windows-implement 0.58.0 | — | gpui-base@0.9.1 → windows@0.58.0 → windows-core@0.58.0 → windows-implement@0.58.0 |
| windows-interface | windows-interface 0.58.0 | — | gpui-base@0.9.1 → windows@0.58.0 → windows-core@0.58.0 → windows-interface@0.58.0 |
| windows-result | windows-result 0.2.0 | — | gpui-base@0.9.1 → windows@0.58.0 → windows-core@0.58.0 → windows-result@0.2.0 |
| windows-strings | windows-strings 0.1.0 | — | gpui-base@0.9.1 → windows@0.58.0 → windows-core@0.58.0 → windows-strings@0.1.0 |
| windows-sys | windows-sys 0.60.2 | — | gpui-component@0.9.1 → notify@8.2.0 → windows-sys@0.60.2 |
| xxhash-rust | — | xxhash-rust 0.8.21 | gpui-component@0.12.0 → notify@9.0.0 → xxhash-rust@0.8.21 |
| zune-core | zune-core 0.4.12 | — | gpui-component@0.9.1 → resvg@0.45.1 → zune-jpeg@0.4.21 → zune-core@0.4.12 |
| zune-jpeg | zune-jpeg 0.4.21 | — | gpui-component@0.9.1 → resvg@0.45.1 → zune-jpeg@0.4.21 |

## Edges in unchanged package identities

Cargo also rewrites dependency strings when version/source qualifiers become ambiguous or redundant. The table distinguishes those from actual edge changes. Versions on both sides are resolved, including platform-only dependencies.

| Consumer | Dependency edge change |
| --- | --- |
| accesskit_consumer 0.38.0 | Lockfile disambiguation only (identical resolved edges) |
| accesskit_macos 0.26.3 | Lockfile disambiguation only (identical resolved edges) |
| accesskit_windows 0.34.0 | Lockfile disambiguation only (identical resolved edges) |
| cosmic-text 0.19.0 (path) | Lockfile disambiguation only (identical resolved edges) |
| errno 0.3.14 | windows-sys 0.52.0 → windows-sys 0.61.2 |
| gpu-allocator 0.28.0 | windows 0.58.0 → windows 0.62.2 |
| hashbrown 0.16.1 | Lockfile disambiguation only (identical resolved edges) |
| hashbrown 0.17.1 | Lockfile disambiguation only (identical resolved edges) |
| iana-time-zone 0.1.65 | windows-core 0.58.0 → windows-core 0.62.2 |
| image 0.25.10 | Lockfile disambiguation only (identical resolved edges) |
| quinn-udp 0.5.16 | windows-sys 0.52.0 → windows-sys 0.61.2 |
| rust-i18n-support 4.2.4 | Lockfile disambiguation only (identical resolved edges) |
| rustix 1.1.5 | windows-sys 0.52.0 → windows-sys 0.61.2 |
| serde_json 1.0.154 | Lockfile disambiguation only (identical resolved edges) |
| socket2 0.6.5 | windows-sys 0.60.2 → windows-sys 0.61.2 |
| svgtypes 0.16.1 | Lockfile disambiguation only (identical resolved edges) |
| tempfile 3.27.0 | windows-sys 0.52.0 → windows-sys 0.61.2 |
| tiff 0.11.3 | Lockfile disambiguation only (identical resolved edges) |
| uds_windows 1.2.1 | windows-sys 0.60.2 → windows-sys 0.61.2 |
| wgpu 30.0.1 | Lockfile disambiguation only (identical resolved edges) |
| wgpu-core 30.0.2 | Lockfile disambiguation only (identical resolved edges) |
| wgpu-core-deps-apple 30.0.2 | Lockfile disambiguation only (identical resolved edges) |
| wgpu-core-deps-emscripten 30.0.2 | Lockfile disambiguation only (identical resolved edges) |
| wgpu-core-deps-wasm 30.0.2 | Lockfile disambiguation only (identical resolved edges) |
| wgpu-core-deps-windows-linux-android 30.0.2 | Lockfile disambiguation only (identical resolved edges) |
| wgpu-hal 30.0.2 | Lockfile disambiguation only (identical resolved edges) |
| wgpu-naga-bridge 30.0.2 | Lockfile disambiguation only (identical resolved edges) |
| winapi-util 0.1.11 | windows-sys 0.48.0 → windows-sys 0.61.2 |
| winreg 0.56.0 | windows-sys 0.60.2 → windows-sys 0.61.2 |
| zune-jpeg 0.5.15 | Lockfile disambiguation only (identical resolved edges) |

For unchanged Windows consumers Cargo coalesces compatible windows/windows-core/windows-sys edges onto a locked newer version during resolution. This is a resolver selection, not a new direct GPUI requirement. The older windows 0.58 and windows-sys 0.60 branches disappear. Other old Windows bindings can remain for dependencies with narrower bounds. The targeted command preserved the consumer versions. Dependency identity changes and rewritten edges above exhaust the native lock diff.

## Target graphs

Default members and default features, before and after. Commands: `cargo tree --locked --target <triple> -e normal -e features --prefix none --format "{p}|{f}"`. Package/feature presence is resolution evidence, not a platform build. Tables list all changed identities or activated feature sets; a dash denotes absence.

### aarch64-apple-darwin

424 → 425 distinct package/version pairs. Added 42, removed 41.

| Package | v0.6.0 features | Latest features |
| --- | --- | --- |
| accesskit@0.25.2 | — | enumn |
| base64@0.22.1 | alloc, default, std | — |
| bytemuck@1.25.2 | aarch64_simd, extern_crate_alloc, wasm_simd | aarch64_simd, bytemuck_derive, derive, extern_crate_alloc, min_const_generics, wasm_simd |
| bytemuck_derive@1.12.1 | — | (none) |
| float_next_after@1.0.0 | (none) | — |
| font-types@0.12.7 | — | bytemuck, std |
| fontdb@0.23.0 | fontconfig, fontconfig-parser, fs, memmap, memmap2, std | — |
| fontdb@0.24.0 | — | fontconfig, fontconfig-parser, fs, memmap, memmap2, std |
| fsevent-sys@4.1.0 | (none) | — |
| gpui-base@0.12.0 | — | gpui-fast |
| gpui-base@0.9.1 | gpui-fast | — |
| gpui-component-macros@0.12.0 | — | (none) |
| gpui-component-macros@0.9.1 | (none) | — |
| gpui-component@0.12.0 | — | gpui-fast, tree-sitter, tree-sitter-rust |
| gpui-component@0.9.1 | gpui-fast, tree-sitter, tree-sitter-rust | — |
| gpui-fast-apple@0.1.14 | default, font-kit, runtime_shaders | — |
| gpui-fast-apple@0.1.20 | — | default, font-kit, runtime_shaders |
| gpui-fast-macos@0.1.14 | font-kit, runtime_shaders | — |
| gpui-fast-macos@0.1.20 | — | font-kit, runtime_shaders |
| gpui-fast-macros@0.1.14 | (none) | — |
| gpui-fast-macros@0.1.20 | — | (none) |
| gpui-fast-platform@0.1.14 | default, font-kit, multithreaded, runtime_shaders | — |
| gpui-fast-platform@0.1.20 | — | default, font-kit, multithreaded, runtime_shaders |
| gpui-fast-scheduler@0.1.20 | — | (none) |
| gpui-fast@0.1.14 | default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11 | — |
| gpui-fast@0.1.20 | — | default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11 |
| gpui-kit-assets@0.12.0 | — | default, gpui-fast, gpui-pre |
| gpui-kit-assets@0.9.1 | gpui-fast | — |
| gpui-pre-collections@0.3.12 | (none) | — |
| gpui-pre-collections@0.3.15 | — | (none) |
| gpui-pre-derive-refineable@0.3.12 | (none) | — |
| gpui-pre-derive-refineable@0.3.15 | — | (none) |
| gpui-pre-http-client@0.3.12 | (none) | — |
| gpui-pre-http-client@0.3.15 | — | (none) |
| gpui-pre-macros@0.3.12 | (none) | — |
| gpui-pre-macros@0.3.15 | — | (none) |
| gpui-pre-refineable@0.3.12 | (none) | — |
| gpui-pre-refineable@0.3.15 | — | (none) |
| gpui-pre-scheduler@0.3.12 | (none) | — |
| gpui-pre-scheduler@0.3.15 | — | (none) |
| gpui-pre-shared-string@0.3.12 | (none) | — |
| gpui-pre-shared-string@0.3.15 | — | (none) |
| gpui-pre-sum-tree@0.3.12 | (none) | — |
| gpui-pre-sum-tree@0.3.15 | — | (none) |
| gpui-pre-util@0.3.12 | (none) | — |
| gpui-pre-util@0.3.15 | — | (none) |
| gpui-pre-ztracing-macro@0.3.12 | (none) | — |
| gpui-pre-ztracing-macro@0.3.15 | — | (none) |
| gpui-pre-ztracing@0.3.12 | (none) | — |
| gpui-pre-ztracing@0.3.15 | — | (none) |
| gpui-pre@0.3.15 | — | default, font-kit, wayland, windows-manifest, x11 |
| harfrust@0.12.0 | — | default, std |
| imagesize@0.14.0 | aesprite, bmp, dds, default, exr, farbfeld, gif, hdr, heif, ico, ilbm, jpeg, jxl, ktx2, mod, png, pnm, psd, qoi, tga, tiff, vtf, webp | — |
| imagesize@0.15.0 | — | aesprite, astc, atc, bmp, dds, default, eac, etc2, exr, farbfeld, gif, hdr, heif, ico, ilbm, jpeg, jxl, ktx2, mod, png, pnm, psd, pvrtc, qoi, tga, tiff, vtf, webp |
| itertools@0.13.0 | default, use_alloc, use_std | — |
| jiff-core@1.1.0 | — | alloc, std, tz-fat |
| jiff@1.1.0 | — | alloc, default, perf-inline, std, tz-fat, tz-system, tzdb-bundle-platform, tzdb-concatenated, tzdb-zoneinfo |
| lyon@1.0.19 | (none) | — |
| lyon_algorithms@1.0.21 | default, std | — |
| lyon_path@1.0.19 | std | default, std |
| lyon_tessellation@1.0.22 | default, std | — |
| notify-types@2.1.0 | (none) | — |
| notify-types@2.3.1 | — | (none) |
| notify@8.2.0 | default, fsevent-sys, macos_fsevent | — |
| notify@9.0.0 | — | default, macos_fsevent, objc2-core-foundation, objc2-core-services |
| objc2-core-foundation@0.3.2 | CFArray, CFAttributedString, CFBase, CFCGTypes, CFCalendar, CFCharacterSet, CFData, CFDate, CFDictionary, CFError, CFFileSecurity, CFLocale, CFMachPort, CFMessagePort, CFNumber, CFRunLoop, CFSet, CFStream, CFString, CFURL, alloc, bitflags, objc2, std | CFArray, CFAttributedString, CFBase, CFCGTypes, CFCalendar, CFCharacterSet, CFData, CFDate, CFDictionary, CFError, CFFileSecurity, CFLocale, CFMachPort, CFMessagePort, CFNumber, CFRunLoop, CFSet, CFStream, CFString, CFURL, CFUUID, alloc, bitflags, objc2, std |
| objc2-core-services@0.3.2 | — | FSEvents, alloc, libc, std |
| objc2-metal@0.3.2 | MTLAllocation, MTLBlitCommandEncoder, MTLBuffer, MTLCommandBuffer, MTLCommandEncoder, MTLCommandQueue, MTLDevice, MTLDrawable, MTLGPUAddress, MTLLibrary, MTLPixelFormat, MTLRenderCommandEncoder, MTLRenderPass, MTLRenderPipeline, MTLResidencySet, MTLResource, MTLTexture, MTLTypes, alloc, bitflags, block2, dispatch2, std | MTLAllocation, MTLBlitCommandEncoder, MTLBuffer, MTLCommandBuffer, MTLCommandEncoder, MTLCommandQueue, MTLDepthStencil, MTLDevice, MTLDrawable, MTLGPUAddress, MTLLibrary, MTLPixelFormat, MTLRenderCommandEncoder, MTLRenderPass, MTLRenderPipeline, MTLResidencySet, MTLResource, MTLTexture, MTLTypes, alloc, bitflags, block2, dispatch2, std |
| png@0.17.16 | (none) | — |
| read-fonts@0.41.0 | — | experimental_font_api, std |
| resvg@0.46.0 | gif, image-webp, memmap-fonts, raster-images, system-fonts, text | — |
| resvg@0.49.0 | — | gif, image-webp, memmap-fonts, raster-images, system-fonts, text |
| rustybuzz@0.20.1 | default, std | — |
| skrifa@0.44.0 | — | std |
| sys-locale@0.3.2 | — | (none) |
| tiny-skia-path@0.11.4 | default, std | — |
| tiny-skia-path@0.12.0 | — | default, std |
| tiny-skia@0.11.4 | default, png, png-format, simd, std | — |
| tiny-skia@0.12.0 | — | default, png-format, simd, std |
| tree-sitter@0.26.13 | — | default, std |
| tree-sitter@0.27.1 | default, std | — |
| ttf-parser@0.25.1 | apple-layout, core_maths, default, glyph-names, no-std-float, opentype-layout, std, variable-fonts | apple-layout, default, glyph-names, opentype-layout, std, variable-fonts |
| unicode-bidi-mirroring@0.4.0 | (none) | — |
| unicode-ccc@0.4.0 | (none) | — |
| unicode-properties@0.1.3 | general-category | — |
| usvg@0.46.0 | fontdb, memmap-fonts, rustybuzz, system-fonts, text, unicode-bidi, unicode-script, unicode-vo | — |
| usvg@0.49.0 | — | base64, flate2, fontdb, harfrust, memmap-fonts, skrifa, svgz, system-fonts, text, unicode-bidi, unicode-script, unicode-vo, writer, xmlwriter |
| xxhash-rust@0.8.21 | — | xxh3 |

### wasm32-unknown-unknown

406 → 388 distinct package/version pairs. Added 39, removed 57.

| Package | v0.6.0 features | Latest features |
| --- | --- | --- |
| accesskit@0.25.2 | — | enumn |
| bit-set@0.9.1 | (none) | — |
| ctor@1.0.13 | default, priority, proc_macro, std | — |
| float_next_after@1.0.0 | (none) | — |
| fontdb@0.24.0 | — | fontconfig, fontconfig-parser, fs, memmap, memmap2, std |
| gpui-base@0.12.0 | — | gpui-fast |
| gpui-base@0.9.1 | gpui-fast | — |
| gpui-component-macros@0.12.0 | — | (none) |
| gpui-component-macros@0.9.1 | (none) | — |
| gpui-component@0.12.0 | — | gpui-fast, tree-sitter, tree-sitter-rust |
| gpui-component@0.9.1 | gpui-fast, tree-sitter, tree-sitter-rust | — |
| gpui-fast-macros@0.1.14 | (none) | — |
| gpui-fast-macros@0.1.20 | — | (none) |
| gpui-fast-platform@0.1.14 | default, font-kit, multithreaded, runtime_shaders | — |
| gpui-fast-platform@0.1.20 | — | default, font-kit, multithreaded, runtime_shaders |
| gpui-fast-scheduler@0.1.20 | — | wasm-threads |
| gpui-fast-web@0.1.14 | multithreaded | — |
| gpui-fast-web@0.1.20 | — | multithreaded |
| gpui-fast-wgpu@0.1.14 | default | — |
| gpui-fast-wgpu@0.1.20 | — | default |
| gpui-fast@0.1.14 | default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11 | — |
| gpui-fast@0.1.20 | — | default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11 |
| gpui-kit-assets@0.12.0 | — | default, gpui-fast, gpui-pre |
| gpui-kit-assets@0.9.1 | gpui-fast | — |
| gpui-pre-collections@0.3.12 | (none) | — |
| gpui-pre-collections@0.3.15 | — | (none) |
| gpui-pre-derive-refineable@0.3.12 | (none) | — |
| gpui-pre-derive-refineable@0.3.15 | — | (none) |
| gpui-pre-http-client@0.3.12 | (none) | — |
| gpui-pre-http-client@0.3.15 | — | (none) |
| gpui-pre-macros@0.3.12 | (none) | — |
| gpui-pre-macros@0.3.15 | — | (none) |
| gpui-pre-refineable@0.3.12 | (none) | — |
| gpui-pre-refineable@0.3.15 | — | (none) |
| gpui-pre-scheduler@0.3.12 | wasm-threads | — |
| gpui-pre-scheduler@0.3.15 | — | (none) |
| gpui-pre-shared-string@0.3.12 | (none) | — |
| gpui-pre-shared-string@0.3.15 | — | (none) |
| gpui-pre-sum-tree@0.3.12 | (none) | — |
| gpui-pre-sum-tree@0.3.15 | — | (none) |
| gpui-pre-util@0.3.12 | (none) | — |
| gpui-pre-util@0.3.15 | — | (none) |
| gpui-pre-web@0.3.12 | (none) | — |
| gpui-pre-web@0.3.15 | — | (none) |
| gpui-pre-wgpu@0.3.12 | default | — |
| gpui-pre-wgpu@0.3.15 | — | default |
| gpui-pre-ztracing-macro@0.3.12 | (none) | — |
| gpui-pre-ztracing-macro@0.3.15 | — | (none) |
| gpui-pre-ztracing@0.3.12 | (none) | — |
| gpui-pre-ztracing@0.3.15 | — | (none) |
| gpui-pre@0.3.12 | (none) | — |
| gpui-pre@0.3.15 | — | default, font-kit, wayland, windows-manifest, x11 |
| harfrust@0.12.0 | — | default, std |
| hashbrown@0.16.1 | default-hasher, inline-more | — |
| hexf-parse@0.2.1 | (none) | — |
| imagesize@0.14.0 | aesprite, bmp, dds, default, exr, farbfeld, gif, hdr, heif, ico, ilbm, jpeg, jxl, ktx2, mod, png, pnm, psd, qoi, tga, tiff, vtf, webp | — |
| imagesize@0.15.0 | — | aesprite, astc, atc, bmp, dds, default, eac, etc2, exr, farbfeld, gif, hdr, heif, ico, ilbm, jpeg, jxl, ktx2, mod, png, pnm, psd, pvrtc, qoi, tga, tiff, vtf, webp |
| itertools@0.13.0 | default, use_alloc, use_std | — |
| jiff-core@1.1.0 | — | alloc, std, tz-fat |
| jiff-tzdb-platform@1.0.0 | — | (none) |
| jiff-tzdb@1.0.0 | — | (none) |
| jiff@1.1.0 | — | alloc, default, js, perf-inline, std, tz-fat, tz-system, tzdb-bundle-platform, tzdb-concatenated, tzdb-zoneinfo |
| link-section@0.19.3 | (none) | — |
| linktime-proc-macro@0.2.3 | ctor, default | — |
| lyon@1.0.19 | (none) | — |
| lyon_algorithms@1.0.21 | default, std | — |
| lyon_path@1.0.19 | std | default, std |
| lyon_tessellation@1.0.22 | default, std | — |
| naga@29.0.4 | default, glsl-out, wgsl-in | — |
| notify-types@2.1.0 | (none) | — |
| notify-types@2.3.1 | — | (none) |
| notify@8.2.0 | default, fsevent-sys, macos_fsevent | — |
| notify@9.0.0 | — | default, macos_fsevent, objc2-core-foundation, objc2-core-services |
| png@0.17.16 | (none) | — |
| read-fonts@0.41.0 | std | experimental_font_api, std |
| resvg@0.46.0 | gif, image-webp, memmap-fonts, raster-images, system-fonts, text | — |
| resvg@0.49.0 | — | gif, image-webp, memmap-fonts, raster-images, system-fonts, text |
| rustybuzz@0.20.1 | default, std | — |
| streaming-iterator@0.1.9 | (none) | — |
| tiny-skia-path@0.11.4 | default, std | — |
| tiny-skia-path@0.12.0 | — | default, std |
| tiny-skia@0.11.4 | default, png, png-format, simd, std | — |
| tiny-skia@0.12.0 | — | default, png-format, simd, std |
| tree-sitter-json@0.24.8 | (none) | — |
| tree-sitter-language@0.1.9 | (none) | — |
| tree-sitter-rust@0.24.0 | (none) | — |
| tree-sitter@0.27.1 | default, std | — |
| unicode-bidi-mirroring@0.4.0 | (none) | — |
| unicode-ccc@0.4.0 | (none) | — |
| usvg@0.46.0 | fontdb, memmap-fonts, rustybuzz, system-fonts, text, unicode-bidi, unicode-script, unicode-vo | — |
| usvg@0.49.0 | — | base64, flate2, fontdb, harfrust, memmap-fonts, skrifa, svgz, system-fonts, text, unicode-bidi, unicode-script, unicode-vo, writer, xmlwriter |
| wgpu-core-deps-wasm@29.0.4 | webgl | — |
| wgpu-core@29.0.4 | default, dx12, gles, metal, std, vulkan, webgl, wgpu-core-deps-wasm, wgsl | — |
| wgpu-hal@29.0.4 | gles | — |
| wgpu-naga-bridge@29.0.4 | (none) | — |
| wgpu-types@29.0.4 | std, web | — |
| wgpu@29.0.4 | default, dx12, gles, metal, parking_lot, std, vulkan, web, webgl, webgpu, wgpu-core, wgsl | — |
| xxhash-rust@0.8.21 | — | xxh3 |

### x86_64-pc-windows-msvc

419 → 398 distinct package/version pairs. Added 42, removed 63.

| Package | v0.6.0 features | Latest features |
| --- | --- | --- |
| accesskit@0.25.2 | — | enumn |
| base64@0.22.1 | alloc, default, std | — |
| bytemuck@1.25.2 | aarch64_simd, extern_crate_alloc, wasm_simd | aarch64_simd, bytemuck_derive, derive, extern_crate_alloc, min_const_generics, wasm_simd |
| bytemuck_derive@1.12.1 | — | (none) |
| float_next_after@1.0.0 | (none) | — |
| font-types@0.12.7 | — | bytemuck, std |
| fontdb@0.23.0 | fontconfig, fontconfig-parser, fs, memmap, memmap2, std | — |
| fontdb@0.24.0 | — | fontconfig, fontconfig-parser, fs, memmap, memmap2, std |
| gif@0.13.3 | color_quant, default, raii_no_panic, std | — |
| gpui-base@0.12.0 | — | gpui-fast |
| gpui-base@0.9.1 | gpui-fast | — |
| gpui-component-macros@0.12.0 | — | (none) |
| gpui-component-macros@0.9.1 | (none) | — |
| gpui-component@0.12.0 | — | gpui-fast, tree-sitter, tree-sitter-rust |
| gpui-component@0.9.1 | gpui-fast, tree-sitter, tree-sitter-rust | — |
| gpui-fast-macros@0.1.14 | (none) | — |
| gpui-fast-macros@0.1.20 | — | (none) |
| gpui-fast-platform@0.1.14 | default, font-kit, multithreaded, runtime_shaders | — |
| gpui-fast-platform@0.1.20 | — | default, font-kit, multithreaded, runtime_shaders |
| gpui-fast-scheduler@0.1.20 | — | (none) |
| gpui-fast-windows@0.1.14 | (none) | — |
| gpui-fast-windows@0.1.20 | — | (none) |
| gpui-fast@0.1.14 | default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11 | — |
| gpui-fast@0.1.20 | — | default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11 |
| gpui-kit-assets@0.12.0 | — | default, gpui-fast, gpui-pre |
| gpui-kit-assets@0.9.1 | gpui-fast | — |
| gpui-pre-collections@0.3.12 | (none) | — |
| gpui-pre-collections@0.3.15 | — | (none) |
| gpui-pre-derive-refineable@0.3.12 | (none) | — |
| gpui-pre-derive-refineable@0.3.15 | — | (none) |
| gpui-pre-http-client@0.3.12 | (none) | — |
| gpui-pre-http-client@0.3.15 | — | (none) |
| gpui-pre-macros@0.3.12 | (none) | — |
| gpui-pre-macros@0.3.15 | — | (none) |
| gpui-pre-refineable@0.3.12 | (none) | — |
| gpui-pre-refineable@0.3.15 | — | (none) |
| gpui-pre-scheduler@0.3.12 | (none) | — |
| gpui-pre-scheduler@0.3.15 | — | (none) |
| gpui-pre-shared-string@0.3.12 | (none) | — |
| gpui-pre-shared-string@0.3.15 | — | (none) |
| gpui-pre-sum-tree@0.3.12 | (none) | — |
| gpui-pre-sum-tree@0.3.15 | — | (none) |
| gpui-pre-util@0.3.12 | (none) | — |
| gpui-pre-util@0.3.15 | — | (none) |
| gpui-pre-ztracing-macro@0.3.12 | (none) | — |
| gpui-pre-ztracing-macro@0.3.15 | — | (none) |
| gpui-pre-ztracing@0.3.12 | (none) | — |
| gpui-pre-ztracing@0.3.15 | — | (none) |
| gpui-pre@0.3.15 | — | default, font-kit, wayland, windows-manifest, x11 |
| harfrust@0.12.0 | — | default, std |
| imagesize@0.13.0 | (none) | — |
| imagesize@0.14.0 | aesprite, bmp, dds, default, exr, farbfeld, gif, hdr, heif, ico, ilbm, jpeg, jxl, ktx2, mod, png, pnm, psd, qoi, tga, tiff, vtf, webp | — |
| imagesize@0.15.0 | — | aesprite, astc, atc, bmp, dds, default, eac, etc2, exr, farbfeld, gif, hdr, heif, ico, ilbm, jpeg, jxl, ktx2, mod, png, pnm, psd, pvrtc, qoi, tga, tiff, vtf, webp |
| itertools@0.13.0 | default, use_alloc, use_std | — |
| jiff-core@1.1.0 | — | alloc, std, tz-fat |
| jiff-tzdb-platform@1.0.0 | — | (none) |
| jiff-tzdb@1.0.0 | — | (none) |
| jiff@1.1.0 | — | alloc, default, perf-inline, std, tz-fat, tz-system, tzdb-bundle-platform, tzdb-concatenated, tzdb-zoneinfo |
| kurbo@0.11.3 | default, std | — |
| lyon@1.0.19 | (none) | — |
| lyon_algorithms@1.0.21 | default, std | — |
| lyon_path@1.0.19 | std | default, std |
| lyon_tessellation@1.0.22 | default, std | — |
| notify-types@2.1.0 | (none) | — |
| notify-types@2.3.1 | — | (none) |
| notify@8.2.0 | default, fsevent-sys, macos_fsevent | — |
| notify@9.0.0 | — | default, macos_fsevent, objc2-core-foundation, objc2-core-services |
| png@0.17.16 | (none) | — |
| read-fonts@0.41.0 | — | experimental_font_api, std |
| resvg@0.45.1 | default, gif, image-webp, memmap-fonts, raster-images, system-fonts, text | — |
| resvg@0.46.0 | gif, image-webp, memmap-fonts, raster-images, system-fonts, text | — |
| resvg@0.49.0 | — | default, gif, image-webp, memmap-fonts, raster-images, svgz, system-fonts, text |
| roxmltree@0.20.0 | default, positions, std | — |
| rustybuzz@0.20.1 | default, std | — |
| skrifa@0.44.0 | — | std |
| svgtypes@0.15.3 | (none) | — |
| sys-locale@0.3.2 | — | (none) |
| tiny-skia-path@0.11.4 | default, std | — |
| tiny-skia-path@0.12.0 | — | default, std |
| tiny-skia@0.11.4 | default, png, png-format, simd, std | — |
| tiny-skia@0.12.0 | — | default, png-format, simd, std |
| tree-sitter@0.26.13 | — | default, std |
| tree-sitter@0.27.1 | default, std | — |
| ttf-parser@0.25.1 | apple-layout, core_maths, default, glyph-names, no-std-float, opentype-layout, std, variable-fonts | apple-layout, default, glyph-names, opentype-layout, std, variable-fonts |
| unicode-bidi-mirroring@0.4.0 | (none) | — |
| unicode-ccc@0.4.0 | (none) | — |
| unicode-properties@0.1.3 | general-category | — |
| usvg@0.45.1 | fontdb, memmap-fonts, rustybuzz, system-fonts, text, unicode-bidi, unicode-script, unicode-vo | — |
| usvg@0.46.0 | fontdb, memmap-fonts, rustybuzz, system-fonts, text, unicode-bidi, unicode-script, unicode-vo | — |
| usvg@0.49.0 | — | base64, flate2, fontdb, harfrust, memmap-fonts, skrifa, svgz, system-fonts, text, unicode-bidi, unicode-script, unicode-vo, writer, xmlwriter |
| windows-core@0.58.0 | default, std | — |
| windows-implement@0.58.0 | (none) | — |
| windows-interface@0.58.0 | (none) | — |
| windows-result@0.2.0 | default, std | — |
| windows-strings@0.1.0 | default, std | — |
| windows-sys@0.48.0 | Win32, Win32_Foundation, Win32_Storage, Win32_Storage_FileSystem, Win32_System, Win32_System_Console, Win32_System_SystemInformation, default | — |
| windows-sys@0.52.0 | Win32, Win32_Foundation, Win32_Networking, Win32_Networking_WinSock, Win32_System, Win32_System_Diagnostics, Win32_System_Diagnostics_Debug, default | — |
| windows-sys@0.60.2 | Win32, Win32_Foundation, Win32_Security, Win32_Storage, Win32_Storage_FileSystem, Win32_System, Win32_System_IO, Win32_System_Threading, Win32_System_WindowsProgramming, default | — |
| windows-sys@0.61.2 | Wdk, Wdk_Foundation, Wdk_Storage, Wdk_Storage_FileSystem, Win32, Win32_Foundation, Win32_Networking, Win32_Networking_WinSock, Win32_Security, Win32_Storage, Win32_Storage_FileSystem, Win32_System, Win32_System_IO, Win32_System_LibraryLoader, Win32_System_Threading, Win32_System_WindowsProgramming, default | Wdk, Wdk_Foundation, Wdk_Storage, Wdk_Storage_FileSystem, Win32, Win32_Foundation, Win32_Networking, Win32_Networking_WinSock, Win32_Security, Win32_Storage, Win32_Storage_FileSystem, Win32_System, Win32_System_Console, Win32_System_Diagnostics, Win32_System_Diagnostics_Debug, Win32_System_IO, Win32_System_LibraryLoader, Win32_System_SystemInformation, Win32_System_Threading, Win32_System_WindowsProgramming, default |
| windows-targets@0.48.5 | (none) | — |
| windows-targets@0.52.6 | (none) | — |
| windows-targets@0.53.5 | (none) | — |
| windows@0.58.0 | Wdk, Wdk_System, Wdk_System_SystemServices, Win32, Win32_Foundation, Win32_Graphics, Win32_Graphics_Gdi, Win32_Graphics_GdiPlus, Win32_System, Win32_System_Com, Win32_System_Com_StructuredStorage, Win32_System_LibraryLoader, Win32_System_Memory, Win32_UI, Win32_UI_Input, Win32_UI_Input_KeyboardAndMouse, Win32_UI_WindowsAndMessaging, default, std | — |
| windows@0.62.2 | Data, Data_Xml, Data_Xml_Dom, Foundation, Foundation_Numerics, Globalization, Globalization_DateTimeFormatting, Storage, Storage_Search, Storage_Streams, System, System_Threading, UI, UI_Notifications, UI_ViewManagement, Wdk, Wdk_System, Wdk_System_SystemServices, Win32, Win32_Foundation, Win32_Globalization, Win32_Graphics, Win32_Graphics_Direct3D, Win32_Graphics_Direct3D11, Win32_Graphics_Direct3D_Fxc, Win32_Graphics_DirectComposition, Win32_Graphics_DirectManipulation, Win32_Graphics_DirectWrite, Win32_Graphics_Dwm, Win32_Graphics_Dxgi, Win32_Graphics_Dxgi_Common, Win32_Graphics_Gdi, Win32_Graphics_Hlsl, Win32_Graphics_Imaging, Win32_Media, Win32_Networking, Win32_Networking_WinSock, Win32_Security, Win32_Security_Credentials, Win32_Security_Cryptography, Win32_Storage, Win32_Storage_FileSystem, Win32_Storage_Packaging, Win32_Storage_Packaging_Appx, Win32_System, Win32_System_Com, Win32_System_Com_StructuredStorage, Win32_System_Console, Win32_System_DataExchange, Win32_System_Diagnostics, Win32_System_Diagnostics_Debug, Win32_System_IO, Win32_System_JobObjects, Win32_System_LibraryLoader, Win32_System_Memory, Win32_System_Ole, Win32_System_Performance, Win32_System_Pipes, Win32_System_Power, Win32_System_RemoteDesktop, Win32_System_RestartManager, Win32_System_StationsAndDesktops, Win32_System_SystemInformation, Win32_System_SystemServices, Win32_System_Threading, Win32_System_Variant, Win32_System_WinRT, Win32_System_WindowsProgramming, Win32_UI, Win32_UI_Accessibility, Win32_UI_Controls, Win32_UI_HiDpi, Win32_UI_Input, Win32_UI_Input_Ime, Win32_UI_Input_KeyboardAndMouse, Win32_UI_Input_Pointer, Win32_UI_Shell, Win32_UI_Shell_Common, Win32_UI_Shell_PropertiesSystem, Win32_UI_WindowsAndMessaging, default, std | Data, Data_Xml, Data_Xml_Dom, Foundation, Foundation_Numerics, Globalization, Globalization_DateTimeFormatting, Storage, Storage_Search, Storage_Streams, System, System_Threading, UI, UI_Notifications, UI_ViewManagement, Wdk, Wdk_System, Wdk_System_SystemServices, Win32, Win32_Foundation, Win32_Globalization, Win32_Graphics, Win32_Graphics_Direct3D, Win32_Graphics_Direct3D11, Win32_Graphics_Direct3D_Fxc, Win32_Graphics_DirectComposition, Win32_Graphics_DirectManipulation, Win32_Graphics_DirectWrite, Win32_Graphics_Dwm, Win32_Graphics_Dxgi, Win32_Graphics_Dxgi_Common, Win32_Graphics_Gdi, Win32_Graphics_GdiPlus, Win32_Graphics_Hlsl, Win32_Graphics_Imaging, Win32_Media, Win32_Networking, Win32_Networking_WinSock, Win32_Security, Win32_Security_Credentials, Win32_Security_Cryptography, Win32_Storage, Win32_Storage_FileSystem, Win32_Storage_Packaging, Win32_Storage_Packaging_Appx, Win32_System, Win32_System_Com, Win32_System_Com_StructuredStorage, Win32_System_Console, Win32_System_DataExchange, Win32_System_Diagnostics, Win32_System_Diagnostics_Debug, Win32_System_IO, Win32_System_JobObjects, Win32_System_LibraryLoader, Win32_System_Memory, Win32_System_Ole, Win32_System_Performance, Win32_System_Pipes, Win32_System_Power, Win32_System_RemoteDesktop, Win32_System_RestartManager, Win32_System_StationsAndDesktops, Win32_System_SystemInformation, Win32_System_SystemServices, Win32_System_Threading, Win32_System_Variant, Win32_System_WinRT, Win32_System_WindowsProgramming, Win32_UI, Win32_UI_Accessibility, Win32_UI_Controls, Win32_UI_HiDpi, Win32_UI_Input, Win32_UI_Input_Ime, Win32_UI_Input_KeyboardAndMouse, Win32_UI_Input_Pointer, Win32_UI_Shell, Win32_UI_Shell_Common, Win32_UI_Shell_PropertiesSystem, Win32_UI_WindowsAndMessaging, default, std |
| windows_x86_64_msvc@0.48.5 | (none) | — |
| windows_x86_64_msvc@0.52.6 | (none) | — |
| windows_x86_64_msvc@0.53.1 | (none) | — |
| xxhash-rust@0.8.21 | — | xxh3 |
| zune-core@0.4.12 | std | — |
| zune-jpeg@0.4.21 | default, neon, std, x86 | — |

### x86_64-unknown-linux-gnu

435 → 436 distinct package/version pairs. Added 40, removed 39.

| Package | v0.6.0 features | Latest features |
| --- | --- | --- |
| accesskit@0.25.2 | — | enumn |
| base64@0.22.1 | alloc, default, std | — |
| bytemuck@1.25.2 | aarch64_simd, extern_crate_alloc, wasm_simd | aarch64_simd, bytemuck_derive, derive, extern_crate_alloc, min_const_generics, wasm_simd |
| bytemuck_derive@1.12.1 | — | (none) |
| float_next_after@1.0.0 | (none) | — |
| font-types@0.12.7 | — | bytemuck, std |
| fontdb@0.23.0 | fontconfig, fontconfig-parser, fs, memmap, memmap2, std | — |
| fontdb@0.24.0 | — | fontconfig, fontconfig-parser, fs, memmap, memmap2, std |
| gpui-base@0.12.0 | — | gpui-fast |
| gpui-base@0.9.1 | gpui-fast | — |
| gpui-component-macros@0.12.0 | — | (none) |
| gpui-component-macros@0.9.1 | (none) | — |
| gpui-component@0.12.0 | — | gpui-fast, tree-sitter, tree-sitter-rust |
| gpui-component@0.9.1 | gpui-fast, tree-sitter, tree-sitter-rust | — |
| gpui-fast-linux@0.1.14 | (none) | — |
| gpui-fast-linux@0.1.20 | — | (none) |
| gpui-fast-macros@0.1.14 | (none) | — |
| gpui-fast-macros@0.1.20 | — | (none) |
| gpui-fast-platform@0.1.14 | default, font-kit, multithreaded, runtime_shaders | — |
| gpui-fast-platform@0.1.20 | — | default, font-kit, multithreaded, runtime_shaders |
| gpui-fast-scheduler@0.1.20 | — | (none) |
| gpui-fast@0.1.14 | default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11 | — |
| gpui-fast@0.1.20 | — | default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11 |
| gpui-kit-assets@0.12.0 | — | default, gpui-fast, gpui-pre |
| gpui-kit-assets@0.9.1 | gpui-fast | — |
| gpui-pre-collections@0.3.12 | (none) | — |
| gpui-pre-collections@0.3.15 | — | (none) |
| gpui-pre-derive-refineable@0.3.12 | (none) | — |
| gpui-pre-derive-refineable@0.3.15 | — | (none) |
| gpui-pre-http-client@0.3.12 | (none) | — |
| gpui-pre-http-client@0.3.15 | — | (none) |
| gpui-pre-macros@0.3.12 | (none) | — |
| gpui-pre-macros@0.3.15 | — | (none) |
| gpui-pre-refineable@0.3.12 | (none) | — |
| gpui-pre-refineable@0.3.15 | — | (none) |
| gpui-pre-scheduler@0.3.12 | (none) | — |
| gpui-pre-scheduler@0.3.15 | — | (none) |
| gpui-pre-shared-string@0.3.12 | (none) | — |
| gpui-pre-shared-string@0.3.15 | — | (none) |
| gpui-pre-sum-tree@0.3.12 | (none) | — |
| gpui-pre-sum-tree@0.3.15 | — | (none) |
| gpui-pre-util@0.3.12 | (none) | — |
| gpui-pre-util@0.3.15 | — | (none) |
| gpui-pre-ztracing-macro@0.3.12 | (none) | — |
| gpui-pre-ztracing-macro@0.3.15 | — | (none) |
| gpui-pre-ztracing@0.3.12 | (none) | — |
| gpui-pre-ztracing@0.3.15 | — | (none) |
| gpui-pre@0.3.15 | — | default, font-kit, wayland, windows-manifest, x11 |
| harfrust@0.12.0 | — | default, std |
| imagesize@0.14.0 | aesprite, bmp, dds, default, exr, farbfeld, gif, hdr, heif, ico, ilbm, jpeg, jxl, ktx2, mod, png, pnm, psd, qoi, tga, tiff, vtf, webp | — |
| imagesize@0.15.0 | — | aesprite, astc, atc, bmp, dds, default, eac, etc2, exr, farbfeld, gif, hdr, heif, ico, ilbm, jpeg, jxl, ktx2, mod, png, pnm, psd, pvrtc, qoi, tga, tiff, vtf, webp |
| itertools@0.13.0 | default, use_alloc, use_std | — |
| jiff-core@1.1.0 | — | alloc, std, tz-fat |
| jiff@1.1.0 | — | alloc, default, perf-inline, std, tz-fat, tz-system, tzdb-bundle-platform, tzdb-concatenated, tzdb-zoneinfo |
| lyon@1.0.19 | (none) | — |
| lyon_algorithms@1.0.21 | default, std | — |
| lyon_path@1.0.19 | std | default, std |
| lyon_tessellation@1.0.22 | default, std | — |
| notify-types@2.1.0 | (none) | — |
| notify-types@2.3.1 | — | (none) |
| notify@8.2.0 | default, fsevent-sys, macos_fsevent | — |
| notify@9.0.0 | — | default, macos_fsevent, objc2-core-foundation, objc2-core-services |
| png@0.17.16 | (none) | — |
| read-fonts@0.41.0 | — | experimental_font_api, std |
| resvg@0.46.0 | gif, image-webp, memmap-fonts, raster-images, system-fonts, text | — |
| resvg@0.49.0 | — | gif, image-webp, memmap-fonts, raster-images, system-fonts, text |
| rustybuzz@0.20.1 | default, std | — |
| skrifa@0.44.0 | — | std |
| sys-locale@0.3.2 | — | (none) |
| tiny-skia-path@0.11.4 | default, std | — |
| tiny-skia-path@0.12.0 | — | default, std |
| tiny-skia@0.11.4 | default, png, png-format, simd, std | — |
| tiny-skia@0.12.0 | — | default, png-format, simd, std |
| tree-sitter@0.26.13 | — | default, std |
| tree-sitter@0.27.1 | default, std | — |
| ttf-parser@0.25.1 | apple-layout, core_maths, default, glyph-names, no-std-float, opentype-layout, std, variable-fonts | apple-layout, default, glyph-names, opentype-layout, std, variable-fonts |
| unicode-bidi-mirroring@0.4.0 | (none) | — |
| unicode-ccc@0.4.0 | (none) | — |
| unicode-properties@0.1.3 | general-category | — |
| usvg@0.46.0 | fontdb, memmap-fonts, rustybuzz, system-fonts, text, unicode-bidi, unicode-script, unicode-vo | — |
| usvg@0.49.0 | — | base64, flate2, fontdb, harfrust, memmap-fonts, skrifa, svgz, system-fonts, text, unicode-bidi, unicode-script, unicode-vo, writer, xmlwriter |
| xxhash-rust@0.8.21 | — | xxh3 |

## Vendoring impact

Current vendor/ has 968 distinct package/version pairs. To represent the scratch registry graph (814 pairs) while retaining the cosmic-text path source, add **48**, remove **201**. These are graph-only counts against actual directories, including obsolete fixture packages. Future packages imported as owned subtrees must be excluded when generating the final vendor directory. Pure cargo vendor without retaining the cosmic-text path would remove 202.

Both block 0.1.6 and cosmic-text 0.19.0 remain in the lock. Cosmic-text still resolves by local path. Block gets its shipped source through the vendor directory source on main. The scratch registry resolution uses upstream block bytes, so its patch still requires a tested source port. gpui-pre 0.3.15 is in the normal aarch64-apple-darwin graph via rustui → gpui-kit-assets → gpui-pre, as well as the other three targets.

## Vendor-crates coverage

Verified the package/version in the manifest at each of the 32 resolved GPUI branch heads. The 30 existing branches already contained their resolved releases. Added these package-root orphan commits after SHA-256 verification against the sparse index.

- `vendor-crates/gpui-fast-scheduler` 0.1.20, commit `4edf1dec28c06c910d2058ea4d7f8b90aa876174`, archive SHA-256 `db325163cc89101e3c0232e9f581690c7a4244ad2356fc3fb827d83d638dc881`.
- `vendor-crates/gpui-pre-reqwest` 0.12.15, commit `06c31d2325cf5c086504553e3b366911311d84c8`, archive SHA-256 `05be23908e707966824f8c51a609904b7f30739e8d915e120a53c1b995ba964c`.

## Default-feature variants (data only)

Applied the recorded latest-resolution manifest and lockfile diff to a disposable main worktree. Each variant started with that same lockfile and feature set and changed only the named workspace dependency. Component and Base already disable default features, so their individual variants reproduced the baseline. Compared the feature unions by package and version from `cargo tree --target aarch64-apple-darwin -e features`. Used the normal inverse tree for dependency paths. The lockfile count covers all targets and optional dependencies. The vendor counts use the same directory inventory and retained cosmic-text source as above.

| Variant | gpui-pre 0.3.15 on macOS | Lost package/version/feature combinations | macOS graph packages | Lockfile packages | Vendor add / remove |
| --- | --- | ---: | ---: | ---: | ---: |
| Latest baseline | Yes, rustui → gpui-kit-assets → gpui-pre (also through gpui-component → gpui-kit-assets) | 0 | 478 | 822 | 48 / 201 |
| gpui-kit-assets only | No | 9 | 475 | 822 | 48 / 201 |
| gpui-component only (already false) | Yes, rustui → gpui-kit-assets → gpui-pre (also through gpui-component → gpui-kit-assets) | 0 | 478 | 822 | 48 / 201 |
| gpui-base only (already false) | Yes, rustui → gpui-kit-assets → gpui-pre (also through gpui-component → gpui-kit-assets) | 0 | 478 | 822 | 48 / 201 |

The nine losses occur only in the gpui-kit-assets variant. Features of packages absent from the variant are included. Manifest expressions below quote Cargo.toml.orig from the corresponding published packages.

| Package | Lost feature | Documented effect |
| --- | --- | --- |
| accesskit 0.25.2 | enumn | Manifest: `enumn = ["dep:enumn"]` enables the optional enumn dependency. |
| chrono 0.4.45 | serde | README: “Enable serialization/deserialization via [serde].” |
| gpui-kit-assets 0.12.0 | default | Manifest: `default = ["gpui-pre"]` selects GPUI Pre by default. |
| gpui-kit-assets 0.12.0 | gpui-pre | Manifest: `gpui-pre = ["dep:gpui"]` enables the GPUI Pre engine dependency. |
| gpui-pre 0.3.15 | default | Manifest: `default = ["font-kit", "wayland", "x11", "windows-manifest"]`. |
| gpui-pre 0.3.15 | font-kit | README: “glyph rasterization needs `font-kit`.” |
| gpui-pre 0.3.15 | wayland | README: “enable at least one windowing backend for desktop windows: `wayland`, `x11`, or both.” |
| gpui-pre 0.3.15 | x11 | Manifest: `x11 = ["scap?/x11"]` requests the X11 feature if scap is enabled. |
| gpui-pre 0.3.15 | windows-manifest | Manifest: `windows-manifest = ["dep:embed-resource"]` enables the resource-embedding dependency. |

No variant is adopted here. A variant may be applied only in R-LATEST-0, and only if the full build and all tests pass with it and every lost feature in (b) is shown unused by RustUI or covered by a passing test; otherwise the default features stay.
