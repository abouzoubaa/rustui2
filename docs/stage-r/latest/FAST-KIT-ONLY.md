# GPUI Fast and Kit only

Shipping baseline `9c443ee580e42a6aa36ed7f680c5f1c9ec29f11c`. All trees use Cargo 1.100.1 and `--target <triple> -e normal,features --locked --offline`. Inverse trees expand every dependent edge with `--no-dedupe`. The tables collapse duplicate feature routes into package paths. Counts include the selected RustUI roots. The default graph is Cargo’s default members with their features unified, so its package count can differ from an individual workspace member. No platform was built for this audit.

The planned graph uses the already measured gpui-kit-assets-only variant from [DEPENDENCIES.md](DEPENDENCIES.md#default-feature-variants-data-only). Its existing macOS feature result is reused. The normal-edge views here identify concrete incoming edges for each workspace member and target. The scratch graph starts with main’s lock and the prior targeted latest-family resolution.

## Sole engine policy

The owner clarified on 3 Dec 2026 at 04:00 UTC that GPUI Fast 0.1.20 with GPUI Kit 0.12.0 is the sole UI engine on every supported platform. R-LATEST-0 must eliminate the macOS engine edges. R-LATEST-V requires zero ZED-ENGINE dependencies in every supported platform graph while retaining behavior and verified performance gains. A missing Fast equivalent blocks migration of that platform. GPUI Pre cannot serve as a fallback. Deferred platform execution remains deferred; its dependency requirements are static evidence only.

## Classification

| Crate | Class | Metadata and source reason |
| --- | --- | --- |
| gpui-pre | ZED-ENGINE | App, element, window and platform runtime |
| gpui-pre-platform | ZED-ENGINE | Platform facade selects and constructs the window backend |
| gpui-pre-macos | ZED-ENGINE | macOS platform and AppKit windows |
| gpui-pre-apple | ZED-ENGINE | Apple renderer and Metal platform support |
| gpui-pre-ios | ZED-ENGINE | iOS window/platform backend |
| gpui-pre-linux | ZED-ENGINE | Linux window/platform backend |
| gpui-pre-windows | ZED-ENGINE | Win32 window/platform backend |
| gpui-pre-web | ZED-ENGINE | Browser window and GPUI platform backend |
| gpui-pre-wgpu | ZED-ENGINE | GPUI wgpu renderer |
| gpui-pre-macros | ZED-ENGINE | Host proc macros generate App/element runtime glue (IntoElement, Render, AppContext). Engine-coupled under the ticket definition. |
| gpui-pre-collections | HELPER | Collection types without an independent App/element runtime |
| gpui-pre-shared-string | HELPER | Shared string type without an independent App/element runtime |
| gpui-pre-util | HELPER | General utilities without an independent App/element runtime |
| gpui-pre-http-client | HELPER | HTTP traits and requests without an independent App/element runtime |
| gpui-pre-http-client-tls | HELPER | TLS support for HTTP without an independent App/element runtime |
| gpui-pre-refineable | HELPER | Refinement types without an independent App/element runtime |
| gpui-pre-derive-refineable | HELPER | Refinement derive macros without an independent App/element runtime |
| gpui-pre-sum-tree | HELPER | Indexed sum tree without an independent App/element runtime |
| gpui-pre-bench-metrics | HELPER | Benchmark counters without an independent App/element runtime |
| gpui-pre-reqwest-client | HELPER | HTTP client adapter without an independent App/element runtime |
| gpui-pre-reqwest | HELPER | HTTP transport without an independent App/element runtime |
| gpui-pre-scheduler | HELPER | Executor scheduling primitives, also used by platform packages without an independent App/element runtime |
| gpui-pre-ztracing | HELPER | Tracing without an independent App/element runtime |
| gpui-pre-ztracing-macro | HELPER | Tracing attribute macros without an independent App/element runtime |

`gpui-pre-macros` runs on the host at compile time. Its presence is a policy finding for engine-specific source generation. The planned graph has no GPUI Pre runtime crate on macOS. Two host macro edges remain, from Base and Component. The replacement is DECIDED (L-0178); it must pass the foundation gate. Helper labels do not imply that every helper is a direct Fast dependency. Some are transitive or serve Kit, and target-specific transport helpers may be absent from the normal graphs.

## Default target summary

| Target | Packages before / after | ZED-ENGINE crates before | ZED-ENGINE crates after | Distinct engine paths before / after |
| --- | --- | --- | --- | --- |
| aarch64-apple-darwin | 424 / 422 | gpui-pre-macros | gpui-pre-macros | 6 / 6 |
| x86_64-unknown-linux-gnu | 435 / 433 | gpui-pre-macros | gpui-pre-macros | 6 / 6 |
| x86_64-pc-windows-msvc | 419 / 395 | gpui-pre-macros | gpui-pre-macros | 6 / 6 |
| wasm32-unknown-unknown | 406 / 388 | gpui-pre, gpui-pre-macros, gpui-pre-web, gpui-pre-wgpu | gpui-pre, gpui-pre-macros, gpui-pre-web, gpui-pre-wgpu | 18 / 18 |

## Shipping package and engine paths

### aarch64-apple-darwin

| Workspace selection | Packages | Fast, Kit and gpui-pre packages and enabled features |
| --- | --- | --- |
| rustui | 423 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-apple@0.1.14` (/crates/rustui-gpui-fast-apple) [default, font-kit, runtime_shaders]<br>`gpui-fast-macos@0.1.14` (/crates/rustui-gpui-fast-macos) [font-kit, runtime_shaders]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |
| rustui-core | 1 | No GPUI linkage in this normal graph |
| rustui-macros | 5 | No GPUI linkage in this normal graph |
| rustui-i18n | 54 | No GPUI linkage in this normal graph |
| rustui-rgpe | 1 | No GPUI linkage in this normal graph |
| rustui-lab | 425 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-apple@0.1.14` (/crates/rustui-gpui-fast-apple) [default, font-kit, runtime_shaders]<br>`gpui-fast-macos@0.1.14` (/crates/rustui-gpui-fast-macos) [font-kit, runtime_shaders]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |
| rustui-playground | 424 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-apple@0.1.14` (/crates/rustui-gpui-fast-apple) [default, font-kit, runtime_shaders]<br>`gpui-fast-macos@0.1.14` (/crates/rustui-gpui-fast-macos) [font-kit, runtime_shaders]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |
| default | 424 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-apple@0.1.14` (/crates/rustui-gpui-fast-apple) [default, font-kit, runtime_shaders]<br>`gpui-fast-macos@0.1.14` (/crates/rustui-gpui-fast-macos) [font-kit, runtime_shaders]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |

Expanded inverse paths (package chains and selections):

| Path from workspace root | Selections |
| --- | --- |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui, rustui-lab, rustui-playground |

### x86_64-unknown-linux-gnu

| Workspace selection | Packages | Fast, Kit and gpui-pre packages and enabled features |
| --- | --- | --- |
| rustui | 434 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-linux@0.1.14` [none]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |
| rustui-core | 1 | No GPUI linkage in this normal graph |
| rustui-macros | 5 | No GPUI linkage in this normal graph |
| rustui-i18n | 54 | No GPUI linkage in this normal graph |
| rustui-rgpe | 1 | No GPUI linkage in this normal graph |
| rustui-lab | 436 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-linux@0.1.14` [none]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |
| rustui-playground | 435 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-linux@0.1.14` [none]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |
| default | 435 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-linux@0.1.14` [none]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |

Expanded inverse paths (package chains and selections):

| Path from workspace root | Selections |
| --- | --- |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui, rustui-lab, rustui-playground |

### x86_64-pc-windows-msvc

| Workspace selection | Packages | Fast, Kit and gpui-pre packages and enabled features |
| --- | --- | --- |
| rustui | 418 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-windows@0.1.14` [none]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |
| rustui-core | 1 | No GPUI linkage in this normal graph |
| rustui-macros | 5 | No GPUI linkage in this normal graph |
| rustui-i18n | 54 | No GPUI linkage in this normal graph |
| rustui-rgpe | 1 | No GPUI linkage in this normal graph |
| rustui-lab | 420 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-windows@0.1.14` [none]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |
| rustui-playground | 419 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-windows@0.1.14` [none]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |
| default | 419 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-windows@0.1.14` [none]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |

Expanded inverse paths (package chains and selections):

| Path from workspace root | Selections |
| --- | --- |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui, rustui-lab, rustui-playground |

### wasm32-unknown-unknown

| Workspace selection | Packages | Fast, Kit and gpui-pre packages and enabled features |
| --- | --- | --- |
| rustui | 405 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-web@0.1.14` [multithreaded]<br>`gpui-fast-wgpu@0.1.14` [default]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre@0.3.12` (ZED-ENGINE) (/crates/rustui-gpui) [none]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-reqwest@0.12.15` (HELPER) [__rustls, __rustls-ring, __tls, charset, h2, http2, macos-system-configuration, multipart, rustls-tls-native-roots, rustls-tls-native-roots-no-provider, socks, stream]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [wasm-threads]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-web@0.3.12` (ZED-ENGINE) (/crates/rustui-gpui-web) [none]<br>`gpui-pre-wgpu@0.3.12` (ZED-ENGINE) (/crates/rustui-gpui-wgpu) [default]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |
| rustui-core | 1 | No GPUI linkage in this normal graph |
| rustui-macros | 5 | No GPUI linkage in this normal graph |
| rustui-i18n | 54 | No GPUI linkage in this normal graph |
| rustui-rgpe | 1 | No GPUI linkage in this normal graph |
| rustui-lab | 407 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-web@0.1.14` [multithreaded]<br>`gpui-fast-wgpu@0.1.14` [default]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre@0.3.12` (ZED-ENGINE) (/crates/rustui-gpui) [none]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-reqwest@0.12.15` (HELPER) [__rustls, __rustls-ring, __tls, charset, h2, http2, macos-system-configuration, multipart, rustls-tls-native-roots, rustls-tls-native-roots-no-provider, socks, stream]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [wasm-threads]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-web@0.3.12` (ZED-ENGINE) (/crates/rustui-gpui-web) [none]<br>`gpui-pre-wgpu@0.3.12` (ZED-ENGINE) (/crates/rustui-gpui-wgpu) [default]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |
| rustui-playground | 406 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-web@0.1.14` [multithreaded]<br>`gpui-fast-wgpu@0.1.14` [default]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre@0.3.12` (ZED-ENGINE) (/crates/rustui-gpui) [none]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-reqwest@0.12.15` (HELPER) [__rustls, __rustls-ring, __tls, charset, h2, http2, macos-system-configuration, multipart, rustls-tls-native-roots, rustls-tls-native-roots-no-provider, socks, stream]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [wasm-threads]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-web@0.3.12` (ZED-ENGINE) (/crates/rustui-gpui-web) [none]<br>`gpui-pre-wgpu@0.3.12` (ZED-ENGINE) (/crates/rustui-gpui-wgpu) [default]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |
| default | 406 | `gpui-base@0.9.1` (/crates/rustui-gpui-base) [gpui-fast]<br>`gpui-component@0.9.1` (/crates/rustui-gpui-component) [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.9.1` [none]<br>`gpui-fast@0.1.14` (/crates/rustui-gpui-fast) [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.14` (/crates/rustui-gpui-fast-macros) [none]<br>`gpui-fast-platform@0.1.14` (/crates/rustui-gpui-fast-platform) [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-web@0.1.14` [multithreaded]<br>`gpui-fast-wgpu@0.1.14` [default]<br>`gpui-kit-assets@0.9.1` (/crates/rustui-gpui-kit-assets) [gpui-fast]<br>`gpui-pre@0.3.12` (ZED-ENGINE) (/crates/rustui-gpui) [none]<br>`gpui-pre-collections@0.3.12` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-http-client@0.3.12` (HELPER) [none]<br>`gpui-pre-macros@0.3.12` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.12` (HELPER) [none]<br>`gpui-pre-reqwest@0.12.15` (HELPER) [__rustls, __rustls-ring, __tls, charset, h2, http2, macos-system-configuration, multipart, rustls-tls-native-roots, rustls-tls-native-roots-no-provider, socks, stream]<br>`gpui-pre-scheduler@0.3.12` (HELPER) [wasm-threads]<br>`gpui-pre-shared-string@0.3.12` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.12` (HELPER) [none]<br>`gpui-pre-util@0.3.12` (HELPER) [none]<br>`gpui-pre-web@0.3.12` (ZED-ENGINE) (/crates/rustui-gpui-web) [none]<br>`gpui-pre-wgpu@0.3.12` (ZED-ENGINE) (/crates/rustui-gpui-wgpu) [default]<br>`gpui-pre-ztracing@0.3.12` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.12` (HELPER) [none] |

Expanded inverse paths (package chains and selections):

| Path from workspace root | Selections |
| --- | --- |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre-wgpu@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre-wgpu@0.3.12 → gpui-pre@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre-wgpu@0.3.12 → gpui-pre@0.3.12 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre@0.3.12 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre-wgpu@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre-wgpu@0.3.12 → gpui-pre@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre-wgpu@0.3.12 → gpui-pre@0.3.12 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre@0.3.12 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre@0.3.12 → gpui-pre-macros@0.3.12 | rustui-lab |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre-wgpu@0.3.12 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre-wgpu@0.3.12 → gpui-pre@0.3.12 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre-wgpu@0.3.12 → gpui-pre@0.3.12 → gpui-pre-macros@0.3.12 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre@0.3.12 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre@0.3.12 → gpui-pre-macros@0.3.12 | default, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.9.1 → gpui-base@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.9.1 → gpui-pre-macros@0.3.12 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-pre-web@0.3.12 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre-wgpu@0.3.12 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre-wgpu@0.3.12 → gpui-pre@0.3.12 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre-wgpu@0.3.12 → gpui-pre@0.3.12 → gpui-pre-macros@0.3.12 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre@0.3.12 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-pre-web@0.3.12 → gpui-pre@0.3.12 → gpui-pre-macros@0.3.12 | default, rustui, rustui-lab, rustui-playground |


## Planned Fast and Kit package and engine paths

### aarch64-apple-darwin

| Workspace selection | Packages | Fast, Kit and gpui-pre packages and enabled features |
| --- | --- | --- |
| rustui | 421 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-apple@0.1.20` [default, font-kit, runtime_shaders]<br>`gpui-fast-macos@0.1.20` [font-kit, runtime_shaders]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [none]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |
| rustui-core | 1 | No GPUI linkage in this normal graph |
| rustui-macros | 5 | No GPUI linkage in this normal graph |
| rustui-i18n | 54 | No GPUI linkage in this normal graph |
| rustui-rgpe | 1 | No GPUI linkage in this normal graph |
| rustui-lab | 423 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-apple@0.1.20` [default, font-kit, runtime_shaders]<br>`gpui-fast-macos@0.1.20` [font-kit, runtime_shaders]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [none]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |
| rustui-playground | 422 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-apple@0.1.20` [default, font-kit, runtime_shaders]<br>`gpui-fast-macos@0.1.20` [font-kit, runtime_shaders]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [none]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |
| default | 422 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-apple@0.1.20` [default, font-kit, runtime_shaders]<br>`gpui-fast-macos@0.1.20` [font-kit, runtime_shaders]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [none]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |

Expanded inverse paths (package chains and selections):

| Path from workspace root | Selections |
| --- | --- |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui, rustui-lab, rustui-playground |

### x86_64-unknown-linux-gnu

| Workspace selection | Packages | Fast, Kit and gpui-pre packages and enabled features |
| --- | --- | --- |
| rustui | 432 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-linux@0.1.20` [none]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [none]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |
| rustui-core | 1 | No GPUI linkage in this normal graph |
| rustui-macros | 5 | No GPUI linkage in this normal graph |
| rustui-i18n | 54 | No GPUI linkage in this normal graph |
| rustui-rgpe | 1 | No GPUI linkage in this normal graph |
| rustui-lab | 434 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-linux@0.1.20` [none]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [none]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |
| rustui-playground | 433 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-linux@0.1.20` [none]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [none]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |
| default | 433 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-linux@0.1.20` [none]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [none]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |

Expanded inverse paths (package chains and selections):

| Path from workspace root | Selections |
| --- | --- |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui, rustui-lab, rustui-playground |

### x86_64-pc-windows-msvc

| Workspace selection | Packages | Fast, Kit and gpui-pre packages and enabled features |
| --- | --- | --- |
| rustui | 394 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [none]<br>`gpui-fast-windows@0.1.20` [none]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |
| rustui-core | 1 | No GPUI linkage in this normal graph |
| rustui-macros | 5 | No GPUI linkage in this normal graph |
| rustui-i18n | 54 | No GPUI linkage in this normal graph |
| rustui-rgpe | 1 | No GPUI linkage in this normal graph |
| rustui-lab | 396 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [none]<br>`gpui-fast-windows@0.1.20` [none]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |
| rustui-playground | 395 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [none]<br>`gpui-fast-windows@0.1.20` [none]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |
| default | 395 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [none]<br>`gpui-fast-windows@0.1.20` [none]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |

Expanded inverse paths (package chains and selections):

| Path from workspace root | Selections |
| --- | --- |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui, rustui-lab, rustui-playground |

### wasm32-unknown-unknown

| Workspace selection | Packages | Fast, Kit and gpui-pre packages and enabled features |
| --- | --- | --- |
| rustui | 387 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [wasm-threads]<br>`gpui-fast-web@0.1.20` [multithreaded]<br>`gpui-fast-wgpu@0.1.20` [default]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-reqwest@0.12.15` (HELPER) [__rustls, __rustls-ring, __tls, charset, h2, http2, macos-system-configuration, multipart, rustls-tls-native-roots, rustls-tls-native-roots-no-provider, socks, stream]<br>`gpui-pre-scheduler@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-web@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-wgpu@0.3.15` (ZED-ENGINE) [default]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |
| rustui-core | 1 | No GPUI linkage in this normal graph |
| rustui-macros | 5 | No GPUI linkage in this normal graph |
| rustui-i18n | 54 | No GPUI linkage in this normal graph |
| rustui-rgpe | 1 | No GPUI linkage in this normal graph |
| rustui-lab | 389 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [wasm-threads]<br>`gpui-fast-web@0.1.20` [multithreaded]<br>`gpui-fast-wgpu@0.1.20` [default]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-reqwest@0.12.15` (HELPER) [__rustls, __rustls-ring, __tls, charset, h2, http2, macos-system-configuration, multipart, rustls-tls-native-roots, rustls-tls-native-roots-no-provider, socks, stream]<br>`gpui-pre-scheduler@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-web@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-wgpu@0.3.15` (ZED-ENGINE) [default]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |
| rustui-playground | 388 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [wasm-threads]<br>`gpui-fast-web@0.1.20` [multithreaded]<br>`gpui-fast-wgpu@0.1.20` [default]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-reqwest@0.12.15` (HELPER) [__rustls, __rustls-ring, __tls, charset, h2, http2, macos-system-configuration, multipart, rustls-tls-native-roots, rustls-tls-native-roots-no-provider, socks, stream]<br>`gpui-pre-scheduler@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-web@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-wgpu@0.3.15` (ZED-ENGINE) [default]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |
| default | 388 | `gpui-base@0.12.0` [gpui-fast]<br>`gpui-component@0.12.0` [gpui-fast, tree-sitter, tree-sitter-rust]<br>`gpui-component-macros@0.12.0` [none]<br>`gpui-fast@0.1.20` [default, font-kit, wayland, windows-manifest, windows-manifest-provided-by-host, x11]<br>`gpui-fast-macros@0.1.20` [none]<br>`gpui-fast-platform@0.1.20` [default, font-kit, multithreaded, runtime_shaders]<br>`gpui-fast-scheduler@0.1.20` [wasm-threads]<br>`gpui-fast-web@0.1.20` [multithreaded]<br>`gpui-fast-wgpu@0.1.20` [default]<br>`gpui-kit-assets@0.12.0` [gpui-fast]<br>`gpui-pre@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-collections@0.3.15` (HELPER) [none]<br>`gpui-pre-derive-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-http-client@0.3.15` (HELPER) [none]<br>`gpui-pre-macros@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-refineable@0.3.15` (HELPER) [none]<br>`gpui-pre-reqwest@0.12.15` (HELPER) [__rustls, __rustls-ring, __tls, charset, h2, http2, macos-system-configuration, multipart, rustls-tls-native-roots, rustls-tls-native-roots-no-provider, socks, stream]<br>`gpui-pre-scheduler@0.3.15` (HELPER) [none]<br>`gpui-pre-shared-string@0.3.15` (HELPER) [none]<br>`gpui-pre-sum-tree@0.3.15` (HELPER) [none]<br>`gpui-pre-util@0.3.15` (HELPER) [none]<br>`gpui-pre-web@0.3.15` (ZED-ENGINE) [none]<br>`gpui-pre-wgpu@0.3.15` (ZED-ENGINE) [default]<br>`gpui-pre-ztracing@0.3.15` (HELPER) [none]<br>`gpui-pre-ztracing-macro@0.3.15` (HELPER) [none] |

Expanded inverse paths (package chains and selections):

| Path from workspace root | Selections |
| --- | --- |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre-wgpu@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre-wgpu@0.3.15 → gpui-pre@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre-wgpu@0.3.15 → gpui-pre@0.3.15 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre@0.3.15 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre-wgpu@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre-wgpu@0.3.15 → gpui-pre@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre-wgpu@0.3.15 → gpui-pre@0.3.15 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre@0.3.15 | rustui-lab |
| rustui-lab@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre@0.3.15 → gpui-pre-macros@0.3.15 | rustui-lab |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre-wgpu@0.3.15 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre-wgpu@0.3.15 → gpui-pre@0.3.15 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre-wgpu@0.3.15 → gpui-pre@0.3.15 → gpui-pre-macros@0.3.15 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre@0.3.15 | default, rustui-lab, rustui-playground |
| rustui-playground@0.6.0 → rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre@0.3.15 → gpui-pre-macros@0.3.15 | default, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.12.0 → gpui-base@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-component@0.12.0 → gpui-pre-macros@0.3.15 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-pre-web@0.3.15 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre-wgpu@0.3.15 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre-wgpu@0.3.15 → gpui-pre@0.3.15 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre-wgpu@0.3.15 → gpui-pre@0.3.15 → gpui-pre-macros@0.3.15 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre@0.3.15 | default, rustui, rustui-lab, rustui-playground |
| rustui@0.6.0 → gpui-pre-web@0.3.15 → gpui-pre@0.3.15 → gpui-pre-macros@0.3.15 | default, rustui, rustui-lab, rustui-playground |

## Remaining engine edges and migration items

The workspace-root edges in the chains above resolve through the declarations below. Line references for published manifests refer to the normalized crates.io package in the corresponding vendor-crates branch. The current implementation sources identify behavior the replacement must preserve. Host macro replacements require source/API verification in addition to this graph check.

| Consumer → engine | Manifest evidence | Source evidence and replacement |
| --- | --- | --- |
| gpui-base → gpui-pre-macros | vendor-crates/gpui-base:Cargo.toml:114 | crates/rustui-gpui-base/src/styled.rs:76 and vendor-crates/gpui-base:src/styled.rs:76 use derive_inspector_reflection. Replacement: gpui-fast-macros, whose src/gpui_macros.rs:299 documents the corresponding macro. |
| gpui-component → gpui-pre-macros | vendor-crates/gpui-component:Cargo.toml:316 | No direct Component macro call found. The inspector feature forwards to gpui_macros/inspector (vendor-crates/gpui-component:Cargo.toml:54–58), and crates/rustui-gpui-component/src/lib.rs:112–113 exports the inspector. Replacement: gpui-fast-macros. Verify inspector and generated API behavior. |
| gpui-pre → gpui-pre-macros | vendor-crates/gpui-pre:Cargo.toml:357 | vendor-crates/gpui-pre:src/action.rs:4, vendor-crates/gpui-pre:src/gpui.rs:128, vendor-crates/gpui-pre:src/styled.rs:8, vendor-crates/gpui-pre:src/styled.rs:20, vendor-crates/gpui-pre:src/styled.rs:26, vendor-crates/gpui-pre:src/styled.rs:27, vendor-crates/gpui-pre:src/styled.rs:28, vendor-crates/gpui-pre:src/styled.rs:29. Replacement: gpui-fast-macros. |
| gpui-pre-web → gpui-pre | vendor-crates/gpui-pre-web:Cargo.toml:74 | vendor-crates/gpui-pre-web:src/canvas_text.rs:2, vendor-crates/gpui-pre-web:src/dispatcher.rs:1, vendor-crates/gpui-pre-web:src/display.rs:2, vendor-crates/gpui-pre-web:src/events.rs:3, vendor-crates/gpui-pre-web:src/events.rs:529, vendor-crates/gpui-pre-web:src/events.rs:1316, vendor-crates/gpui-pre-web:src/events.rs:1320, vendor-crates/gpui-pre-web:src/events.rs:1327. Replacement: gpui-fast. |
| gpui-pre-web → gpui-pre-wgpu | vendor-crates/gpui-pre-web:Cargo.toml:78 | vendor-crates/gpui-pre-web:src/gpui_web.rs:44, vendor-crates/gpui-pre-web:src/platform.rs:19, vendor-crates/gpui-pre-web:src/text_system.rs:11, vendor-crates/gpui-pre-web:src/window.rs:19. Replacement: gpui-fast-wgpu. |
| gpui-pre-wgpu → gpui-pre | vendor-crates/gpui-pre-wgpu:Cargo.toml:81 | vendor-crates/gpui-pre-wgpu:src/cosmic_text_system.rs:7, vendor-crates/gpui-pre-wgpu:src/cosmic_text_system.rs:99, vendor-crates/gpui-pre-wgpu:src/cosmic_text_system.rs:111, vendor-crates/gpui-pre-wgpu:src/cosmic_text_system.rs:112, vendor-crates/gpui-pre-wgpu:src/cosmic_text_system.rs:113, vendor-crates/gpui-pre-wgpu:src/cosmic_text_system.rs:115, vendor-crates/gpui-pre-wgpu:src/cosmic_text_system.rs:385, vendor-crates/gpui-pre-wgpu:src/cosmic_text_system.rs:1010. Replacement: gpui-fast. |
| rustui → gpui-pre-web | crates/rustui/Cargo.toml:28 | crates/rustui/src/runtime/application.rs:31, crates/rustui/src/runtime/application.rs:33, crates/rustui/src/runtime/application.rs:34. Replacement: gpui-fast-web. |

Workspace edges: root `Cargo.toml:47–49` selects Component, Base and Assets. `crates/rustui/Cargo.toml:18–22` consumes the workspace dependencies. The lab links rustui at apps/rustui-lab/Cargo.toml:23 and rustui-playground at line 24. Playground selects rustui at apps/rustui-playground/Cargo.toml:14. For the deferred target, the direct GPUI Pre Web call is `crates/rustui/src/runtime/application.rs:31–35`; preserve backend choice and emoji/CJK fallback when porting.

### DECIDED — Base and Component macros (L-0178)

The following checks used the Base and Component 0.12.0 package trees. Their unconditional dependency blocks match.

```text
$ git show vendor-crates/gpui-base:Cargo.toml | rg -A2 '^\[dependencies.gpui_macros\]'
[dependencies.gpui_macros]
version = "=0.3.15"
package = "gpui-pre-macros"
$ git show vendor-crates/gpui-component:Cargo.toml | rg -A2 '^\[dependencies.gpui_macros\]'
[dependencies.gpui_macros]
version = "=0.3.15"
package = "gpui-pre-macros"
$ git grep -n -w gpui_macros vendor-crates/gpui-base -- '*.rs'
vendor-crates/gpui-base:src/styled.rs:76:    gpui_macros::derive_inspector_reflection
$ git grep -n -w gpui_macros vendor-crates/gpui-component -- '*.rs'
[no output; exit 1]
$ git show vendor-crates/gpui-base:src/styled.rs | sed -n '74,78p'
#[cfg_attr(
    any(feature = "inspector", debug_assertions),
    gpui_macros::derive_inspector_reflection
)]
pub trait StyledExt: Styled + Sized {
$ shasum -a 256 .git/ledger-2a/gpui-{pre,fast}-macros.rs
66fee9b5820f48169cfa9c5ccb591e38c0348ce8e39060fc6bb850351f5ecd5f  .git/ledger-2a/gpui-pre-macros.rs
66fee9b5820f48169cfa9c5ccb591e38c0348ce8e39060fc6bb850351f5ecd5f  .git/ledger-2a/gpui-fast-macros.rs
```

The hashed files are the git blobs at `vendor-crates/gpui-pre-macros:src/derive_inspector_reflection.rs` (0.3.15) and `vendor-crates/gpui-fast-macros:src/derive_inspector_reflection.rs` (0.1.20). `cmp` returned 0.

R-LATEST-0 sets `gpui_macros = { package = "gpui-fast-macros", version = "=0.1.20" }` in Base and Component in the manifest-only commit. Keep the inspector feature mapping unchanged. R-LATEST-0 builds both crates with `--features inspector` and in debug configuration, and tests a reflected StyledExt method through the inspector reflection API.

Applied only the two macro substitutions to local copies of the latest crates in the previously resolved Fast/Kit scratch configuration (including the Assets default-feature change). For every classified ZED-ENGINE name, ran `rustup run 1.100.1 cargo tree --workspace --target <target> --locked --offline -e normal,build,features -i <crate> --no-dedupe`. Missing package names and empty inverse trees are both absent from the selected graph.

| Target | ZED-ENGINE paths after the swap |
| --- | --- |
| aarch64-apple-darwin | 0 |
| x86_64-unknown-linux-gnu | 0 |
| x86_64-pc-windows-msvc | 0 |
| wasm32-unknown-unknown | rustui → gpui-pre-web<br>rustui → gpui-pre-web → gpui-pre<br>rustui → gpui-pre-web → gpui-pre → gpui-pre-macros<br>rustui → gpui-pre-web → gpui-pre-wgpu<br>rustui → gpui-pre-web → gpui-pre-wgpu → gpui-pre<br>rustui → gpui-pre-web → gpui-pre-wgpu → gpui-pre → gpui-pre-macros. Playground and Lab reach the same paths via RustUI. R-LATEST-7 replaces them. |

This is planning evidence, not the gate. The zero-Zed-engine gate is proven by GPUI Fast-only builds and tests: macOS in R-LATEST-0, Linux and Windows in R-LATEST-7, all three again in R-LATEST-V; wasm32 by static dependency graph until MVP.

## Helper dependents

These are normal edges for each default target. The optional bench-metrics helper is required by Fast’s benchmark configuration (vendor-crates/gpui-fast:Cargo.toml:109–112) and the lab’s p2-counters configuration (apps/rustui-lab/Cargo.toml:18–21). Helpers outside these normal graphs have no default-graph dependent in this audit. Preserve the shared helpers Fast requires, and let Cargo retain other non-engine helpers only while required by the final graph.

### aarch64-apple-darwin

| Helper | Direct normal dependents |
| --- | --- |
| gpui-pre-collections | gpui-fast, gpui-fast-apple, gpui-fast-macos |
| gpui-pre-derive-refineable | gpui-pre-refineable |
| gpui-pre-http-client | gpui-fast |
| gpui-pre-refineable | gpui-fast |
| gpui-pre-shared-string | gpui-fast |
| gpui-pre-sum-tree | gpui-base, gpui-component, gpui-fast |
| gpui-pre-util | gpui-fast, gpui-fast-apple, gpui-fast-macos, gpui-pre-collections |
| gpui-pre-ztracing | gpui-pre-sum-tree |
| gpui-pre-ztracing-macro | gpui-pre-ztracing |

### x86_64-unknown-linux-gnu

| Helper | Direct normal dependents |
| --- | --- |
| gpui-pre-collections | gpui-fast, gpui-fast-linux |
| gpui-pre-derive-refineable | gpui-pre-refineable |
| gpui-pre-http-client | gpui-fast, gpui-fast-linux |
| gpui-pre-refineable | gpui-fast |
| gpui-pre-shared-string | gpui-fast |
| gpui-pre-sum-tree | gpui-base, gpui-component, gpui-fast |
| gpui-pre-util | gpui-fast, gpui-fast-linux, gpui-pre-collections |
| gpui-pre-ztracing | gpui-pre-sum-tree |
| gpui-pre-ztracing-macro | gpui-pre-ztracing |

### x86_64-pc-windows-msvc

| Helper | Direct normal dependents |
| --- | --- |
| gpui-pre-collections | gpui-fast, gpui-fast-windows |
| gpui-pre-derive-refineable | gpui-pre-refineable |
| gpui-pre-http-client | gpui-fast |
| gpui-pre-refineable | gpui-fast |
| gpui-pre-shared-string | gpui-fast |
| gpui-pre-sum-tree | gpui-base, gpui-component, gpui-fast |
| gpui-pre-util | gpui-fast, gpui-fast-windows, gpui-pre-collections |
| gpui-pre-ztracing | gpui-pre-sum-tree |
| gpui-pre-ztracing-macro | gpui-pre-ztracing |

### wasm32-unknown-unknown

| Helper | Direct normal dependents |
| --- | --- |
| gpui-pre-collections | gpui-fast, gpui-fast-wgpu, gpui-pre, gpui-pre-wgpu |
| gpui-pre-derive-refineable | gpui-pre-refineable |
| gpui-pre-http-client | gpui-fast, gpui-fast-web, gpui-pre, gpui-pre-web |
| gpui-pre-refineable | gpui-fast, gpui-pre |
| gpui-pre-reqwest | gpui-kit-assets |
| gpui-pre-scheduler | gpui-pre, gpui-pre-web |
| gpui-pre-shared-string | gpui-fast, gpui-pre |
| gpui-pre-sum-tree | gpui-base, gpui-component, gpui-fast, gpui-pre |
| gpui-pre-util | gpui-fast, gpui-fast-wgpu, gpui-pre, gpui-pre-collections, gpui-pre-wgpu |
| gpui-pre-ztracing | gpui-pre-sum-tree |
| gpui-pre-ztracing-macro | gpui-pre-ztracing |

## Feature-loss code audit

Compared the saved gpui-kit-assets variant. Searches covered chrono imports/types, aliases, serde derives and adapters, JSON call sites, AccessKit Action/Role numbering and Enumn uses in crates/, apps/, examples/ and the latest GPUI Fast and Kit source trees in the macOS graph.

| Lost feature | Source evidence | Migration action |
| --- | --- | --- |
| chrono 0.4.45 serde | None found. The preview parses date strings explicitly (apps/rustui-playground/src/stories/compiled_preview_gallery/mod.rs:200–204). RustUI’s date picker uses NaiveDate as a binding value (crates/rustui/src/components/input/date_picker.rs:109,118). Kit’s current date types use jiff. | No RESTORE based on internal code. The public NaiveDate export (crates/rustui/src/prelude.rs:109) and date-picker API still need the calendar/jiff owner decision and consumer tests. |
| accesskit 0.25.2 enumn | Action::n appears in crates/rustui-gpui-fast/src/window/a11y/debug.rs:249, crates/rustui-gpui-fast-apple/src/fast/release_gpui/src/window/a11y/debug.rs:222, crates/rustui-gpui/src/window/a11y/debug.rs:242 and latest gpui-fast src/window/a11y/debug.rs:222. The obsolete engine copy is not in the planned macOS normal graph. | Still enabled for the Fast call: rustui → gpui-fast → accesskit 0.24.1 with enumn (vendor-crates/gpui-fast:Cargo.toml:96–98). No caller requiring accesskit 0.25.2 enumn found on the Fast path. |

RESTORE list: none found. Keep the date API compatibility decision and AccessKit behavior tests in the ledger.

## GPUI Kit Assets 0.12.0

- `build.rs` has no engine feature cfg. Its unconditional main publishes the icon directory and generates IconName and the default embedded collection (build.rs:9–18,54–70,111–120). The published Cargo.toml:17 still declares `links = "gpui-kit-default-icons"`.
- `src/lib.rs:8–9` under gpui-fast aliases `gpui_fast` as `gpui`. Lines 10–11 alias `gpui_fast_platform` for tests only. No item has a gpui-pre cfg. The alternate engine is the optional `gpui` dependency in Cargo.toml:67–70, activated by the gpui-pre feature. The native Assets and AllAssets exports at lib.rs:29–36 are target gated and share the same code.
- Native lookup and listing use AssetSource in `src/native_assets.rs:22–35`, with both bundles registered at lines 41–42. `src/lib.rs:61–81` implements lookup/list for selected icons. Fast retains image load/decode through its own `src/elements/img.rs:594,611` and `src/asset_cache.rs:107,129`. RustUI’s wrapper supplies embedded image bytes through `crates/rustui/src/runtime/application.rs:189–221`; its embedded PNG test is at line 531. Source inspection establishes the path. Rendered equivalence is a later gate.

RustUI source references (including tests and owned package examples). The public wrapper is consumed by Playground at apps/rustui-playground/src/lib.rs:719 and the lab at apps/rustui-lab/src/g0.rs:762. No item exclusive to gpui-pre was found in build.rs or lib.rs.

- `crates/rustui/src/runtime/application.rs:70` — `gpui_kit_assets::icon_assets!(`
- `crates/rustui-gpui-kit-assets/src/lib.rs:22` — `/// use gpui_kit_assets::Assets;`
- `crates/rustui-gpui-kit-assets/build.rs:102` — `"/// Use the public `gpui_kit_assets::IconName` API instead.\n",`
- `crates/rustui-gpui-kit-assets/tests/icons.rs:7` — `use gpui_kit_assets::{AllAssets, Assets, IconName};`
- `crates/rustui-gpui-kit-assets/tests/icons.rs:33` — `gpui_kit_assets::icon_assets!(SelectedAssets, [Search, Check]);`
- `crates/rustui-gpui-kit-assets/tests/icons.rs:52` — `gpui_kit_assets::icon_assets!(pub EmptyAssets, []);`
- `crates/rustui-gpui-kit-assets/examples/full_assets.rs:15` — `std::hint::black_box(gpui_kit_assets::AllAssets.load(&path).unwrap().unwrap()).len()`
- `crates/rustui-gpui-kit-assets/examples/extra_assets.rs:8` — `gpui_kit_assets::icon_assets!(`
- `crates/rustui-gpui-kit-assets/examples/extra_assets.rs:31` — `gpui_kit_assets::Assets.load(path)`
- `crates/rustui-gpui-kit-assets/examples/extra_assets.rs:34` — `let mut paths = gpui_kit_assets::Assets.list(path)?;`
- `crates/rustui-gpui-kit-assets/examples/extra_assets.rs:46` — `.unwrap_or_else(|| gpui_kit_assets::IconName::Accessibility.path().to_string());`
- `crates/rustui-gpui-kit-assets/examples/selected_assets.rs:5` — `gpui_kit_assets::icon_assets!(AppAssets, [Search, Check]);`
- `crates/rustui-gpui-component/src/icon.rs:9` — `pub use gpui_kit_assets::IconNamed;`
- `crates/rustui-gpui-component/src/icon.rs:16` — `/// For the complete Lucide catalog, use `gpui_kit_assets::IconName`.`
- `crates/rustui-gpui-component/src/icon.rs:22` — `impl From<IconName> for gpui_kit_assets::IconName {`
- `crates/rustui-gpui-component/src/icon.rs:38` — `gpui_kit_assets::__component_icon_names!(component_icon_names);`
- `crates/rustui-gpui-component/src/icon.rs:65` — `/// Component view construction for the shared `gpui_kit_assets::IconName`.`
- `crates/rustui-gpui-component/src/icon.rs:71` — `impl IconNameExt for gpui_kit_assets::IconName {`
- `crates/rustui-gpui-component/src/native_menu/mod.rs:467` — `let image = resolve_icon_image(&icon, &gpui_kit_assets::Assets)`

## Implementation rule

R-LATEST-0 applies the gpui-kit-assets configuration, explicitly enables every RESTORE feature, then proves no lost function (full check.sh, Playground stories rendered, side-by-side icon and image screenshots light and dark, accessibility tests), records before/after graphs in the ledger, and adds a scripts/check.sh check that fails if any ZED-ENGINE crate appears in the default macOS graph. R-LATEST-7 replaces the remaining ZED-ENGINE crates on other platforms with their GPUI Fast equivalents. HELPER crates are not checked by name.

## Vendor graph changes

Directory identities use the actual vendor tree and the scratch lock, retaining the cosmic-text path package. Resolution can keep inactive registry identities in Cargo.lock. The final source migration must recompute vendor contents from its actual manifest.

| Family | Add | Remove |
| --- | --- | --- |
| Fast | 10 | 9 |
| Kit | 4 | 5 |
| ZED-ENGINE | 6 | 10 |
| HELPER | 11 | 13 |
| Other | 17 | 164 |
