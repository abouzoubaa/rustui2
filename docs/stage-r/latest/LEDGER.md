# R-LATEST migration ledger, part 1

Each row is a proposed migration item. A dependency path overlap is a review lead. Only a diff establishing the same behaviour can earn likely-solved-upstream. No item is closed. R-LATEST-1 inventories group iii. Each migration batch inventories the group iv callers it touches and proves its baseline tests. Batch labels are routing proposals based on each patch’s own source hunks and implementation purpose. Shared-file attribution identifies coverage only. It does not confer the optimization labels of other patches in the file. Preserve each behaviour until the baseline and port tests establish its disposition.

JSON lists in the CSV store duplicate paths, package-relative paths (including both rename endpoints), and overlapping upstream commits. A verified test identity is attached only when provenance names it and its exact name appeared in the green check output.

## Coverage checks

| Group | Items | NOT FOUND purposes | likely-solved-upstream | unverified |
| --- | ---: | ---: | ---: | ---: |
| dep | 35 | 0 | 0 | 35 |
| i | 148 | 0 | 0 | 148 |
| ii | 2 | 0 | 0 | 2 |
| iii | 39 | 0 | 0 | 39 |
| iv | 12 | 0 | 0 | 12 |

All 187 approved patch paths occur exactly once: 148 SHA-256 groups and 39 extra duplicate paths. All 314 changed Rust files are covered below. Initial group ii coverage counted files in the v0.6.0 crate map. L-0179 records a source adaptation in the newly imported macro.

## Macro replacement

L-0178 records the DECIDED Base and Component macro swap in R-LATEST-0. The R-LATEST-1 debug fixture built Base and Component with inspector enabled. Both StyledExt invocation and reflected doc spacing passed. Full migration acceptance remains open. See [the dependency audit](FAST-KIT-ONLY.md#decided--base-and-component-macros-l-0178).

The owner adopted Kit’s minimum-relative slider steps on 3 December 2026 (L-0046). With minimum 5 and step 10, SetValue(37) returned 40 at v0.6.0 and returns 35 on latest. The native test independently checks drag, keyboard and accessibility.

## R-LATEST-2 and R-LATEST-3

[Rendering evidence](RENDERING.md) records the tagged A/A qualification failure, native pixel proofs, shadow comparison and Stage G port status. The native Stage G proofs cover L-0119–L-0125, L-0128–L-0135 and L-0156. All 15 scroll traces and five Kit editor traces matched full redraws on both versions. L-0102 retains the plain CoreText hit-test discrepancy. L-0202 retains the 40-view idle budget. Each performance item stays unverified pending matched measurements.

Round 2 separates whole-renderer results by scene from single-area interventions. Only a controlled per-area comparison and passing behavior and visual tests can close that area as a verified upstream equivalent. The tagged warmup matched all 1,873 shown drawables. Two of the foundation’s 2,390 shown drawables lacked an independent display-frame match. A/A and A/B stayed unscored. All 18 rendering-batch rows remain unverified. L-0102 belongs to R-LATEST-4. L-0118 and L-0144 also track the optional motion diagnostic’s missing coalescing query. [Display-sync qualifications](RENDERING.md#round-2-qualification) · [Open cases](KNOWN-FAILURES.md)

L-0118, L-0126, L-0127, L-0138, L-0144, L-0146 and L-0155 retain six mandatory R-LATEST-3 cases. Each name below maps to its full test and ledger IDs in [the source-failure table](KNOWN-FAILURES.md#mandatory-r-latest-3-release-source-acceptance).

- `test_exact_pool_and_scope_tests_and_default_off`
- `test_candidate_surface_coalescing_state`
- `test_cpu_admission_precedes_all_runtime_scene_builds`
- `test_draw_first_is_queued_after_local_edit_before_legacy_effects`
- `test_runtime_selection_and_generation_safe_handoff`
- `test_order_source_drain_dirty_retry_and_legacy_capacity`

R-LATEST-3 exercises the actual Fast 0.1.20 ordering, admission, handoff and coalescing paths alongside the immutable v0.6.0 controls. All six historical controls passed on the tag during R-LATEST-2. Their commands are in the CSV. Their live equivalents must pass on 0.1.20.

### R-LATEST-3 scheduling on Fast 0.1.20

| Items | Current implementation | Behavior exercised |
|---|---|---|
| L-0127 | Fast’s NSView CADisplayLink on macOS 14 or later with the selector available. CVDisplayLink below 14 or with the explicit legacy switch. RustUI’s optional frame-ahead gate follows the command buffer generation. | Runtime selection, stale completions and handoff |
| L-0118, L-0146 | Per-surface scene versions, drawable capacity, dirty retry and CPU admission before ordinary and immediate scene builds | Surface coalescing, present order and CPU admission |
| L-0138, L-0143 | Drawable release wakes queued work. The outer native event releases the scheduling callback on GPUI’s foreground executor. | Pool slots, nested scopes, native wake coalescing and default-off control |
| L-0126, L-0155 | Kit queues the local edit before ordinary effects. Fast draws after the editor borrow ends. Component validates the edit revision and snapshot text before publishing highlights and folds. | Draw-first ordering and `stale_worker_cannot_publish_syntax_or_folds` |
| L-0140 | On direct frames Fast prepares its native tile/instance data before taking the drawable. Retained/partial work still uses the actual acquired size. | Metal pre-acquisition output compared byte for byte with the ordinary path |
| L-0144 | Synchronized drawable presentation timestamps feed the optional per-window phase clock. Screen changes invalidate old generations. | Refresh-slot boundary, generation and newest-input checks |
| L-0230–L-0232 | The deterministic Lab drives the same per-surface admission calculation as the live renderer. | Nine workloads plus their injected-operation controls |

The six named G5 tests run against the tag and current implementation. The optional motion diagnostic reads the live coalescing switch. These rows remain unverified until each has a controlled comparison and passing behavior evidence. Both builds qualified in warmup. Four observed timing violations on the tagged scroll A/A retry stopped measurement. The combined result and the 14.4 ms typing-to-screen gate are tracked in [Rendering](RENDERING.md#r-latest-3-combined-measurement).

## Classification examples

- L-0033 and L-0099 add read-only and sort semantics to the accessibility tree. L-0039 adds disabled state and validation descriptions. Each goes to R-LATEST-5 with accessibility tests.
- L-0048 fixes row-local bidirectional geometry. Its text behavior belongs in R-LATEST-4. The file overlaps latency changes from other patches.
- L-0078–L-0080 cover native anchored popup placement, teardown and first-frame deferral. The first two go to the widget batch. The deferral belongs with frame scheduling and carries no display-sync label.
- L-0126 adds completed-edit draw-first scheduling. L-0155 wires the editor into that scheduling, so their G5 tests belong in their respective core and editor batches.
- L-0154 caches empty injection results. L-0166–L-0167 change the Enter strategy. Their L9 and Enter cheap-first metrics remain separate.

## Group ii file coverage

| Changed Rust file | Ledger items |
| --- | --- |
| `crates/rustui-gpui-base/src/calendar.rs` | L-0034, L-0049, L-0050, L-0051, L-0177 |
| `crates/rustui-gpui-base/src/input/base/element.rs` | L-0076, L-0156, L-0159, L-0165, L-0168, L-0173, L-0175 |
| `crates/rustui-gpui-base/src/input/base/layout.rs` | L-0173 |
| `crates/rustui-gpui-base/src/input/base/prepaint_reuse.rs` | L-0156, L-0157, L-0173 |
| `crates/rustui-gpui-base/src/input/base/state.rs` | L-0039, L-0155, L-0156, L-0158, L-0159, L-0161, L-0162, L-0166, L-0167, L-0168, L-0173, L-0175, L-0177 |
| `crates/rustui-gpui-base/src/input/base/tab_stops.rs` | L-0095, L-0096, L-0102 |
| `crates/rustui-gpui-base/src/input/editor/display_map/inline_line.rs` | L-0173 |
| `crates/rustui-gpui-base/src/input/editor/display_map/text_wrapper.rs` | L-0168, L-0173 |
| `crates/rustui-gpui-base/src/input/editor/highlighting.rs` | L-0076 |
| `crates/rustui-gpui-base/src/input/mod.rs` | L-0157, L-0168, L-0173, L-0175 |
| `crates/rustui-gpui-base/src/resizable/panel.rs` | L-0041, L-0042, L-0177 |
| `crates/rustui-gpui-base/src/scroll_bounce.rs` | L-0043, L-0177 |
| `crates/rustui-gpui-base/src/slider.rs` | L-0044, L-0045, L-0046, L-0047, L-0177 |
| `crates/rustui-gpui-base/src/text/inline.rs` | L-0102 |
| `crates/rustui-gpui-base/src/toolbar.rs` | L-0084, L-0177 |
| `crates/rustui-gpui-base/src/tree.rs` | L-0066, L-0085, L-0087, L-0088, L-0091, L-0177 |
| `crates/rustui-gpui-component/src/dialog/dialog.rs` | L-0105 |
| `crates/rustui-gpui-component/src/diff/state.rs` | L-0068 |
| `crates/rustui-gpui-component/src/highlighter/draw_first_background.rs` | L-0161, L-0162, L-0163, L-0164, L-0165, L-0170, L-0171 |
| `crates/rustui-gpui-component/src/highlighter/draw_first_cache.rs` | L-0161, L-0162, L-0163, L-0170 |
| `crates/rustui-gpui-component/src/highlighter/draw_first_folds.rs` | L-0169, L-0170, L-0171, L-0172 |
| `crates/rustui-gpui-component/src/highlighter/highlighter.rs` | L-0068, L-0154, L-0161, L-0162, L-0163, L-0164, L-0171 |
| `crates/rustui-gpui-component/src/highlighter/input_adapter.rs` | L-0155, L-0157, L-0160, L-0161, L-0162, L-0163, L-0164, L-0165, L-0168, L-0170, L-0171, L-0175 |
| `crates/rustui-gpui-component/src/highlighter/rust_empty.rs` | L-0154, L-0157, L-0161, L-0164 |
| `crates/rustui-gpui-component/src/highlighter/rust_empty_tests.rs` | L-0154 |
| `crates/rustui-gpui-component/src/highlighter/rust_injection_ranges.rs` | L-0157, L-0164 |
| `crates/rustui-gpui-component/src/input/input.rs` | L-0039, L-0076 |
| `crates/rustui-gpui-component/src/input/mod.rs` | L-0167 |
| `crates/rustui-gpui-component/src/input/syntax_context.rs` | L-0070, L-0167 |
| `crates/rustui-gpui-component/src/lib.rs` | L-0105 |
| `crates/rustui-gpui-component/src/list/list.rs` | L-0058, L-0081, L-0177 |
| `crates/rustui-gpui-component/src/menu/dropdown_menu.rs` | L-0092, L-0177 |
| `crates/rustui-gpui-component/src/menu/menu_item.rs` | L-0093 |
| `crates/rustui-gpui-component/src/menu/popup_menu.rs` | L-0057, L-0094, L-0177 |
| `crates/rustui-gpui-component/src/root.rs` | L-0105, L-0115 |
| `crates/rustui-gpui-component/src/searchable_list/adapter.rs` | L-0058 |
| `crates/rustui-gpui-component/src/searchable_list/item.rs` | L-0058 |
| `crates/rustui-gpui-component/src/select.rs` | L-0059, L-0060, L-0061, L-0062, L-0063, L-0177 |
| `crates/rustui-gpui-component/src/sheet.rs` | L-0104, L-0177 |
| `crates/rustui-gpui-component/src/sidebar/menu.rs` | L-0064 |
| `crates/rustui-gpui-component/src/table/data_table.rs` | L-0065 |
| `crates/rustui-gpui-component/src/table/state.rs` | L-0065 |
| `crates/rustui-gpui-component/src/time/calendar.rs` | L-0051, L-0052, L-0177 |
| `crates/rustui-gpui-component/src/time/date_picker.rs` | L-0049, L-0051, L-0053, L-0054, L-0055, L-0177 |
| `crates/rustui-gpui-component/src/toolbar.rs` | L-0084 |
| `crates/rustui-gpui-component/src/tree.rs` | L-0066, L-0177 |
| `crates/rustui-gpui-component/src/window_ext.rs` | L-0105 |
| `crates/rustui-gpui-fast-apple/src/display_link.rs` | L-0151 |
| `crates/rustui-gpui-fast-apple/src/fast/composition.rs` | L-0128 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/allocation_probe.rs` | L-0134, L-0135 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/budget.rs` | L-0128, L-0151 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/cpu.rs` | L-0129 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/diagnosis.rs` | L-0151, L-0152 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/encode.rs` | L-0129 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/frame.rs` | L-0119, L-0120, L-0125, L-0151, L-0152 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/frame/backoff.rs` | L-0129 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/frame/proof.rs` | L-0119, L-0120, L-0123, L-0125, L-0128, L-0129, L-0131, L-0132, L-0134, L-0135, L-0140 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/frame/proof/backoff.rs` | L-0129 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/frame/proof/policy.rs` | L-0129 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/frame/proof/scroll.rs` | L-0122, L-0123 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/inputs.rs` | L-0121, L-0125 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/log.rs` | L-0129, L-0135 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/metrics.rs` | L-0151 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/mod.rs` | L-0151, L-0153 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/order_probe.rs` | L-0130, L-0131 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/partial.rs` | L-0120 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/plan.rs` | L-0121, L-0129, L-0151, L-0152, L-0153 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/plan/cache.rs` | L-0129, L-0132, L-0134, L-0135 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/plan/declared.rs` | L-0123, L-0135 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/plan/fixed.rs` | L-0129, L-0151, L-0152 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/plan/hover_order.rs` | L-0131 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/plan/scroll.rs` | L-0122, L-0123 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/plan/scroll_declared.rs` | L-0122 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/plan/views.rs` | L-0134, L-0135 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/retained.rs` | L-0119, L-0151 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/ring.rs` | L-0135 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/shaders.rs` | L-0120, L-0124, L-0151 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/shift.rs` | L-0122, L-0123, L-0151, L-0153 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/verify.rs` | L-0125, L-0129, L-0135, L-0151, L-0153 |
| `crates/rustui-gpui-fast-apple/src/fast/damage/view_sizes.rs` | L-0133, L-0135 |
| `crates/rustui-gpui-fast-apple/src/fast/frame_pacing.rs` | L-0127, L-0151, L-0152 |
| `crates/rustui-gpui-fast-apple/src/fast/immediate_present.rs` | L-0138, L-0146, L-0151, L-0152, L-0153 |
| `crates/rustui-gpui-fast-apple/src/fast/late_drawable.rs` | L-0136, L-0140 |
| `crates/rustui-gpui-fast-apple/src/fast/layers/fixtures/occluders.rs` | L-0153 |
| `crates/rustui-gpui-fast-apple/src/fast/layers/fixtures/rounded_clip.rs` | L-0153 |
| `crates/rustui-gpui-fast-apple/src/fast/layers/tests.rs` | L-0153 |
| `crates/rustui-gpui-fast-apple/src/fast/mod.rs` | L-0151 |
| `crates/rustui-gpui-fast-apple/src/fast/paths.rs` | L-0151 |
| `crates/rustui-gpui-fast-apple/src/fast/present_order.rs` | L-0144, L-0146, L-0148, L-0151, L-0153 |
| `crates/rustui-gpui-fast-apple/src/fast/presented.rs` | L-0151 |
| `crates/rustui-gpui-fast-apple/src/fast/rounded_clip.rs` | L-0121, L-0123 |
| `crates/rustui-gpui-fast-apple/src/metal_atlas.rs` | L-0121 |
| `crates/rustui-gpui-fast-apple/src/metal_renderer.rs` | L-0151 |
| `crates/rustui-gpui-fast-macos/src/display_link.rs` | L-0127, L-0152, L-0153 |
| `crates/rustui-gpui-fast-macos/src/fast/composition.rs` | L-0136, L-0145, L-0146 |
| `crates/rustui-gpui-fast-macos/src/fast/display_sync.rs` | L-0136 |
| `crates/rustui-gpui-fast-macos/src/fast/frame_pacing.rs` | L-0127, L-0144, L-0151, L-0152 |
| `crates/rustui-gpui-fast-macos/src/fast/immediate_present.rs` | L-0138 |
| `crates/rustui-gpui-fast-macos/src/fast/mod.rs` | L-0151, L-0153 |
| `crates/rustui-gpui-fast-macos/src/fast/present_order.rs` | L-0146 |
| `crates/rustui-gpui-fast-macos/src/platform.rs` | L-0078, L-0143 |
| `crates/rustui-gpui-fast-macos/src/window.rs` | L-0078, L-0079, L-0080, L-0150, L-0151 |
| `crates/rustui-gpui-fast/src/app.rs` | L-0126 |
| `crates/rustui-gpui-fast/src/app/test_context.rs` | L-0078, L-0083, L-0135, L-0151, L-0153 |
| `crates/rustui-gpui-fast/src/elements/div.rs` | L-0033, L-0072, L-0086, L-0123, L-0135 |
| `crates/rustui-gpui-fast/src/elements/uniform_list.rs` | L-0122, L-0149, L-0151, L-0152 |
| `crates/rustui-gpui-fast/src/fast/a11y.rs` | L-0082 |
| `crates/rustui-gpui-fast/src/fast/change_present.rs` | L-0118, L-0136, L-0139, L-0143, L-0145, L-0151, L-0152, L-0153 |
| `crates/rustui-gpui-fast/src/fast/damage/declared.rs` | L-0135, L-0151 |
| `crates/rustui-gpui-fast/src/fast/damage/mod.rs` | L-0123, L-0129, L-0135 |
| `crates/rustui-gpui-fast/src/fast/damage/replay.rs` | L-0122, L-0123, L-0129, L-0130, L-0133, L-0134, L-0135 |
| `crates/rustui-gpui-fast/src/fast/damage/scroll.rs` | L-0122, L-0123 |
| `crates/rustui-gpui-fast/src/fast/edit_present.rs` | L-0126, L-0136, L-0143, L-0151 |
| `crates/rustui-gpui-fast/src/fast/frame_pacing.rs` | L-0127, L-0152 |
| `crates/rustui-gpui-fast/src/fast/frame_recorder.rs` | L-0117, L-0135, L-0151 |
| `crates/rustui-gpui-fast/src/fast/g5_profile.rs` | L-0136, L-0137, L-0153 |
| `crates/rustui-gpui-fast/src/fast/glyphs.rs` | L-0131 |
| `crates/rustui-gpui-fast/src/fast/immediate_present.rs` | L-0118, L-0126, L-0127, L-0136, L-0138, L-0139, L-0143, L-0145, L-0146, L-0151 |
| `crates/rustui-gpui-fast/src/fast/interactivity.rs` | L-0033, L-0086 |
| `crates/rustui-gpui-fast/src/fast/latency_breakdown.rs` | L-0151, L-0152 |
| `crates/rustui-gpui-fast/src/fast/mod.rs` | L-0117, L-0147, L-0151 |
| `crates/rustui-gpui-fast/src/fast/native_scheduler.rs` | L-0136, L-0139, L-0143 |
| `crates/rustui-gpui-fast/src/fast/owner_present.rs` | L-0141, L-0142 |
| `crates/rustui-gpui-fast/src/fast/present_hint.rs` | L-0119, L-0147 |
| `crates/rustui-gpui-fast/src/fast/present_order.rs` | L-0118, L-0146, L-0151, L-0153 |
| `crates/rustui-gpui-fast/src/fast/rounded_clip_scene.rs` | L-0129 |
| `crates/rustui-gpui-fast/src/fast/tab_stop.rs` | L-0098 |
| `crates/rustui-gpui-fast/src/gpui.rs` | L-0119, L-0147, L-0151, L-0153 |
| `crates/rustui-gpui-fast/src/key_dispatch.rs` | L-0097 |
| `crates/rustui-gpui-fast/src/platform.rs` | L-0048, L-0078, L-0127, L-0138, L-0145, L-0146 |
| `crates/rustui-gpui-fast/src/platform/test/window.rs` | L-0078 |
| `crates/rustui-gpui-fast/src/scene.rs` | L-0129 |
| `crates/rustui-gpui-fast/src/subscription.rs` | L-0141 |
| `crates/rustui-gpui-fast/src/text_system/line.rs` | L-0048 |
| `crates/rustui-gpui-fast/src/text_system/line_layout.rs` | L-0048 |
| `crates/rustui-gpui-fast/src/window.rs` | L-0074, L-0075, L-0078, L-0097, L-0098, L-0117, L-0147, L-0151 |
| `crates/rustui-gpui-fast/src/window/a11y.rs` | L-0072 |
| `crates/rustui-gpui-fast/src/window/a11y/debug.rs` | L-0033, L-0073, L-0153 |
| `crates/rustui-gpui-web/src/ime_mirror.rs` | L-0111 |
| `crates/rustui-gpui-web/src/run_replacements.rs` | L-0102 |
| `crates/rustui-gpui-web/src/text_system.rs` | L-0103 |
| `crates/rustui-gpui-web/src/window.rs` | L-0111 |
| `crates/rustui-gpui-wgpu/src/cosmic_text_system.rs` | L-0102, L-0103 |
| `crates/rustui-gpui-windows/src/direct_write.rs` | L-0102 |
| `crates/rustui-gpui/src/app/test_context.rs` | L-0106, L-0177 |
| `crates/rustui-gpui/src/elements/div.rs` | L-0099, L-0112, L-0113, L-0177 |
| `crates/rustui-gpui/src/key_dispatch.rs` | L-0115 |
| `crates/rustui-gpui/src/platform.rs` | L-0102, L-0103, L-0106, L-0177 |
| `crates/rustui-gpui/src/platform/test/window.rs` | L-0106, L-0110 |
| `crates/rustui-gpui/src/tab_stop.rs` | L-0116 |
| `crates/rustui-gpui/src/text_system/line.rs` | L-0102, L-0103 |
| `crates/rustui-gpui/src/text_system/line_layout.rs` | L-0102, L-0103 |
| `crates/rustui-gpui/src/window.rs` | L-0106, L-0111, L-0115, L-0116, L-0177 |
| `crates/rustui-gpui/src/window/a11y.rs` | L-0101 |
| `crates/rustui-gpui/src/window/a11y/debug.rs` | L-0099, L-0100, L-0114, L-0177 |
| `vendor/gpui-base-0.9.1/src/calendar.rs` | L-0034, L-0049, L-0050, L-0051, L-0177 |
| `vendor/gpui-base-0.9.1/src/input/base/element.rs` | L-0076, L-0156, L-0159, L-0165, L-0168, L-0173, L-0175 |
| `vendor/gpui-base-0.9.1/src/input/base/layout.rs` | L-0173 |
| `vendor/gpui-base-0.9.1/src/input/base/prepaint_reuse.rs` | L-0156, L-0157, L-0173 |
| `vendor/gpui-base-0.9.1/src/input/base/state.rs` | L-0039, L-0155, L-0156, L-0158, L-0159, L-0161, L-0162, L-0166, L-0167, L-0168, L-0173, L-0175, L-0177 |
| `vendor/gpui-base-0.9.1/src/input/base/tab_stops.rs` | L-0095, L-0096, L-0102 |
| `vendor/gpui-base-0.9.1/src/input/editor/display_map/inline_line.rs` | L-0173 |
| `vendor/gpui-base-0.9.1/src/input/editor/display_map/text_wrapper.rs` | L-0168, L-0173 |
| `vendor/gpui-base-0.9.1/src/input/editor/highlighting.rs` | L-0076 |
| `vendor/gpui-base-0.9.1/src/input/mod.rs` | L-0157, L-0168, L-0173, L-0175 |
| `vendor/gpui-base-0.9.1/src/resizable/panel.rs` | L-0041, L-0042, L-0177 |
| `vendor/gpui-base-0.9.1/src/slider.rs` | L-0044, L-0045, L-0046, L-0047, L-0177 |
| `vendor/gpui-base-0.9.1/src/text/inline.rs` | L-0102 |
| `vendor/gpui-base-0.9.1/src/toolbar.rs` | L-0084, L-0177 |
| `vendor/gpui-base-0.9.1/src/tree.rs` | L-0066, L-0085, L-0087, L-0088, L-0091, L-0177 |
| `vendor/gpui-component-0.9.1/src/dialog/dialog.rs` | L-0105 |
| `vendor/gpui-component-0.9.1/src/diff/state.rs` | L-0068 |
| `vendor/gpui-component-0.9.1/src/highlighter/draw_first_background.rs` | L-0161, L-0162, L-0163, L-0164, L-0165, L-0170, L-0171 |
| `vendor/gpui-component-0.9.1/src/highlighter/draw_first_cache.rs` | L-0161, L-0162, L-0163, L-0170 |
| `vendor/gpui-component-0.9.1/src/highlighter/draw_first_folds.rs` | L-0169, L-0170, L-0171, L-0172 |
| `vendor/gpui-component-0.9.1/src/highlighter/highlighter.rs` | L-0068, L-0154, L-0161, L-0162, L-0163, L-0164, L-0171 |
| `vendor/gpui-component-0.9.1/src/highlighter/input_adapter.rs` | L-0155, L-0157, L-0160, L-0161, L-0162, L-0163, L-0164, L-0165, L-0168, L-0170, L-0171, L-0175 |
| `vendor/gpui-component-0.9.1/src/highlighter/rust_empty.rs` | L-0154, L-0157, L-0161, L-0164 |
| `vendor/gpui-component-0.9.1/src/highlighter/rust_empty_tests.rs` | L-0154 |
| `vendor/gpui-component-0.9.1/src/highlighter/rust_injection_ranges.rs` | L-0157, L-0164 |
| `vendor/gpui-component-0.9.1/src/input/input.rs` | L-0039, L-0076 |
| `vendor/gpui-component-0.9.1/src/input/mod.rs` | L-0167 |
| `vendor/gpui-component-0.9.1/src/input/syntax_context.rs` | L-0070, L-0167 |
| `vendor/gpui-component-0.9.1/src/lib.rs` | L-0105 |
| `vendor/gpui-component-0.9.1/src/list/list.rs` | L-0058, L-0081, L-0177 |
| `vendor/gpui-component-0.9.1/src/menu/dropdown_menu.rs` | L-0092, L-0177 |
| `vendor/gpui-component-0.9.1/src/menu/menu_item.rs` | L-0093 |
| `vendor/gpui-component-0.9.1/src/menu/popup_menu.rs` | L-0057, L-0094, L-0177 |
| `vendor/gpui-component-0.9.1/src/root.rs` | L-0105, L-0115 |
| `vendor/gpui-component-0.9.1/src/searchable_list/adapter.rs` | L-0058 |
| `vendor/gpui-component-0.9.1/src/searchable_list/item.rs` | L-0058 |
| `vendor/gpui-component-0.9.1/src/select.rs` | L-0059, L-0060, L-0061, L-0062, L-0063, L-0177 |
| `vendor/gpui-component-0.9.1/src/sheet.rs` | L-0104, L-0177 |
| `vendor/gpui-component-0.9.1/src/sidebar/menu.rs` | L-0064 |
| `vendor/gpui-component-0.9.1/src/table/data_table.rs` | L-0065 |
| `vendor/gpui-component-0.9.1/src/table/state.rs` | L-0065 |
| `vendor/gpui-component-0.9.1/src/time/calendar.rs` | L-0051, L-0052, L-0177 |
| `vendor/gpui-component-0.9.1/src/time/date_picker.rs` | L-0049, L-0051, L-0053, L-0054, L-0055, L-0177 |
| `vendor/gpui-component-0.9.1/src/toolbar.rs` | L-0084 |
| `vendor/gpui-component-0.9.1/src/tree.rs` | L-0066, L-0177 |
| `vendor/gpui-component-0.9.1/src/window_ext.rs` | L-0105 |
| `vendor/gpui-fast-0.1.14/src/app.rs` | L-0126 |
| `vendor/gpui-fast-0.1.14/src/app/test_context.rs` | L-0078, L-0083, L-0135, L-0151, L-0153 |
| `vendor/gpui-fast-0.1.14/src/elements/div.rs` | L-0033, L-0072, L-0086, L-0123, L-0135 |
| `vendor/gpui-fast-0.1.14/src/elements/uniform_list.rs` | L-0122, L-0149, L-0151, L-0152 |
| `vendor/gpui-fast-0.1.14/src/fast/a11y.rs` | L-0082 |
| `vendor/gpui-fast-0.1.14/src/fast/change_present.rs` | L-0118, L-0136, L-0139, L-0143, L-0145, L-0151, L-0152, L-0153 |
| `vendor/gpui-fast-0.1.14/src/fast/damage/declared.rs` | L-0135, L-0151 |
| `vendor/gpui-fast-0.1.14/src/fast/damage/mod.rs` | L-0123, L-0129, L-0135 |
| `vendor/gpui-fast-0.1.14/src/fast/damage/replay.rs` | L-0122, L-0123, L-0129, L-0130, L-0133, L-0134, L-0135 |
| `vendor/gpui-fast-0.1.14/src/fast/damage/scroll.rs` | L-0122, L-0123 |
| `vendor/gpui-fast-0.1.14/src/fast/edit_present.rs` | L-0126, L-0136, L-0143, L-0151 |
| `vendor/gpui-fast-0.1.14/src/fast/frame_pacing.rs` | L-0127, L-0152 |
| `vendor/gpui-fast-0.1.14/src/fast/frame_recorder.rs` | L-0117, L-0135, L-0151 |
| `vendor/gpui-fast-0.1.14/src/fast/g5_profile.rs` | L-0136, L-0137, L-0153 |
| `vendor/gpui-fast-0.1.14/src/fast/glyphs.rs` | L-0131 |
| `vendor/gpui-fast-0.1.14/src/fast/immediate_present.rs` | L-0118, L-0126, L-0127, L-0136, L-0138, L-0139, L-0143, L-0145, L-0146, L-0151 |
| `vendor/gpui-fast-0.1.14/src/fast/interactivity.rs` | L-0033, L-0086 |
| `vendor/gpui-fast-0.1.14/src/fast/latency_breakdown.rs` | L-0151, L-0152 |
| `vendor/gpui-fast-0.1.14/src/fast/mod.rs` | L-0117, L-0147, L-0151 |
| `vendor/gpui-fast-0.1.14/src/fast/native_scheduler.rs` | L-0136, L-0139, L-0143 |
| `vendor/gpui-fast-0.1.14/src/fast/owner_present.rs` | L-0141, L-0142 |
| `vendor/gpui-fast-0.1.14/src/fast/present_hint.rs` | L-0119, L-0147 |
| `vendor/gpui-fast-0.1.14/src/fast/present_order.rs` | L-0118, L-0146, L-0151, L-0153 |
| `vendor/gpui-fast-0.1.14/src/fast/rounded_clip_scene.rs` | L-0129 |
| `vendor/gpui-fast-0.1.14/src/fast/tab_stop.rs` | L-0098 |
| `vendor/gpui-fast-0.1.14/src/gpui.rs` | L-0119, L-0147, L-0151, L-0153 |
| `vendor/gpui-fast-0.1.14/src/key_dispatch.rs` | L-0097 |
| `vendor/gpui-fast-0.1.14/src/platform.rs` | L-0048, L-0078, L-0127, L-0138, L-0145, L-0146 |
| `vendor/gpui-fast-0.1.14/src/platform/test/window.rs` | L-0078 |
| `vendor/gpui-fast-0.1.14/src/scene.rs` | L-0129 |
| `vendor/gpui-fast-0.1.14/src/subscription.rs` | L-0141 |
| `vendor/gpui-fast-0.1.14/src/text_system/line.rs` | L-0048 |
| `vendor/gpui-fast-0.1.14/src/text_system/line_layout.rs` | L-0048 |
| `vendor/gpui-fast-0.1.14/src/window.rs` | L-0074, L-0075, L-0078, L-0097, L-0098, L-0117, L-0147, L-0151 |
| `vendor/gpui-fast-0.1.14/src/window/a11y.rs` | L-0072 |
| `vendor/gpui-fast-0.1.14/src/window/a11y/debug.rs` | L-0033, L-0073, L-0153 |
| `vendor/gpui-fast-apple-0.1.14/src/display_link.rs` | L-0151 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/composition.rs` | L-0128 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/allocation_probe.rs` | L-0134, L-0135 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/budget.rs` | L-0128, L-0151 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/cpu.rs` | L-0129 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/diagnosis.rs` | L-0151, L-0152 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/encode.rs` | L-0129 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/frame.rs` | L-0119, L-0120, L-0125, L-0151, L-0152 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/frame/backoff.rs` | L-0129 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/frame/proof.rs` | L-0119, L-0120, L-0123, L-0125, L-0128, L-0129, L-0131, L-0132, L-0134, L-0135, L-0140 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/frame/proof/backoff.rs` | L-0129 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/frame/proof/policy.rs` | L-0129 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/frame/proof/scroll.rs` | L-0122, L-0123 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/inputs.rs` | L-0121, L-0125 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/log.rs` | L-0129, L-0135 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/metrics.rs` | L-0151 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/mod.rs` | L-0151, L-0153 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/order_probe.rs` | L-0130, L-0131 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/partial.rs` | L-0120 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan.rs` | L-0121, L-0129, L-0151, L-0152, L-0153 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan/cache.rs` | L-0129, L-0132, L-0134, L-0135 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan/declared.rs` | L-0123, L-0135 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan/fixed.rs` | L-0129, L-0151, L-0152 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan/hover_order.rs` | L-0131 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan/scroll.rs` | L-0122, L-0123 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan/scroll_declared.rs` | L-0122 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/plan/views.rs` | L-0134, L-0135 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/retained.rs` | L-0119, L-0151 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/ring.rs` | L-0135 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/shaders.rs` | L-0120, L-0124, L-0151 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/shift.rs` | L-0122, L-0123, L-0151, L-0153 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/verify.rs` | L-0125, L-0129, L-0135, L-0151, L-0153 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/damage/view_sizes.rs` | L-0133, L-0135 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/frame_pacing.rs` | L-0127, L-0151, L-0152 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/immediate_present.rs` | L-0138, L-0146, L-0151, L-0152, L-0153 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/late_drawable.rs` | L-0136, L-0140 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/layers/fixtures/occluders.rs` | L-0153 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/layers/fixtures/rounded_clip.rs` | L-0153 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/layers/tests.rs` | L-0153 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/mod.rs` | L-0151 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/paths.rs` | L-0151 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/present_order.rs` | L-0144, L-0146, L-0148, L-0151, L-0153 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/presented.rs` | L-0151 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/rounded_clip.rs` | L-0121, L-0123 |
| `vendor/gpui-fast-apple-0.1.14/src/metal_atlas.rs` | L-0121 |
| `vendor/gpui-fast-apple-0.1.14/src/metal_renderer.rs` | L-0151 |
| `vendor/gpui-fast-macos-0.1.14/src/display_link.rs` | L-0127, L-0152, L-0153 |
| `vendor/gpui-fast-macos-0.1.14/src/fast/composition.rs` | L-0136, L-0145, L-0146 |
| `vendor/gpui-fast-macos-0.1.14/src/fast/display_sync.rs` | L-0136 |
| `vendor/gpui-fast-macos-0.1.14/src/fast/frame_pacing.rs` | L-0127, L-0144, L-0151, L-0152 |
| `vendor/gpui-fast-macos-0.1.14/src/fast/immediate_present.rs` | L-0138 |
| `vendor/gpui-fast-macos-0.1.14/src/fast/mod.rs` | L-0151, L-0153 |
| `vendor/gpui-fast-macos-0.1.14/src/fast/present_order.rs` | L-0146 |
| `vendor/gpui-fast-macos-0.1.14/src/platform.rs` | L-0078, L-0143 |
| `vendor/gpui-fast-macos-0.1.14/src/window.rs` | L-0078, L-0079, L-0080, L-0150, L-0151 |
| `vendor/gpui-fast-web-0.1.14/src/text_system.rs` | L-0048 |
| `vendor/gpui-fast-wgpu-0.1.14/src/cosmic_text_system.rs` | L-0048 |
| `vendor/gpui-pre-0.3.12/src/app/test_context.rs` | L-0106, L-0177 |
| `vendor/gpui-pre-0.3.12/src/elements/div.rs` | L-0099, L-0112, L-0113, L-0177 |
| `vendor/gpui-pre-0.3.12/src/key_dispatch.rs` | L-0115 |
| `vendor/gpui-pre-0.3.12/src/platform.rs` | L-0102, L-0103, L-0106, L-0177 |
| `vendor/gpui-pre-0.3.12/src/platform/test/window.rs` | L-0106, L-0110 |
| `vendor/gpui-pre-0.3.12/src/tab_stop.rs` | L-0116 |
| `vendor/gpui-pre-0.3.12/src/text_system/line.rs` | L-0102, L-0103 |
| `vendor/gpui-pre-0.3.12/src/text_system/line_layout.rs` | L-0102, L-0103 |
| `vendor/gpui-pre-0.3.12/src/window.rs` | L-0106, L-0111, L-0115, L-0116, L-0177 |
| `vendor/gpui-pre-0.3.12/src/window/a11y.rs` | L-0101 |
| `vendor/gpui-pre-0.3.12/src/window/a11y/debug.rs` | L-0099, L-0100, L-0114, L-0177 |
| `vendor/gpui-pre-apple-0.3.12/src/text_system.rs` | L-0102 |
| `vendor/gpui-pre-macos-0.3.12/src/platform.rs` | L-0106 |
| `vendor/gpui-pre-macos-0.3.12/src/window.rs` | L-0106, L-0107, L-0108, L-0109 |
| `vendor/gpui-pre-web-0.3.12/src/ime_mirror.rs` | L-0111 |
| `vendor/gpui-pre-web-0.3.12/src/run_replacements.rs` | L-0102 |
| `vendor/gpui-pre-web-0.3.12/src/text_system.rs` | L-0103 |
| `vendor/gpui-pre-web-0.3.12/src/window.rs` | L-0111 |
| `vendor/gpui-pre-wgpu-0.3.12/src/cosmic_text_system.rs` | L-0102, L-0103 |
| `vendor/gpui-pre-windows-0.3.12/src/direct_write.rs` | L-0102 |

## Not in v0.6.0

These candidate, proposed, parked and retired patch paths are recorded individually.

| Patch path | Status |
| --- | --- |
| `patches/candidate-fast-damage/gpui-fast-buffered-frame-recorder-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-damage-frame-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-damage-metrics-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-damage-partial-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-damage-plan-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-damage-scroll-declared-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-damage-scroll-shift-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-damage-shaders-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-damage-verify-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-g-fs1-fullscreen-trace-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-g-fs2-texture-budget-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-g-r0-damage-rebaseline-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-g-r1-planner-diagnostics-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-g-r2-early-metal-reject-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-g-r2-frame-attribution-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-g-r2-paint-order-provenance-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-g-r2b-disjoint-hover-order-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-g-r2c-planner-phases-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-g-r2d-view-generation-proof-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-g-r2d-view-provenance-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-g-r2d-view-signatures-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-g-r3-close-diagnostics-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-latency-breakdown-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-present-required-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-damage/gpui-fast-presented-latency-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-change-coalescing-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-draw-first-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-frame-ahead-view-link-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-g5-closeout-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-g5-profile-default-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-immediate-present-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-input-gpu-density-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-input-scoped-demand-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-late-drawable-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-native-budget-probe-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-native-owner-proof-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-native-owner-readers-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-native-scheduler-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-prebuild-visible-colours-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-present-order-safety-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-fast-standalone-present-order-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-kit-async-colours-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-kit-colour-edit-mapping-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-kit-draw-first-injection-ranges-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-kit-draw-first-oracles-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-kit-enter-cheap-first-default-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-kit-enter-cheap-first-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-kit-first-frame-editor-reuse-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-kit-fold-cache-boundaries-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-kit-fold-revision-cache-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-kit-fold-revision-counter-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-kit-fold-unchanged-row-reuse-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-fast-latency/gpui-kit-prepaint-visible-reuse-v1-fast.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/a11y-validation-grid-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/block-0.1.6-stack-symbol-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/cosmic-text-initial-bidi-span-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/g10-labelled-by-tree-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/g10-parent-node-id-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-base-calendar-date-limits-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-base-resize-first-move-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-base-resize-first-move-v3-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-base-slider-endpoint-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-base-slider-first-move-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-base-slider-set-value-v2-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-base-slider-snap-position-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-base-slider-zero-track-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-bidi-input-hit-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-bidi-wrapped-rows-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-calendar-keyboard-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-calendar-multi-month-heading-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-calendar-rtl-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-calendar-fr-ar-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-date-picker-accessibility-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-date-picker-localization-v2-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-date-picker-rtl-alignment-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-popup-menu-disabled-confirm-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-select-popup-rtl-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-select-rtl-alignment-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-select-rtl-alignment-v2-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-select-rtl-alignment-v3-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-select-rtl-auto-width-v4-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-select-rtl-auto-width-v6-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-sheet-close-accessibility-v2.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-tracked-dialog-focus-rebase-v2-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-tree-accessible-name-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-web-syntax-runtime-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-web-syntax-runtime-v2-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-web-syntax-runtime-v3-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-component-web-syntax-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-input-placeholder-color-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-macos-focused-element-forwarder-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-pre-test-a11y-activation-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-pre-web-accessible-name-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-primary-mousedown-click-v2.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-selectable-list-semantics-v2.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-toolbar-rtl-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-tree-aria-disabled-row-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-tree-aria-disabled-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-tree-aria-level-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/gpui-tree-disabled-keyboard-v2.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/r15-breadcrumb-disabled-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/r15-button-disabled-focus-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/r15-sidebar-disabled-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/r15-test-tree-disabled-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/r15-tree-disabled-focus-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/r15b-dropdown-menu-refresh-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/r15b-menu-item-disabled-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/r15b-popup-menu-recovery-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/t13-modal-focus-recovery-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.8/t17-inert-focus-scope-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/a11y-grid-readonly-sort-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/block-0.1.6-stack-symbol-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/cosmic-text-initial-bidi-span-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/g10-labelled-by-tree-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/g10-parent-node-id-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-base-calendar-date-limits-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-base-input-validation-description-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-base-resize-first-move-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-base-resize-first-move-v3-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-base-slider-endpoint-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-base-slider-first-move-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-base-slider-set-value-v2-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-base-slider-zero-track-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-bidi-input-hit-v1-kit08-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-calendar-keyboard-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-calendar-multi-month-heading-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-calendar-rtl-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-calendar-fr-ar-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-date-picker-accessibility-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-date-picker-localization-v2-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-date-picker-rtl-alignment-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-popup-menu-disabled-confirm-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-select-popup-rtl-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-select-rtl-alignment-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-select-rtl-alignment-v2-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-select-rtl-alignment-v3-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-select-rtl-auto-width-v4-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-select-rtl-auto-width-v6-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-sheet-close-accessibility-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-sidebar-disabled-a11y-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-table-delegate-accessibility-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-tracked-dialog-focus-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-tree-accessible-name-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-web-syntax-runtime-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-web-syntax-runtime-v2-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-web-syntax-runtime-v3-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-component-web-syntax-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-input-placeholder-color-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-macos-anchored-popup-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-macos-focused-element-forwarder-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-macos-map-or-default-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-macos-popup-child-teardown-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-pre-test-a11y-activation-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-pre-web-accessible-name-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-primary-mousedown-click-v2.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-selectable-list-semantics-v2.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-toolbar-rtl-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-tree-aria-disabled-row-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-tree-aria-disabled-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-tree-aria-level-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/gpui-tree-disabled-keyboard-v2.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/r15-test-tree-disabled-v1-kit08.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/r15-tree-disabled-focus-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/r15b-dropdown-menu-refresh-v1.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/r15b-menu-item-disabled-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/r15b-popup-menu-recovery-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/t13-modal-focus-recovery-v1-kit09.patch` | not in v0.6.0 |
| `patches/candidate-kit-0.9/t17-inert-focus-scope-v1-kit08-kit09.patch` | not in v0.6.0 |
| `patches/parked/gpui-pre-web-enter-composition-v1.patch` | not in v0.6.0 |
| `patches/parked/gpui-pre-web-keyboard-focus-activation-v3.patch` | not in v0.6.0 |
| `patches/parked/gpui-pre-web-noopener-v1.patch` | not in v0.6.0 |
| `patches/parked/gpui-web-combobox-enter-v1.patch` | not in v0.6.0 |
| `patches/parked/gpui-web-semantic-adapter-v9.patch` | not in v0.6.0 |
| `patches/proposed/gpui-bidi-input-hit-v1.patch` | not in v0.6.0 |
| `patches/proposed/gpui-bidi-wrapped-rows-v1.patch` | not in v0.6.0 |
| `patches/proposed/gpui-component-rust-empty-injections-v1-kit09.patch` | not in v0.6.0 |
| `patches/proposed/gpui-cosmic-wrapped-rows-seam-v1.patch` | not in v0.6.0 |
| `patches/proposed/gpui-fast-p2-motion-control-v1-fast.patch` | not in v0.6.0 |
| `patches/proposed/gpui-fast-p2-refresh-slot-v1-fast.patch` | not in v0.6.0 |
| `patches/proposed/gpui-fast-p2-wake-counts-v1-fast.patch` | not in v0.6.0 |
| `patches/proposed/gpui-fast-p2-work-counters-v1-fast.patch` | not in v0.6.0 |
| `patches/proposed/gpui-fast-p3a-work-budget-probes-v1.patch` | not in v0.6.0 |
| `patches/proposed/gpui-kit-p24-caret-wake-trial-v1.patch` | not in v0.6.0 |
| `patches/proposed/gpui-pre-web-accessible-name-v1.patch` | not in v0.6.0 |
| `patches/proposed/gpui-pre-web-keyboard-focus-activation-v1.patch` | not in v0.6.0 |
| `patches/proposed/gpui-pre-web-keyboard-focus-activation-v2.patch` | not in v0.6.0 |
| `patches/proposed/gpui-pre-web-keyboard-focus-activation-v3.patch` | not in v0.6.0 |
| `patches/proposed/v060-isolated-work-counts.patch` | not in v0.6.0 |
| `patches/proposed/v060-r-isolated-work-counts.patch` | not in v0.6.0 |
| `patches/retired/fast-experiments/gpui-fast-bounded-wheel-offset-v1-fast.patch` | not in v0.6.0 |
| `patches/retired/gpui-base-button-disabled-accessibility-v1.patch` | not in v0.6.0 |
| `patches/retired/gpui-base-disabled-semantic-roots-v1.patch` | not in v0.6.0 |
| `patches/retired/gpui-base-focus-trap-accessibility-v1.patch` | not in v0.6.0 |
| `patches/retired/gpui-base-resize-first-move-v2.patch` | not in v0.6.0 |
| `patches/retired/gpui-component-select-committed-title-v1.patch` | not in v0.6.0 |
| `patches/retired/gpui-component-slider-accessibility-label-v2.patch` | not in v0.6.0 |
| `patches/retired/gpui-macos-anchored-popup-v1.patch` | not in v0.6.0 |
| `patches/retired/gpui-macos-anchored-popup-v2.patch` | not in v0.6.0 |
| `patches/retired/gpui-macos-anchored-popup-v3.patch` | not in v0.6.0 |
| `patches/retired/gpui-macos-anchored-popup-v4.patch` | not in v0.6.0 |
| `patches/retired/gpui-macos-anchored-popup-v5-coordinate-fix.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/a11y-validation-grid-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/g10-labelled-by-tree-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/g10-parent-node-id-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-base-calendar-date-limits-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-base-resize-first-move-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-base-resize-first-move-v3-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-base-slider-endpoint-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-base-slider-first-move-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-base-slider-set-value-v2-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-base-slider-snap-position-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-base-slider-zero-track-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-bidi-input-hit-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-bidi-wrapped-rows-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-calendar-keyboard-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-calendar-multi-month-heading-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-calendar-rtl-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-calendar-fr-ar-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-date-picker-accessibility-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-date-picker-localization-v2-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-date-picker-rtl-alignment-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-popup-menu-disabled-confirm-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-select-popup-rtl-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-select-rtl-alignment-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-select-rtl-alignment-v2-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-select-rtl-alignment-v3-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-select-rtl-auto-width-v4-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-select-rtl-auto-width-v6-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-sheet-close-accessibility-v2.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-tracked-dialog-focus-rebase-v2-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-tree-accessible-name-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-web-syntax-runtime-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-web-syntax-runtime-v2-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-web-syntax-runtime-v3-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-component-web-syntax-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-input-placeholder-color-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-macos-anchored-popup-kit08-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-macos-focused-element-forwarder-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-macos-popup-child-teardown-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-pre-test-a11y-activation-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-pre-web-accessible-name-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-primary-mousedown-click-v2.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-selectable-list-semantics-v2.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-toolbar-rtl-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-tree-aria-disabled-row-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-tree-aria-disabled-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-tree-aria-level-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/gpui-tree-disabled-keyboard-v2.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/r15-breadcrumb-disabled-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/r15-button-disabled-focus-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/r15-sidebar-disabled-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/r15-test-tree-disabled-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/r15-tree-disabled-focus-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/r15b-dropdown-menu-refresh-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/r15b-menu-item-disabled-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/r15b-popup-menu-recovery-v1.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/t13-modal-focus-recovery-v1-kit08.patch` | not in v0.6.0 |
| `patches/retired/kit08-history/t17-inert-focus-scope-v1-kit08.patch` | not in v0.6.0 |

## R-LATEST-1 round 2

- L-0046. Owner decision, 3 Dec 2026. On b9a7a504, slider_accessibility_handlers_update_bound_value_and_respect_range_step passed with SetValue(37) → 40 for minimum 5 and step 10. On Kit 0.12.0, pointer, keyboard and accessibility use the grid starting at 5, so the new result is 35.

- L-0098. The v0.6.0 inert_scope_skips_tab_and_rejects_direct_focus test passed before porting traversal and direct-focus filtering.

- L-0065. grid_accessibility_tree_exposes_readonly_sort_and_header_indices passed on v0.6.0 before the ordinary-source port.

- L-0042. rendered_split_divider_drag_resizes_the_first_panel passed on v0.6.0 before the ordinary-source port.

- L-0039. text_field_validation_lifecycle passed on v0.6.0 before the ordinary-source port.

- L-0076. input_placeholder_override_survives_theme_resolution passed on v0.6.0 before the ordinary-source port.

- L-0191. The public binding retains chrono. The civil conversion passed a focused test at both Kit limits, at year zero and on leap day. Unrepresentable owner values retain their display, suppress write-back and disable interaction. Extreme-year navigation is pending by owner decision. The initial fixture had a wrong relative module path. Its corrected absolute path executed the same source.

- L-0053. The wrapper label reaches the Base trigger through its accessible name.

- L-0104. The owner-provided accessible name reaches the actual close button. The default remains Close.

- L-0066. The Base tree owns the semantic node. Component forwards its wrapper name to that node.

- L-0092. Ported the approved refresh-on-render path into the latest dropdown implementation.

- L-0084. Kit keeps its global default while a RustUI toolbar can set its own direction for both display and horizontal arrows.

- L-0063. Measure virtualized option titles using the selected font, retain the measurement cache and align the positioned popup to the scoped trigger.

- L-0105. Ported tracked identity, focus-chain repair and targeted close against Kit’s latest exit transition lifecycle. Focus recovery is still subject to the native integration suite.

- L-0094. The dropdown refresh now uses the approved enabled-item wraparound algorithm and its regression test.

- L-0192. Baseline prepares_diagonal_native_path_and_clipped_rect passed on v0.6.0. Latest runtime parity remains subject to the area suite.

- L-0193. Baseline local_edit_survives_draw_before_binding_effects passed on v0.6.0. Latest runtime parity remains subject to the area suite.

- L-0194. Baseline native_owner_projection_keeps_geometry_and_observer_notifications passed on v0.6.0. Latest runtime parity remains subject to the area suite.

- L-0195. Baseline native_owner_projection_rebinds_latest_target_and_normalizes passed on v0.6.0. Latest runtime parity remains subject to the area suite.

- L-0196. Baseline local_edit_survives_draw_before_binding_effects passed on v0.6.0. Latest runtime parity remains subject to the area suite.

- L-0078. The parent is re-resolved by GPUI window handle before repositioning. Baseline moving and resizing anchor tests passed.

- L-0079. Ported the original child-window filter with its focused native regression.

- L-0080. AppKit setFrame can synchronously re-enter GPUI. The foreground task checks that the child is still open and applies the new frame outside the state lock.

- L-0051. Ported the per-calendar override while retaining the upstream global default. Baseline date picker and calendar tests passed.

- L-0055. Kit’s animated positioner retains its motion and resolves the alignment from the picker direction.

- L-0034. Month navigation stops at both jiff limits. Checked padding preserves weekday columns across the boundary.

- L-0078. The foundation already provides the identical bounds observer. Keep one implementation.

- L-0197. Clean offline consumer metadata resolved owned Fast 0.1.20 and Kit 0.12.0. Dependency boundary and four fixture tests passed. Targeted lock update used the fully qualified registry ID to disambiguate two baseline packages.

- L-0198. All 1,000 package directories passed the archive and file checksum verifier, including all 32 additions.

- L-0048. The matching native release control passed from a detached v0.6.0 build before this port.

- L-0097. The matching native release control passed from a detached v0.6.0 build before this port.

- L-0049. The four v0.6.0 calendar controls passed. Keep the historical fixture for its original Kit version. The latest counterpart exercises equivalent selection, alignment, accessibility and date-limit assertions.

- L-0199. The pinned analyzer reports E0658 for std::mem::DropGuard. The prior private representation performs the same notify, end_lease and finish_update operations in the same order on Drop. Neither the public methods nor the pinned compilers change.

- L-0122. The v0.6.0 scene test passes with per-viewport replacement and per-frame clearing. Uniform lists now submit their revision, device-space row height, clip and offset under the original opt-in flags. Metal damage replay and performance acceptance remain in R-LATEST-2.

- L-0200. The collector observed 439 packages in a native release build. objc2-core-services 0.3.2 uses the same revision and license guidance as objc2-foundation 0.3.2. The packaged notice freshness check passed with zero unresolved collection gaps.

- L-0045. The baseline rendered_slider_thumb_drag_updates_owner passes on both axes. Its first movement was lost on 0.12 before restoring track and thumb drag-start updates.

- L-0047. zero_sized_track_ignores_pointer_updates passed on v0.6.0 and reproduced a jump to the maximum on 0.12.

- L-0044. stepped_pointer_endpoint_stays_within_range passes on b9a7a504. The maximum competes with the nearest minimum-origin grid point for pointer, keys and accessibility.

- L-0046. The native RustUI test drags to 37, steps from the home position, and dispatches SetValue(37). Each must publish 35 for minimum 5 and step 10.

- L-0046. Both simulated pointer locations use the rendered track bounds.

- L-0122. The default release and API analyzer need the declaration type independently of test-support. LayoutStats keeps its upstream feature gate.

- L-0049. Four keyboard regressions passed on v0.6.0. The picker shares the Kit calendar navigation and selection logic, resets partial ranges on cancellation, and leaves time values and disabled-date matching with Kit.

- L-0201. Replaces migrated-tree replay with exact archive, content, file mode and two-parent import verification for eight packages and the native runtime controls. Historical replay and candidate fixtures run against the pinned v0.6.0 tree. The five unchanged mirrors retain byte checks. Product and standalone-consumer graphs resolve their exact latest owned paths.

- L-0042. resize_drag_finishes_when_left_button_is_no_longer_pressed passed on v0.6.0. Kit cancels a released drag during capture before the group receives the final position during bubbling.

- L-0046. Negative minimum -10 and step 6 put SetValue(8.8) at 8. The retained v0.6.0 release fixture proves its historical result of 6. The bounds, range-start, accessibility advertisement and pointer assertions are preserved.

- L-0191. A queued clear or ordinary Kit selection cannot overwrite an intervening owner update to chrono::NaiveDate::MIN or MAX, even before a repaint installs the disabled writer. Extreme-year interactive navigation remains pending by owner direction.

- L-0201. Integrity, rollback, and untouched-source rejection tests retain their assertions. Only the patch test inputs come from the authenticated v0.6.0 tag. Popup behavior tests still read current owned source.

- L-0191. The owner retained RustUI’s public chrono API and deferred interactive navigation outside jiff’s civil range. The plans distinguish this pending UI from the binding guarantee.

- L-0043. The baseline test_bounce_oracle_is_opt_in_and_keeps_visual_and_logical_offsets_separate passed. The active verifier exercises the same opt-in behavior, distinguishing logical offset from elastic displacement.

- L-0073. The v0.6.0 stale-rendering tests passed. The current Playground click helpers require each real AccessKit node’s bounds and the window scale factor to target the control.

- L-0072. primary_mouse_down_advertises_accessibility_click_only_for_primary passed on v0.6.0. Secondary and middle button handlers do not add the Click action.

- L-0201. The manually dispatched native release recipe runs the same import verifier as hosted source CI and needs its immutable parent commits.

- L-0046. The native slider test now asserts Home reaches 5 and Left reaches 25 before testing keyboard steps and accessible SetValue(37) independently. The slider and date test selection passed all 75 cases.

- L-0115. Restore focus memory, activation observers and owner-aware scoping alongside Kit 0.12’s initial-focus scheduling. Both sheet reactivation cases now pass. Dialog initial focus and remaining native assertions are tracked in KNOWN-FAILURES.md.

- L-0063. The same rendered test checks the actual popup bounds on v0.6.0 and Kit 0.12.0. Automatic width, explicit width, font changes and updated option titles pass.

- L-0198. CI run 47165578775 lost the TLS connection fetching rusty-fork. The two existing download retries now cover interrupted transfers. SHA-256 validation still precedes cache insertion. Local origin audit verified all 1,000 archives.

- L-0193. The tagged draw-first hook is callable and doc-hidden. Keep that visibility while the public profile and immediate-mode queries retain their documented paths.

- L-0195. Tagged latency tick and scheduler callback re-exports use doc(hidden). Their paths remain available to RustUI and instrumentation.

- L-0122. FastScrollViewport and the scroll-shift policy remain callable through the internal doc-hidden re-export used on v0.6.0.

- L-0191. The same two keyboard tests pass at v0.6.0 and fail on latest. At chrono MIN and MAX, moving one day inward keeps the binding unchanged because extreme-year interaction is pending. Both tests stay active.

- L-0202. The v0.6.0 instrumented Lab passed all nine workloads and their negative controls. Latest instruments real full syntax queries and every kept primitive (including batched replay), tags geometry bytes by tile/curve payload and includes native view primitives. A focused native scene test passed. At this stage the full Lab fixture exposed three missing G5 clock and slot APIs. L-0230 through L-0232 below restore them and run the workload assertions. No threshold or workload changed.

L-0203 through L-0226 identify the tagged Fast and Kit extension methods encountered during compilation. The source digest in each of these group iii rows is the v0.6.0 file digest. L-0227 through L-0229 track wrapper failures. L-0230 through L-0232 track the ported configuration query and virtual frame methods for the full Lab work budgets. The CSV records their historical source paths. The latest implementation is in fast/edit_present.rs, fast/budget_clock.rs and app/test_context.rs. The production scheduler remains in R-LATEST-3. All parity dispositions remain open. [Known failures](KNOWN-FAILURES.md)

- L-0230. The v0.6.0 work-budget gate passes both slot configurations. The query reads the same GPUI_FAST_REFRESH_SLOT_COALESCE switch. Native frame-source hookup remains in L-0144.

- L-0231. The standard callback admits one virtual scene build per configured period, preserves force-render recovery and never throttles another window. The tagged Lab used this virtual branch before its live platform branch. Native G5 scheduling remains independently gated.

- L-0232. The headless driver requests presentation through TestWindow and retains the tagged one-period clock advance. It exercises the real latest draw and present callback.

- L-0202. The diagnostic build initially reported zero layout work. The module path in gpui.rs selects fast/taffy.rs. Observe dirty nodes before its solver, measured leaves inside its callback, and actual uncached bounds in that module.

- L-0202. The native runner retains the first failing exit code and continues through independent groups. The budget runner reports independent workloads and their negative controls after a failed sample. A regression exercises both failure paths.

- L-0233. On v0.6.0 the test-window drag and physical Right/Left assertions pass. Kit 0.12.0 initially returned 40 when dragging toward 65 in an RTL app. RustUI now declares its physical track direction for Kit input. The test covers horizontal and vertical sliders in LTR and RTL, including the thumb fraction, bound value and horizontal keys. The same fixture checks that an ordinary Kit slider reads a pointer at 20% from the left as 80 in RTL.

## R-LATEST-4 editor and text

The baseline is v0.6.0. The branch uses Fast 0.1.20 and Kit 0.12.0. The table distinguishes an exercised implementation from a performance disposition. Every performance row stays open for its own comparison on the quiet Mac.

| Item | Implementation | Deterministic evidence |
| --- | --- | --- |
| L-0234, borrow-text | Retained the tagged RustUI wrapper. Its default compares against the rope and converts directly to a binding string on write. | `borrowed_editor_text_matches_the_owned_path` passed on both. The two Lab typing variants also assert the resulting document; copy mode exercises the opt-out. |
| L-0166, L-0167, cheap-first Enter | Ported the default, language-dependent fallback and thread-local syntax probe. | `typing-enter-oracle 1` exercises 19 cases. The tag and branch agreed on resulting text, caret row and column, lookup count, parse attempts and budget expirations. Start, middle and end made zero lookups. The timeout case made one lookup, one parse and one expiration. The opt-out output also matched byte-for-byte across both revisions. |
| L-0154, L-0164, L-0165, scoped Rust injections | Adapted the pinned two-pattern query index to Kit’s injected and deferred layer builder. A different grammar, query or registry generation cannot inherit empty-match evidence. Bounded synchronous queries keep Kit’s cancellation budget. | The tagged PX3 oracles passed. The branch checks edits, undo, replacement queries, filtered matches, registry changes, stale trees and reuse of a proven empty result. `px3_scoped_captures_and_deferred_layers_match_the_full_query` also compares immediate and deferred layers above Kit’s per-update cap. The typing workloads perform zero full injection and highlight queries. |
| L-0161–L-0163, worker colours | Ported viewport capture generation, revision checks and edit mapping to Kit’s worker. New layers with deferred injections use Kit’s live resolver. | The tagged insertion/deletion and worker oracles passed. The branch checks that input edits retain the original capture vector. The real executor queues replacements, undo and multibyte edits before giving the worker control. Its final tree, folds, visible tokens and offscreen colours match a fresh parse. |
| L-0168, first-frame editor work | Ported cross-revision reuse of the exact longest candidate and seeking the first affected fold child. A width observed in the previous viewport cannot enlarge a new revision. | `seeking_fold_children_preserves_ranges_and_edit_boundaries` passed on both. On latest, 150 row windows agree with exhaustive traversal, including Kit’s treatment of the closing line. `unchanged_candidate_reuses_shaping_but_discards_previous_visible_width` checks revision reuse, a same-length replacement and a changed tab width. |
| L-0169, fold boundaries | Adapted fold records to Kit’s closing-bracket and trailing-code rules. | `folds_equal_full_after_insert_delete_paste_undo_and_block_changes` compares incremental results with a full scan. The independent `last_line_visibility_uses_closing_brackets_and_trailing_code` test distinguishes a closing bracket, a trailing statement and a trailing comment. |
| L-0170, revision cache | Ported revision-qualified fold reuse. | `unchanged_tree_and_other_functions_reuse_the_cache` asserts an unchanged revision visits zero nodes and retains the same records. |
| L-0171, edit revision | Counted every edit in order, including batched edits. Missing edit history invalidates the proof. | The fold oracles compare changed and restored source against fresh extraction; the scoped-update test keeps a local change below one tenth of the full traversal on 500 functions. |
| L-0172, unchanged fold rows | Retained the previous fold-range vector when an edit leaves every fold boundary unchanged. | The cache test asserts zero visited nodes and pointer identity of the range vector for the nonstructural rename. |
| L-0173, visible-row reuse | Ported reuse to Kit’s soft-wrapped display rows. Keys include the exact shaped subrange, text, runs, indentation and shaping settings. Both paths use the same row shaper. | A cold two-row viewport shapes both rows, a repeated viewport reuses both, a changed row reuses one, and a changed shaped-wrap subrange invalidates its row. The tagged and branch Lab also compared reused rows against a fresh shape throughout 200 typing operations. |
| L-0202, L-0235, render accounting | Kit’s custom gutter renderer now uses the same Fast render-dependency registration and per-entity work accounting as a standard view. | `styled_editor_counts_its_state_once_per_render` exercises the rendered Kit editor on the instrumented tag and the branch. The aggregate Lab budgets remain active. [Work-count results](KNOWN-FAILURES.md#r-latest-4-editor-and-text) |
| L-0228, editor tab switch | Base registers the focus handle supplied by RustUI for the tab. Previously the editor state retained its text and caret, but keyboard navigation targeted a detached handle. | `f0_tab_switch_keeps_rows_and_editor_text_and_caret` passed on the tag and branch. The disabled-tab recovery and both keyboard traversal tests now pass. |
| L-0102, plain Hebrew caret | Corrected hit testing and caret positions on plain lines whose glyph clusters run in reverse logical order. | The documented v0.6.0 defect returned byte 4 at the left edge of אבג. The branch returns byte 6, returns byte 0 on the right and round-trips every character boundary. Both wrapped-row direction tests still pass. |

`scripts/test_px3_highlighter.sh` runs private Base and Component cases on disposable package copies using the shipped native feature set. To reproduce the historical private tests, use a disposable copy of the tag. Its unrelated registration-test call `parser(&"rust".into())` needs the type-explicit `parser("rust")` in that **fixture** to compile. The release sources under test are unmodified. The historical counter assertion uses the tag’s own staged work-budget instrumentation. To run the Enter oracle on either checkout, stage it with that checkout’s `scripts/stage_work_budget_fixture.py "$fixture"`. From the fixture run `cargo --config "source.vendored-sources.directory='$fixture/budget-vendor'" build --locked --offline -p rustui-lab --bench headless --features headless-bench,p2-counters --message-format=json-render-diagnostics` with the pinned toolchain. Run the executable named by Cargo’s `headless` artifact with `typing-enter-oracle 1`, then repeat with `RUSTUI_P4_ENTER_CHEAP_FIRST=0`. This command selects only behavior and syntax-call assertions. In either instrumented Lab fixture use `RUSTUI_P2_COUNTERS=1 GPUI_FAST_REFRESH_SLOT_COALESCE=0 RUSTUI_G5_PREPAINT_VERIFY=1 RUSTUI_P3_WORKLOAD=typing` with the Lab test executable and `--exact g0::budgets::scripted_work_counts --ignored --nocapture`.

The macOS native-text group of `scripts/test_px3_highlighter.sh` runs the upstream font and truncation tests through RustUI’s Fast and Apple packages. The same three test bodies were also run against the tagged engine. Fast’s font fallback test reproduced the v0.6.0 panic when only the previously resolved UI font was available. Latest resolves that font and still panics when no font has ever resolved. The native CJK truncation test checked five box widths and passed on both. The branch retains the upstream implementations. [Font fallback](https://github.com/longbridge/gpui-fast/commit/c96e3e6f0d2820ced3db2964fdd4cc63a7256205) · [Shaped truncation](https://github.com/longbridge/gpui-fast/commit/98c2c1c827c774cfe1420e4c7ea570add2ad418a)

Kit’s display-map suite passed 18 native tests, including incremental splices, full deletion, wrap-boundary carets, CJK/Latin boundaries and grapheme preservation. `render_local_foregrounds_keep_reused_leaf_geometry` passed for Markdown. In separate tag and branch fixtures, the same inline Markdown plugin test counted exactly 12 calls to the plugin renderer on each revision and delivered both clicks to the native child. The small fixture added a counter at entry to the plugin renderer in `inline_plugin_reuses_render_and_preserves_native_child_events`. This measures that path only. The private suites passed 17 Component cases and 21 Base cases. An upstream-equivalence performance disposition still requires the controlled work and speed comparison for that item.

The [Fast and Kit API report](public-api/reports/R-LATEST-4.txt) is relative to v0.6.0. Compared with R-LATEST-3, Base and Component expose the explicit `Tab::track_focus` implementation for L-0228. Base’s tagged `highlighter_visible_range` and `apply_highlighter_fold_candidates_quiet` signatures return to the reference for L-0161–L-0163. L-0235 is a doc-hidden Fast helper.


## R-LATEST-5 accessibility, input and IME

| Ledger | Disposition | Native test evidence |
| --- | --- | --- |
| L-0064 | Ported RustUI’s disabled AX flag onto Kit’s current sidebar tree-node rendering. | NavigationSplitItem and SidebarItem expose disabled state with their existing label and selection assertions. |
| L-0066, L-0087, L-0207 | Kept Kit’s existing tree naming API. Ported RustUI’s one-based row depth to the Base renderer. | The rendered RustUI tree has its root name and exposes levels 1 through 4 on the named rows. |
| L-0081 | Ported selectable ListBox/ListBoxOption roles and kept plain List/ListItem semantics without selection attributes. Preserved Kit’s upstream grouping and input-list implementation. | Both selectable-list tests and Kit’s adapted `list_state_role_follows_selectability` pass. Picker, ComboBox and PropertyChoice reopen and deliver the second option to their bindings. |
| L-0073, L-0085, L-0086, L-0091 | Reused Fast’s disabled-state projection. Ported the missing flag and disabled traversal on the Kit tree. | The disabled target is named and disabled. Enabling restores its tab stop. |
| L-0088 | Ported the disabled-folder guard, preserving Kit’s direction-aware expand and collapse keys. | The v0.6.0 folder test rejects arrow and Enter expansion or collapse on disabled entries. The enabled control still expands and collapses. |
| L-0097, L-0105, L-0115 | Adopted Kit’s first eligible child for initial dialog focus. Retained RustUI’s modal guard and focus memory. | Text reaches the original owner on open and reopen. Tab and Shift-Tab stay inside. Escape returns focus to the trigger. Reactivation restores the last child, falls back to the first when needed and releases the guard when the modal owner is removed. |
| L-0229 | Restricted Base’s unbound-Tab observer to an active Base trap. RustUI continues to install initial traversal for each window it owns. | Initial Tab traversal stays within the owning window. A blurred sheet or dialog does not let Tab or Shift-Tab reach the background. |
| L-0168, L-0202 | Suppressed invalid provisional folds when an edited tree includes a trailing newline in a single-line declaration or temporarily merges two Rust line comments across a newline. The worker still publishes fully parsed folds. | Two focused regressions compare against a fresh parse and retain a genuine function fold. Both typing variants now match the tag’s 223 frames and remove all 28 extra non-root layout nodes. The tests exercise the editor’s actual fold candidates. The full typing budgets remain open. |
| L-0236 | Kept the retained editor input path. Tested the same UTF-16 input handler on the tag and on the branch. | Arabic and Japanese preedit, replacement by a supplied candidate, commit, cancel and candidate-anchor caret geometry pass. The bound value changes only on commit. Native input-source behavior and candidate-panel interaction remain pending. |

L-0202 retains the exact 3,300-row log gate after the 141-frame Metal parity test. The injected operation increased row builds to 3,333 and was rejected. All performance ledger items remain open for the deferred measurements. [Failure inventory](KNOWN-FAILURES.md#r-latest-5-accessibility-input-and-ime)

The public RustUI snapshot gate passes. The Fast/Kit API report matches the [R-LATEST-4 report](public-api/reports/R-LATEST-4.txt) byte for byte.

## R-LATEST-6 widgets, theme, RTL and Root

| Items | Implementation and evidence |
| --- | --- |
| L-0202, Kit Root and WindowState | Omit the deferred notification surface while its list is empty. Fast can then splice an unrelated dirty editor or input while reusing the surrounding retained tree. Depend on the list through the first push and final removal. The touch overlay's observer invalidates it only for actual touch activity and the transition back to idle. `first_toast_mounts_repositions_on_resize_and_last_toast_unmounts` and `touch_edit_menu_mounts_after_long_press_and_closes_after_copy` pass on both revisions. Idle matches the tag. The two typing modes still fail their exact-count budgets. [Current counts](KNOWN-FAILURES.md#r-latest-6-widgets-theme-rtl-and-root) |
| L-0227, RustUI color picker | Retain RustUI's single keyboard stop for the trigger, mode strip and each HSLA row. Kit still paints the controls and handles their pointer and accessibility semantics. Swatch selection returns focus to the trigger before the popup disappears. Deferred popover focus skips a later explicit focus change. Both original locale-switch and HSLA/hex regressions pass on v0.6.0 and latest. |
| L-0041–L-0042, L-0205, resize | Keep the first movement and missed-release fixes already ported in the foundation. Native controls exercise the real resize handle. |
| L-0044–L-0047, L-0206, sliders | Keep the ported endpoint and no-track guards and the owner-approved minimum-relative snapping. The existing RustUI and native release slider tests exercise pointer, keyboard and accessibility value changes. |
| L-0057–L-0063, L-0215–L-0216, select | Keep RustUI's committed title, disabled confirmation, trailing affordance and automatic width coverage. The native popup alignment control exercises a widened menu from the keyboard in both directions. |
| L-0076, L-0218, placeholder | Keep the native palette and accessibility description assertions. |
| L-0078–L-0079, L-0106, L-0108–L-0109, L-0225–L-0226, anchored popup | Keep the existing anchor movement, scrolling, owner teardown and Escape coverage. |
| L-0084, L-0219, toolbar | Use the existing native arrow-order control on the real Kit toolbar and retain the RustUI toolbar's RTL control. |
| L-0092–L-0094, L-0220, menus | Keep the latest menu actions, popup confirmation and focus restoration under the existing menu lifecycle tests. Verify both theme appearances with the composited menu test. |

L-0227 keeps a single retained focus handle on the color-picker mode strip. A pointer selection focuses the strip before the mode change can remove the focused hex field. The HSLA/hex test clicks Palette from the hex field and confirms that Right Arrow returns to HSLA immediately. The new assertion failed at the same point on the v0.6.0 tag and on the migration branch before the focus fix. The RTL locale test uses the arrow keys immediately after clicking HSLA.

The native behavior checks exercise the current Fast/Kit source. Keep the historical exact-replay fixtures on v0.6.0. The legacy select-title fixture still requests the older 0.7.3 vendor tree, and two legacy slider subtests request flat manifest paths absent at the tag. Their original failures are recorded as historical fixture gaps. The live select and slider tests exercise the corresponding behaviors directly. The earlier viewport and modal focus tests remain active.

L-0197 and L-0202 keep the Lab log oracle behind RustUI’s macOS test-support feature. PR #8’s native preflight flagged a direct Lab dev-dependency on `gpui-fast-apple`. The Lab now uses the same CoreText and independent Metal renderer factory through a hidden RustUI test context. The only removed lockfile edge was the Lab’s direct reference, which restores the existing release notice binding. The unchanged dependency-boundary guard and native release preflight pass, including all 1,000 vendor origins.

The locked native release controls passed on the branch (19 tests). The same 19 checks passed on the tagged baseline across the original suite and the four new or newly wired fixtures. The wider native widget and theme selection ran 166 passing cases on the tag with one manual timing case ignored. Keep L-0043’s scroll-bounce visual proof and the light/dark screen comparison open for visual validation.

### R-LATEST-6 warm headless typing

The frozen v0.6.0 and branch releases used the same 10,000-line document, 200-key warm batches, shipping G5 profile and disabled damage. Each arm measured 2,000 keys. Each version warmed up separately. Tagged A/A initially exceeded ±3% for Immediate CPU (−3.38%). Its one retry qualified at −0.90% Immediate CPU and −0.68% Total CPU, with both wall p10 changes below 0.5%. Branch A/A qualified on its first attempt at +1.34% Immediate CPU and +0.15% Total CPU, with both wall p10 changes below 0.5%. Five paired comparisons alternated tag/branch order.

| Pair | Immediate CPU ms/key | Immediate wall p10 ms/key | Total CPU ms/key | Total wall p10 ms/key |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 0.3592 → 0.4115 (+14.55%) | 0.2973 → 0.3559 | 1.6661 → 1.8401 (+10.44%) | 1.0840 → 1.2118 |
| 2 | 0.3574 → 0.4102 (+14.80%) | 0.2966 → 0.3567 | 1.6588 → 1.8349 (+10.62%) | 1.0800 → 1.2127 |
| 3 | 0.3534 → 0.4078 (+15.40%) | 0.2972 → 0.3550 | 1.6500 → 1.8285 (+10.82%) | 1.0808 → 1.2130 |
| 4 | 0.3534 → 0.4119 (+16.55%) | 0.2947 → 0.3546 | 1.6541 → 1.8289 (+10.57%) | 1.0793 → 1.2080 |
| 5 | 0.3667 → 0.4027 (+9.82%) | 0.2954 → 0.3535 | 1.6845 → 1.8171 (+7.87%) | 1.0818 → 1.2053 |

The median paired CPU regression was **+14.80% Immediate** and **+10.57% Total**. Each pair exceeded +3% on both timings. Keep the performance ledger items open. The comparison covers the whole migration branch. A separate isolated measurement would be needed to attribute the change to an item. The original tagged `scripts/check.sh --perf` run passed after its one permitted retry for Immediate CPU.

#### P3b ceiling check

The same Mac ran the tagged and migrated `scripts/check.sh --perf` sequentially. The tagged run passed after one retry. The branch exited 1. Each reported miss below passed the identical-binary ±3% control. Block-close Immediate was excluded from judgment because its p10 wall control differed by −3.54%. The script stopped on qualified regressions.

| Metric | CPU measured / cap (ms) | Wall p10 measured / cap (ms) |
| --- | ---: | ---: |
| Typing Immediate | 0.4077 / 0.3731 | 0.3570 / 0.3029 |
| Typing Total | 1.8345 / 1.7398 | 1.2167 / 1.1138 |
| Newline middle Immediate | 0.9273 / 0.8505 | 0.8589 / 0.7719 |
| Newline middle Total | 4.2936 / 4.1764 | 4.0347 / 3.8800 |
| Newline end Immediate | — | 0.7314 / 0.7202 |
| Newline end Total | 3.9073 / 3.3901 | 3.7230 / 3.1817 |
| Block-close Total | 15.6199 / 15.1841 | 15.0915 / 14.6996 |
| String-close Immediate | 0.9229 / 0.8524 | 0.8443 / 0.7778 |
| String-close Total | — | 12.1091 / 11.9293 |
| Scroll | 0.1535 / 0.1490 | 0.1401 / 0.1343 |
| Log | 0.6114 / 0.5880 | 0.5658 / 0.5398 |

### R-LATEST-6 round 2 CPU investigation

The frozen release binaries ran the same 200-key Lab batches. `xctrace` could not connect to `DTServiceHub`. macOS `sample` stacks captured during measured keystrokes form the CPU split below. The phase values scale each exclusive sample share by the run's process CPU per key. Retired instructions and Rust allocator requests came from a separate counting build and are aggregate per key.

| Diagnostic | v0.6.0 | Round 2 starting head |
| --- | ---: | ---: |
| Foreground edit, estimated CPU ms/key | 0.046 | 0.029 |
| Background parser and highlighting, estimated CPU ms/key | 1.130 | 1.321 |
| Allocator, exclusive estimated CPU ms/key | 0.133 | 0.129 |
| Layout, estimated CPU ms/key | 0.068 | 0.060 |
| Scene build, estimated CPU ms/key | 0.250 | 0.267 |
| Scheduler and observer, estimated CPU ms/key | 0.040 | 0.041 |
| Immediate retired instructions/key | 3,573,852 | 4,280,932 |
| Total retired instructions/key | 21,174,088 | 23,124,823 |
| Rust allocation requests/key | 1,860.72 | 1,861.62 |
| Rust requested bytes/key | 1,989,396 | 1,887,254 |

L-0170 and L-0172 retain the row with each fold endpoint. Mapping a byte through an edit also maps its row. The unchanged-fold shortcut checks the endpoint rows directly, and the rebuild uses retained rows for unaffected subtrees. The incremental/full fold and worker-parity tests cover structural changes, CRLF, multibyte text and stale work.

| Fold-cache-only comparison | Median CPU ms/key v0.6.0 → branch | Five paired CPU changes | Verdict |
| --- | ---: | --- | --- |
| Immediate | 0.3554 → 0.3935 | +12.29%, +10.06%, +11.60%, +11.10%, +11.91% | REGRESSION |
| Total | 1.6588 → 1.5410 | −6.91%, −7.32%, −6.26%, −7.37%, −6.80% | GAIN |

Both A/A controls qualified. Total wall p10 improved by 11.15–12.04% in all five pairs. Immediate wall p10 regressed by 15.10–15.88%. The ledger stays open until the remaining gates pass.

L-0202 avoids cloning a primitive enum when replay puts a typed primitive into its draw batch. It reads split-quad decisions by reference. `mixed_primitive_batches_keep_the_same_order_and_pixels_after_replay` checks overlapping paint order and Metal output. In an isolated five-pair comparison against the fold-cache build, Immediate typing CPU fell by 2.56–4.56% and wall p10 by 2.34–2.79%. Single cold captures showed lower scroll and log CPU. The remaining comparisons stay open.

L-0165 keeps the worker viewport padded across adjacent single-line paint requests. `visible_lines_share_a_worker_viewport_until_the_window_scrolls` checks viewport retention and recentering. All six focused highlighting, folding and worker checks passed.

At the viewport checkpoint, both warm typing A/A controls qualified. Immediate medians were 0.3536 → 0.3492 ms/key and Total medians were 1.6545 → 1.6693 ms/key. All five pairs stayed within ±3% for CPU and wall p10 on both timers.

| Warm typing timer | Five paired CPU changes | Five paired wall p10 changes | Verdict |
| --- | --- | --- | --- |
| Immediate | −0.19%, −0.14%, −2.20%, −0.31%, +2.97% | −1.74%, −1.35%, −1.97%, −1.70%, −0.47% | NEUTRAL |
| Total | +0.39%, +1.53%, +0.09%, +1.20%, +2.73% | −0.80%, −0.29%, −1.40%, −1.08%, +1.00% | NEUTRAL |

The sampled delimiter-close window contained 1,223 measured-key stack samples. Thirty-eight reached fold terminal-row classification, 28 reached Rope row-to-byte lookup from that work, and 10 reached conversion to an owned string. L-0170 reads the final row with one pair of boundaries and borrows contiguous Rope slices. Repeated row conversion and allocation are avoided on that path. The multi-chunk and UTF-8 test covers comment versus code suffixes and rejection of a mid-character endpoint.

L-0202 also computes the mask and bounds in one primitive dispatch, applying the transform to both sprite kinds before intersection. `clipping_uses_transformed_sprite_bounds_for_overlap_and_replay` verifies culling, overlap order and scene replay. All 17 native rendering tests passed.

#### Final matched headless comparisons

Both versions used the pinned release build and the same P3b work, with G5 on and damage off. Five alternating pairs followed each identical-binary control. Typing and newline cases use milliseconds per key. Scroll and log use milliseconds per operation.

| Case | CPU ms, v0.6.0 → branch | CPU change in each pair | Wall p10 change in each pair | Verdict |
| --- | ---: | --- | --- | --- |
| typing.immediate | 0.3555 → 0.3506 | -0.29%, -1.25%, +0.23%, -2.22%, -1.38% | -1.05%, -1.17%, -1.11%, -2.09%, -1.60% | NEUTRAL |
| typing.total | 1.6578 → 1.6483 | +0.03%, -1.48%, -0.00%, -1.58%, -0.58% | +0.78%, -0.66%, -0.12%, -0.96%, +0.02% | NEUTRAL |
| newline-end.immediate | 0.7728 → 0.7820 | +1.56%, +1.38%, +1.31%, +3.48%, -1.04% | +0.42%, +0.37%, +1.24%, +1.16%, -0.64% | INCONCLUSIVE |
| newline-end.total | 3.2803 → 3.3872 | +2.81%, +2.27%, +2.25%, +3.88%, +1.31% | +2.47%, +1.64%, +2.03%, +2.43%, +1.47% | INCONCLUSIVE |
| newline-middle.immediate | 0.8072 → 0.9198 | +12.60%, +13.03%, +12.64%, +14.07%, +14.74% | +11.71%, +11.75%, +12.04%, +12.57%, +13.23% | REGRESSION |
| newline-middle.total | 4.0559 → 3.7917 | -6.08%, -6.96%, -7.88%, -6.51%, -4.38% | -6.20%, -6.49%, -6.59%, -6.18%, -5.90% | GAIN |
| newline-start.immediate | 0.7380 → 0.7495 | +2.68%, +2.10%, +3.61%, -1.36%, +1.80% | +1.90%, +0.80%, +3.05%, -0.27%, +1.09% | INCONCLUSIVE |
| newline-start.total | 3.0888 → 2.5101 | -19.10%, -19.27%, -18.17%, -20.97%, -18.41% | -17.89%, -18.14%, -18.65%, -18.33%, -18.03% | GAIN |
| block-close.immediate | 0.8386 → 0.8931 | +9.75%, +5.96%, +6.55%, +4.56%, +5.44% | +5.38%, +5.09%, +5.83%, +6.06%, +5.28% | REGRESSION |
| block-close.total | 15.1937 → 15.4811 | +2.22%, +1.88%, +1.58%, +1.39%, +2.23% | +2.60%, +1.53%, +0.62%, +2.28%, +1.22% | NEUTRAL |
| string-close.immediate | 0.8560 → 0.9245 | +7.15%, +8.19%, +9.48%, +7.68%, +7.13% | +8.92%, +9.04%, +7.60%, +8.38%, +8.11% | REGRESSION |
| string-close.total | 12.1902 → 12.2303 | +0.91%, +0.74%, +1.37%, +0.14%, +0.16% | +0.51%, +0.62%, +1.16%, +0.64%, +0.22% | NEUTRAL |
| scroll | 0.1449 → 0.1505 | +3.08%, +3.62%, +3.65%, +4.05%, +3.90% | +4.04%, +3.68%, +4.27%, +4.47%, +3.90% | REGRESSION |
| log | 0.5805 → 0.6055 | +3.54%, +4.25%, +3.64%, +4.72%, +6.05% | +3.81%, +3.88%, +3.83%, +4.64%, +6.06% | REGRESSION |

- typing-warm tag, 1 A/A attempts, largest deltas 1.45%, unqualified rows: none.
- typing-warm branch, 1 A/A attempts, largest deltas 0.38%, unqualified rows: none.
- typing-newline tag, 1 A/A attempts, largest deltas 1.67%, unqualified rows: none.
- typing-newline branch, 1 A/A attempts, largest deltas 2.78%, unqualified rows: none.
- typing-edit-matrix tag, 1 A/A attempts, largest deltas 2.54%, unqualified rows: none.
- typing-edit-matrix branch, 2 A/A attempts, largest deltas 3.29%, 1.98%, unqualified rows: none.
- scroll tag, 1 A/A attempts, largest deltas 1.79%, unqualified rows: none.
- scroll branch, 1 A/A attempts, largest deltas 1.02%, unqualified rows: none.
- log tag, 1 A/A attempts, largest deltas 0.07%, unqualified rows: none.
- log branch, 1 A/A attempts, largest deltas 0.51%, unqualified rows: none.

P3b absolute ceilings remain in force. No performance ledger item closed.

#### Focused foreground and renderer profiles

The frozen tag and reviewed branch binaries recorded 180 Enters at each position with Samply at 2,000 Hz. The built-in `HEADLESS_NEWLINE_INTERVAL` bounds cover dispatch through the first painted current revision. The interval from that revision to settlement uses the same key’s Total timer. Separate scratch builds added the same timestamps to delimiter and scene fixtures. The app binaries’ UUIDs matched the local LLVM symbols. Samply’s symbol collection stalled after the tag capture wrote its raw profile. A branch capture overlapped the older profiler process and its log was discarded. The replacement used one recorder and offline symbol resolution.

| Key | Draw-root CPU before first frame, tag → branch (sampled µs/key) | Shaping before first frame (sampled µs/key) | Uncached-shaping calls before first frame (exact counts) |
| --- | ---: | ---: | ---: |
| Enter middle | 374.2 → 503.2 | 33.6 → 75.9 | 1 → 6 |
| Block close | 395.5 → 445.7 | 37.8 → 56.7 | 1 → 5 |
| String close | 411.5 → 466.1 | 43.3 → 98.7 | 1 → 5 |

All 20 counter runs per version and case built two frames before the current revision was painted. Both versions performed six uncached-shaping calls by settlement for middle Enter and string close. Block close performed eight → ten by settlement. Middle Enter display-map and layout samples were 100.3 → 99.9 µs/key before the first paint. Middle Enter CPU after first paint through settlement fell from 3.355 to 2.966 ms/key in the instrumented capture.

| Middle Enter sampled cost (µs/key) | Through first paint, tag → branch | First paint through settlement, tag → branch |
| --- | ---: | ---: |
| Foreground edit | 11.7 → 18.9 | Below the displayed resolution |
| Syntax/parser | 418.9 → 361.8 | 1,821.1 → 1,475.7 |
| Prepaint/draw | 140.1 → 185.7 | 369.1 → 310.9 |
| Primitive paint/replay | 122.9 → 162.9 | 458.0 → 503.9 |
| Display map/layout | 100.3 → 99.9 | 193.0 → 225.6 |
| Shaping | 33.6 → 75.9 | 71.9 → 32.3 |

Allocation leaf samples were sparse and cannot establish an allocation regression. The separate scroll wheel-operation capture attributed 14.7 → 16.7 µs/operation to paint and replay, including 4.1 → 5.6 µs on layer and replay call stacks. The separate log append capture attributed 12.2 → 15.2 µs/operation to replay. These sampled costs identify where to look. They are separate from the uninstrumented P3b and five-pair verdicts.

The separate scroll and log profiles found extra work in the glyph layer’s `Scene::pop_layer` and `push_to_batch` stacks. L-0202 borrows the original operation stream during pending-layer emission so the already-owned primitive supplies its typed batch and provenance. All 17 native rendering tests passed, including scroll replay. The Lab’s 141-frame independent Metal full-redraw log comparison passed.

The shape-input trace identified two newly exposed source rows and three gutter labels in the first-frame portion of middle Enter. Block and string close each added two first-frame source rows and two labels. The same syntax font can have several shaping runs because the boundaries prevent cross-style ligatures. L-0202 keeps those runs and inserts the covered ASCII text into CoreText once per line. The native `ascii_source_runs_match_incremental_core_text_insertion` test compares glyph IDs, positions, byte indices and layout metrics against incremental insertion. Non-ASCII text keeps its existing insertion path. All 18 native rendering tests, all three stale-worker tests and the independent Lab log redraw test passed after both changes.

#### Focused P3b ceilings

The v0.6.0 gate passed. On the migration, `scripts/check.sh --perf` exited 1. Scroll qualified within its ceilings. Two qualified rows exceeded both unchanged ceilings:

| Workload | Measured CPU / ceiling (ms) | Measured wall p10 / ceiling (ms) |
| --- | ---: | ---: |
| String close Immediate | 0.8857 / 0.8524 | 0.8151 / 0.7778 |
| Log append | 0.5970 / 0.5880 | 0.5529 / 0.5398 |

Middle Enter Immediate, Middle Enter Total and block-close Immediate had CPU A/A deltas of +4.69%, +4.96% and +4.18%. The unchanged gate returned the qualified regressions before a retry and left those rows unqualified in P3b. The separate paired comparisons qualify each arm independently.

#### Focused matched headless comparisons

The frozen v0.6.0 and focused branch releases used the original workloads and paired settings with G5 on, damage off and the Mac on mains power. Five alternating pairs followed the identical-binary controls. Timing is per key for typing and per operation for scroll and log.

| Case | CPU ms, v0.6.0 → branch | CPU change in each pair | Wall p10 change in each pair | Verdict |
| --- | ---: | --- | --- | --- |
| typing.immediate | 0.3547 → 0.3458 | -2.91%, +1.17%, -4.43%, -4.18%, -0.47% | -2.47%, -1.71%, -2.07%, -2.39%, -1.72% | INCONCLUSIVE |
| typing.total | 1.6668 → 1.6369 | -1.58%, -0.02%, -1.88%, -2.37%, -0.75% | -0.81%, -0.77%, -0.65%, -1.05%, -0.71% | NEUTRAL |
| newline-end.immediate | 0.7720 → 0.7764 | -0.12%, +0.43%, -0.38%, +3.43%, +4.72% | -0.28%, -0.42%, -0.84%, +2.21%, +0.76% | INCONCLUSIVE |
| newline-end.total | 3.2773 → 3.3413 | +2.39%, +1.95%, +0.58%, +2.76%, +2.34% | +0.43%, +1.17%, +1.62%, +2.64%, +0.80% | NEUTRAL |
| newline-middle.immediate | 0.8044 → 0.9167 | +15.28%, +11.52%, +13.90%, +13.87%, +11.82% | +11.80%, +11.75%, +12.08%, +12.78%, +12.50% | REGRESSION |
| newline-middle.total | 3.9994 → 3.7484 | -6.14%, -7.89%, -7.02%, -6.14%, -7.76% | -7.05%, -7.22%, -7.06%, -6.36%, -7.52% | GAIN |
| newline-start.immediate | 0.7377 → 0.7490 | +2.28%, +1.51%, +0.71%, +0.25%, +1.66% | +0.65%, +0.86%, -0.07%, -0.38%, +1.20% | NEUTRAL |
| newline-start.total | 3.0779 → 2.4898 | -18.14%, -19.18%, -19.61%, -20.03%, -18.44% | -18.67%, -19.10%, -19.24%, -19.09%, -18.93% | GAIN |
| scroll | 0.1458 → 0.1488 | +1.56%, +2.86%, +0.56%, +2.18%, +2.44% | +1.72%, +3.41%, +1.17%, +2.60%, +2.31% | INCONCLUSIVE |
| log | 0.5752 → 0.6004 | +3.50%, +4.72%, +3.18%, +4.39%, +5.00% | +3.44%, +5.02%, +4.08%, +4.20%, +4.51% | REGRESSION |

- typing-warm, tag: A/A 1.29%, all rows qualified.
- typing-warm, branch: A/A 0.89%, all rows qualified.
- typing-newline, tag: A/A 3.44% then 1.33%, all rows qualified.
- typing-newline, branch: A/A 3.45% then 1.59%, all rows qualified.
- scroll, tag: A/A 0.27%, all rows qualified.
- scroll, branch: A/A 0.37%, all rows qualified.
- log, tag: A/A 0.52%, all rows qualified.
- log, branch: A/A 0.47%, all rows qualified.

Pending at checkpoint: `typing-edit-matrix` (3/5 pairs complete).

Delimiter A/A qualified on both versions (largest deltas 1.41% on the tag and 1.49% on the branch). 3/5 matched pairs finished before the time limit. The incomplete matrix has no verdict.

| Partial delimiter comparison | CPU changes | Wall p10 changes |
| --- | --- | --- |
| block-close.immediate | +3.78%, +1.54%, +7.09% | +3.72%, +3.74%, +5.16% |
| block-close.total | +1.28%, +0.09%, +2.43% | +2.09%, +0.39%, +1.05% |
| string-close.immediate | +4.87%, +4.47%, +6.46% | +7.80%, +7.27%, +8.63% |
| string-close.total | -0.74%, -0.92%, +0.46% | -1.01%, -0.68%, +0.66% |

## R-LATEST-6a calendar

L-0191 retains the public `Binding<Option<chrono::NaiveDate>>`. Base uses jiff where a date is representable and switches to checked chrono arithmetic outside that range. The same Kit picker, grid, labels, focus and selection handlers serve both. The wide-date event carries the previous committed date so a late event cannot replace a newer owner value. No timestamp or time-zone conversion enters the date-only path.

The untouched v0.6.0 date-picker group passed all 27 tests. In the detached tag worktree, the existing keyboard fixture also passed inward moves at both chrono limits and all four transitions at the equivalent jiff boundaries. The original live extreme-year tests remain in place. Branch coverage adds round trips at the jiff limits, month paging to an extended leap day, cancellation, clearing and pointer selection at the chrono maximum.

| Ledger | Disposition | Evidence |
| --- | --- | --- |
| L-0017, L-0191 | Adapted. Kit consumes civil jiff dates where representable. Chrono supplies the rest of the same picker’s navigation. | Tagged key fixture and live inward, boundary, pointer, cancellation, clear and round-trip tests. |
| L-0034, L-0049 | Retained on Kit 0.12. Plain Kit calendars keep their jiff date limits. The RustUI date-only bridge opts into extended navigation. | Library tests and native controls retain keyboard preview, confirmation, range cancellation and disabled-day matching. |
| L-0050, L-0051, L-0055 | Retained. Use the existing Kit month headings, RTL grid and popup alignment. | `calendar_mirrors_week_month_and_year_positions` and both native multi-month controls. Visual sign-off remains with the owner. |
| L-0052 | Ported the 38 French and Arabic weekday and month translations from v0.6.0 into Kit’s catalog. | The native catalog test verifies the same lookup used by Kit for all 38 entries on the tag and the branch. |
| L-0053, L-0054 | Retained the accessible trigger and RustUI locale week rules and date formatting. | `rtl_multi_month_navigation_and_date_picker_accessibility_are_exposed`, `trigger_name_defaults_to_visible_label_and_stays_stable_for_selected_values`, and `calendar_uses_locale_week_rules_and_date_format`. |

The headless Lab’s `calendar` and `calendar-wide` modes measure the same bounded RustUI picker and real text system. Each operation dispatches a navigation key and draws. The fixture verifies that navigation leaves the binding unchanged until confirmation. The same workload ran on a detached tag checkout, the branch, and a post-PR #9 foundation control. The fixture opens a fixed-size picker, warms 32 operations and samples 1,000 actions per arm. Each run uses the pinned release build, the original lockfile for that arm and the same native text system.


### R-LATEST-6a calendar timing

| Comparison | Tag or control A/A peak | Ticket A/A peak | Median CPU ms per key | CPU change in each pair | Wall p10 change in each pair | Result |
| --- | ---: | ---: | ---: | --- | --- | --- |
| v0.6.0 ordinary | 2.10% | 0.79% | 0.2715 → 0.4021 | +49.06%, +47.24%, +48.28%, +44.40%, +43.70% | +77.38%, +77.26%, +78.06%, +76.14%, +75.96% | REGRESSION |
| v0.6.0 extended year | 1.31% | 1.89% | 0.3031 → 0.4607 | +51.25%, +52.78%, +51.98%, +50.84%, +52.03% | +83.46%, +84.29%, +84.52%, +82.01%, +84.18% | REGRESSION |
| Post-PR #9 foundation ordinary | 0.98% | 0.23% | 0.3975 → 0.4007 | +1.01%, -0.69%, -1.14%, -0.55%, +1.74% | +0.07%, +0.37%, -0.72%, -0.09%, +1.31% | NEUTRAL |

The ordinary regression was present in the foundation before R-LATEST-6a. The foundation’s picker disabled extended-year navigation, so the wide result compares only with v0.6.0.

Separate 6,000-operation Samply captures of ordinary navigation sampled 160.5, 253.5 and 254.5 µs/key on window-layout stacks for v0.6.0, the foundation and this ticket respectively. Prepaint stacks sampled 36.4, 96.4 and 99.5 µs/key. Date arithmetic sampled 5.6, 1.2 and 1.8 µs/key. Stack categories can overlap. Both latest builds spend much more time drawing while dispatch effects flush. The profile leaves the exact cause of the additional redraw work open.

### R-LATEST-6a headless acceptance

P3b passed at v0.6.0. The branch qualified every A/A row on the first attempt and failed six workload ceilings. Warm typing Total was neutral over five pairs. Warm Immediate, start Enter Immediate, end Enter Immediate and Total, and scroll remain inconclusive. Middle Enter Immediate regressed 12.39% CPU and 12.14% wall p10, while middle Enter Total gained 6.20% CPU and 6.23% wall p10. [R-PERF-1 blockers](KNOWN-FAILURES.md#r-perf-1-blockers-for-r-latest-v)

### R-LATEST-7 native platforms

| Ledger | Disposition | Verification |
| --- | --- | --- |
| L-0237 | Linux uses Fast's Wayland backend by default. Opt into Fast's X11 backend with `cargo run -p rustui-playground --features rustui/x11`. | The hosted workspace suite passes. On both versions, each backend opens and draws a native window. |
| L-0238 | Fast 0.1.20 supplies the Windows software partial-redraw planner. | Hosted Windows passes `fast::partial::tests`, including unchanged frames and copy-on-scroll damage. Interactive DirectX pixel parity remains pending. |
| L-0239 | Fast 0.1.20 supplies the Windows first-frame local wake. | The tagged and current hosted Windows runs pass `fast::frame_schedule::tests`, including initial windows, request coalescing and worker replacement. Interactive first paint after idle remains pending. |
| L-0240 | Move five unused Zed-engine mirrors into `archive/pre-fast/crates/`. | Compare all 262 tracked paths, bytes and modes to the frozen v0.6.0 tree and run the locked platform graph guard. |
| L-0241 | Send GPUI's host select-all shortcut in the grid, color-picker and stale-rendering tests. The Playground document-start check sends Cmd-Up on macOS and Ctrl-Home on Linux and Windows. | The original assertions pass in both hosted workspace suites. |
| L-0242 | Windows Lab uses `GetProcessTimes` for process user and kernel CPU. Unix keeps `getrusage`. | `process_cpu_counts_both_user_and_system_without_sleep_wall_time` passes on Windows. |
| L-0243 | Windows links the Lab without macOS's `dlsym` event driver. A direct request for that diagnostic path fails explicitly. | `macos_native_input_is_rejected_on_windows` passes on Windows. |

Fast's published Windows manifests omit the `serde_json` dependency used by their own native test modules. The Windows runner supplies that dependency and embeds the release's application manifest for Common Controls v6 when linking the test executable in its temporary worktree. The original suites pass with the cases requiring an interactive desktop still ignored. [Windows verification](KNOWN-FAILURES.md#r-latest-7-native-platforms)

## R-PERF-1 foreground editing and log append

The before/after comparison uses the release tag, the exact pre-ticket commit `754acc52` and the candidate built from `2f297bf4`. Each runs the original P3b command and its identical-binary A/A. The matched runs alternate tag → candidate → pre-ticket, then pre-ticket → candidate → tag. All three use the same locked release build, native headless settings and AC power. A row with a failed A/A stays inconclusive even when all five paired observations agree.

L-0202 tracks the exact typing work on both the borrowed and copied text paths. For middle Enter, Kit 0.12 resolves the cursor's scroll position before selecting the visible lines in `input/base/element.rs`. The tagged editor selects lines using its earlier scroll position and reveals the caret on the following frame. The shape-input trace identifies the five extra first-paint requests as the source rows defining `value_5004` and `value_5005` and gutter labels 5005–5007. Both versions reach six counted shapes by settlement. Restoring the old order would change what the user sees on the first frame.

The earlier 180-key CPU profile measured 33.6 µs of shaping per middle Enter on the tag and 75.9 µs on the migration. The encompassing draw-root stacks took 374.2 and 503.2 µs respectively. Sprite sorting used about 14.9 µs per middle Enter and 5.3 µs per log append on the migration. These sampled stacks overlap. The measurements cover the complete stack and do not isolate font-metric lookup.

Apple shaping now caches the face metrics in font units for each immutable FontId. The CoreText runs keep their original font, size and ligature boundaries. `syntax_runs_read_native_metrics_once_per_face_across_sizes` checks the ascent and descent at three sizes and counts two native reads for fifteen runs across two faces. To run the Apple library test from published sources, supply Fast 0.1.20's upstream test fonts and the sibling rounded-clip and X11 fixture modules in a disposable workspace. The test-only direct-damage policy module also needs its parent module's MetalRenderer import.

Scene sorting packs the draw order, texture index, tile and original position into one 64-bit key when each fits 16 bits. Larger fields or batches use the original 128-bit comparison. `sprite_keys_use_one_word_only_when_all_four_fields_fit` compares both paths with a stable sort at each boundary and checks that a fitting batch never allocates wide keys. The original stable-order, high-bit and rotated-sprite damage tests also passed. The packaged core library's tests require Fast's upstream test-only fonts, orientation fixture and perf macro. Its hand-built interactive-text fixture exercises the legacy wrap-boundary path with `backend_rows: None`.

### Work per scripted edit and append

The work fixture ran each operation on both revisions with the P2 counters enabled. Each operation recorded its delta in rendered view types, computed layout-node IDs, prepainted elements, kept insertions and replay. The first tag counter fixture inherited the enclosing migration Cargo configuration and Cargo rejected its lockfile. Restaging at a canonical temporary path outside the repository ran the tagged probes with their original lockfile. The profiled and timed binaries use the ordinary release sources.

| Sequence | Frames | Rendered views | Layout nodes | Prepaints | Kept insertions | Replayed | Invalidating entities |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 200 keys, v0.6.0, either text mode | 223 | 452 | 4,048 | 6,764 | 2,453 | 222 | 414 |
| 200 keys, candidate, either text mode | 223 | 451 | 4,045 | 6,760 | 3,345 | 222 | 414 |
| 100 log appends, v0.6.0 | 100 | 100 | 7,022 | 6,622 | 200 | 100 | 100 |
| 100 log appends, candidate | 100 | 100 | 6,900 | 6,500 | 200 | 100 | 100 |

The only missing view render in either typing mode was the empty NotificationList on the first key. That key accounts for all three fewer layout nodes (the list view and two divs) and all four fewer prepaints (the list view and three divs). Frame counts matched for every key, and the other 199 keys had the same render, layout and prepaint totals. For every key, the candidate’s increase in kept primitive insertions equalled four times that key’s frame count. The typed Editor and TextElement account for the same number of layouts as their tagged counterparts. Both modes notified 414 views. WindowState skips the notification layer when its tracked list is empty. The pixel mismatch already exists before the first keystroke. [Kit notification layer](../../../crates/rustui-gpui-component/src/root.rs#L334)

On the first three keys the painted scenes contained 10 quads and one path at v0.6.0, and 14 quads and one path on the candidate. All ten original quad descriptions were present. The four additional quads had the same dark fill and 2,272 × 1,400 scaled-pixel bounds as the rounded background. One had square corners and three had 12-pixel corners. This matches Fast’s division of one rounded fill into an interior and four edge strips. The counter delta across all 223 frames was 892. The trace establishes the extra primitive count; it did not isolate a CPU cost for that split. [Fast quad split](../../../crates/rustui-gpui-fast/src/window.rs#L5481)

Both log arms built one frame per append with the same number of insertions and replays. At the second append the migrated list skipped 61 offscreen rows. Each skipped row saved one stateful div and one shared-string layout and prepaint. This accounts for the entire difference of 122 in each counter.

On macOS, `python3 scripts/perf/test_text_scene_work.py` runs both work assertions and the adjacent native controls. It requires the `vendor/gpui-fast` Git objects locally. It restores the upstream test-only fixtures in a temporary directory and checks that the only additional locked packages are the two upstream test tools. The release uses the repository lockfile.

### Five paired runs against each baseline

Values are median paired changes per operation. The decision uses all five CPU and wall-p10 differences and the A/A of both executables. A single value outside the neutral range prevents a neutral result. The absolute P3b verdict is a separate gate. [Ceilings and blockers](KNOWN-FAILURES.md#r-perf-1-absolute-ceilings)

| Workload | CPU / wall p10 vs v0.6.0 | Result | CPU / wall p10 vs pre-ticket | Result |
| --- | ---: | --- | ---: | --- |
| typing.immediate | -4.31% / -3.42% | Inconclusive (A/A) | -1.46% / -1.62% | Inconclusive (A/A) |
| typing.total | -1.64% / -1.29% | Inconclusive | -0.72% / -0.78% | Neutral |
| newline-start.immediate | +1.43% / -0.09% | Inconclusive | -0.78% / +0.44% | Neutral |
| newline-start.total | -18.28% / -18.62% | Gain | -1.16% / -0.22% | Neutral |
| newline-middle.immediate | +10.43% / +10.65% | Regression | -2.25% / -0.86% | Inconclusive |
| newline-middle.total | -6.53% / -7.21% | Gain | -0.72% / -0.56% | Neutral |
| newline-end.immediate | -0.48% / -1.22% | Inconclusive | +2.32% / -0.77% | Inconclusive |
| newline-end.total | +2.30% / +0.96% | Inconclusive | -0.55% / -0.09% | Inconclusive |
| block-close.immediate | +6.72% / +4.63% | Regression | -0.91% / -1.50% | Inconclusive |
| block-close.total | +1.92% / +1.71% | Inconclusive | -0.96% / -0.10% | Neutral |
| string-close.immediate | +7.63% / +6.99% | Regression | -1.34% / -0.34% | Neutral |
| string-close.total | +0.77% / +0.56% | Inconclusive | -0.24% / -0.54% | Neutral |
| scroll | +1.45% / +1.60% | Neutral | -1.08% / -1.16% | Neutral |
| log | +3.31% / +3.10% | Inconclusive | -0.60% / -1.43% | Inconclusive |

<details>
<summary>Paired changes and maximum absolute CPU or wall A/A per row</summary>

**v0.6.0**

| Workload | A/A baseline / candidate | Pair 1 | Pair 2 | Pair 3 | Pair 4 | Pair 5 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| typing.immediate | 2.09% / 5.12% | -4.31% / -3.09% | -2.29% / -3.48% | -5.50% / -3.82% | -0.74% / -2.92% | -5.15% / -3.42% |
| typing.total | 0.72% / 1.87% | -1.64% / -0.85% | -0.77% / -1.65% | -3.01% / -1.76% | -0.05% / -0.58% | -2.78% / -1.29% |
| newline-end.immediate | 1.90% / 1.09% | -0.55% / +0.04% | +0.40% / -1.53% | -0.84% / -1.22% | +4.94% / -0.05% | -0.48% / -1.66% |
| newline-end.total | 2.20% / 1.08% | +3.06% / +1.80% | +2.30% / +0.96% | +1.26% / +0.94% | +1.90% / +0.83% | +2.73% / +1.10% |
| newline-middle.immediate | 0.91% / 2.22% | +14.61% / +11.72% | +10.32% / +10.09% | +7.29% / +10.14% | +10.43% / +10.65% | +14.00% / +12.15% |
| newline-middle.total | 0.53% / 1.54% | -5.35% / -6.33% | -7.63% / -7.57% | -7.56% / -7.36% | -6.53% / -7.21% | -6.00% / -6.77% |
| newline-start.immediate | 1.26% / 1.25% | +2.22% / +0.21% | -0.24% / -0.52% | +1.43% / +0.76% | +3.55% / -0.20% | +0.20% / -0.09% |
| newline-start.total | 0.24% / 0.40% | -17.19% / -18.61% | -20.78% / -18.62% | -18.28% / -18.35% | -18.27% / -18.83% | -18.80% / -19.10% |
| block-close.immediate | 0.74% / 0.24% | +6.72% / +5.54% | +1.64% / +3.66% | +16.77% / +5.89% | +9.00% / +4.63% | +6.67% / +4.23% |
| block-close.total | 0.91% / 1.10% | +3.07% / +3.32% | +1.92% / +1.71% | +7.69% / +5.46% | +1.82% / +1.32% | +1.35% / +0.66% |
| string-close.immediate | 0.57% / 1.11% | +3.14% / +6.88% | +8.18% / +7.05% | +16.54% / +10.10% | +6.92% / +6.86% | +7.63% / +6.99% |
| string-close.total | 0.90% / 0.68% | -1.63% / -1.68% | +0.98% / +1.14% | +6.31% / +2.19% | +0.12% / +0.05% | +0.77% / +0.56% |
| scroll | 1.26% / 0.33% | +1.45% / +1.69% | +2.28% / +1.55% | +1.53% / +1.44% | +1.02% / +1.98% | +1.27% / +1.60% |
| log | 0.40% / 0.68% | +4.66% / +3.93% | +2.23% / +2.54% | +3.68% / +3.27% | +3.31% / +3.10% | +2.72% / +2.45% |

**Pre-ticket**

| Workload | A/A baseline / candidate | Pair 1 | Pair 2 | Pair 3 | Pair 4 | Pair 5 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| typing.immediate | 0.94% / 5.12% | -1.25% / -1.30% | -0.07% / -1.98% | -2.94% / -1.84% | -1.46% / -1.62% | -2.34% / -0.78% |
| typing.total | 0.46% / 1.87% | -0.72% / -0.78% | +0.31% / -1.10% | -1.82% / -0.90% | -0.08% / -0.03% | -1.26% / -0.14% |
| newline-end.immediate | 1.40% / 1.09% | -2.98% / +0.40% | +2.90% / -0.94% | -1.58% / -1.34% | +3.47% / +1.04% | +2.32% / -0.77% |
| newline-end.total | 0.70% / 1.08% | -0.77% / +0.35% | +3.08% / +0.32% | -0.55% / -0.67% | -0.62% / -0.84% | +1.41% / -0.09% |
| newline-middle.immediate | 0.71% / 2.22% | +2.59% / -0.29% | -3.08% / -0.86% | -5.23% / -1.82% | -2.25% / -1.55% | +4.41% / +1.08% |
| newline-middle.total | 0.85% / 1.54% | +1.76% / -0.56% | -2.01% / -1.17% | -0.72% / -0.41% | -2.48% / -2.23% | +1.56% / +0.10% |
| newline-start.immediate | 2.65% / 1.25% | +2.03% / +0.46% | -2.06% / +0.00% | -0.78% / -0.26% | +2.63% / +0.52% | -1.41% / +0.44% |
| newline-start.total | 1.19% / 0.40% | +0.44% / +0.66% | -2.17% / -0.56% | -1.73% / +0.18% | +0.55% / -0.22% | -1.16% / -0.93% |
| block-close.immediate | 0.88% / 0.24% | -0.42% / -0.08% | -3.43% / -1.50% | -0.78% / -3.88% | -0.91% / -0.49% | -2.18% / -1.67% |
| block-close.total | 0.56% / 1.10% | +0.00% / +0.41% | -0.34% / -0.10% | -0.96% / +0.81% | -1.27% / -1.09% | -1.47% / -2.05% |
| string-close.immediate | 1.09% / 1.11% | -2.84% / -1.48% | +0.75% / -0.30% | -2.33% / -0.34% | -0.59% / -0.12% | -1.34% / -0.96% |
| string-close.total | 0.78% / 0.68% | -1.85% / -0.97% | -0.22% / -0.54% | -0.84% / -1.14% | -0.17% / -0.32% | -0.24% / +0.12% |
| scroll | 0.25% / 0.33% | +0.86% / -0.50% | -1.68% / -2.24% | -1.08% / -1.16% | -0.01% / +0.28% | -1.52% / -1.19% |
| log | 1.25% / 0.68% | -0.51% / -0.55% | -3.48% / -3.56% | -0.60% / -1.43% | -1.55% / -2.21% | -0.48% / -0.79% |

</details>

The median CPU time for first paint after middle Enter was 0.8071 ms at v0.6.0, 0.9180 ms before this ticket and 0.9017 ms with both changes. Block close took 0.8152, 0.8742 and 0.8621 ms respectively. String close took 0.8254, 0.8894 and 0.8774 ms. Log append took 0.5751, 0.6008 and 0.5946 ms per append. These are medians of the individual arms. The paired percentages above use adjacent runs to account for drift.

### Middle Enter before first paint and through settlement

Samply sampled each frozen release executable at 2 kHz across 180 middle Enter edits. Each interval starts at the foreground edit and ends at its first painted revision. The settlement row covers the remaining work through worker completion. Values are sampled CPU microseconds per key. Draw-root and allocator rows overlap the categories above them. These profiles identify where work ran. The five-pair uninstrumented measurements determine the verdict.

| Phase or stack | v0.6.0 | Pre-ticket | Candidate |
| --- | ---: | ---: | ---: |
| Foreground edit | 17.2 | 20.9 | 8.6 |
| Syntax/parser | 462.5 | 426.0 | 389.6 |
| Display map/layout | 109.3 | 98.4 | 97.5 |
| Shaping | 34.3 | 61.4 | 84.2 |
| Prepaint/draw | 101.2 | 130.6 | 168.7 |
| Paint/primitive replay | 75.4 | 164.0 | 145.6 |
| Draw-root stack | 325.4 | 417.6 | 453.6 |
| Allocator leaf | 0.0 | 3.4 | 0.0 |
| All first-paint samples | 911.2 | 1017.0 | 991.9 |
| All post-paint samples through settlement | 3294.5 | 2878.5 | 2921.2 |

Both versions make six uncached shaping calls by settlement. The two new source lines and three gutter labels are visible in the candidate’s first paint. The per-face cache reduces native metric queries within those shapes. First-paint shaping still cost 84.2 µs per key on the candidate and 34.3 µs on the tag in this capture. The allocator row counts sampled leaves. The font and sprite tests establish work reductions; their separate timing effects remain unverified.

### Next controlled comparisons

1. Isolate the rounded-quad split using the same design with and without the split. Compare CPU, GPU time and energy, require identical pixels and rerun Stage G damage correctness before choosing a path. The four extra quads per frame establish a work count. Their individual timing cost remains unknown.
2. Profile first-paint prepaint/draw and glyph shaping separately. Identify each newly visible source or gutter row and distinguish its shaping from repeated work. Preserve early caret reveal unless a controlled alternative improves the measured result and passes the behaviour checks.
3. For L-0202 compare the startup RGBA buffers from v0.6.0, the exact pre-ticket head and the candidate. Locate differing regions and channels, then identify which primitives own the pixels. The full-frame hashes localize the difference to before this ticket. They do not identify the responsible primitive.

Keep the original budgets, all nine injected-work controls and historical captures. Record the frozen build identities, raw A/A and five pairs and the profile for each individual change. Regression, inconclusive timing, pending energy or pending visual evidence keeps the corresponding gate open.

## R-PERF-1c rounded-quad split

With `RUSTUI_DIAGNOSTIC_UNSPLIT_ROUNDED=1`, Fast’s `Window::insert_quad` inserts one original rounded quad. The switch is off by default. Rectangular borders retain their existing treatment. The default rounded path computes an interior and four masked strips; `fast::scene::insert_bounded_pieces` can share one draw order between them. The diagnostic uses ordinary scene insertion, replay, damage tracking and Metal shaders on the same release source. [Insertion](../../../crates/rustui-gpui-fast/src/window.rs#L5433) · [Draw order](../../../crates/rustui-gpui-fast/src/fast/scene.rs#L650)

`rounded_split_and_unsplit_match_in_light_dark_and_scroll` checks the work difference (five pieces versus one), native light/dark Metal output and eight retained scroll frames against independent full redraws, including reversal. All 20 rendering tests passed with the switch off and on, including partial redraw, retained-frame verification and bidirectional scroll repair. The independent 141-frame Lab log oracle also passed in both processes.

With `RUSTUI_DIAGNOSTIC_CACHED_ROUNDED=1` on macOS, each solid opaque rounded quad occupies one logical primitive in paint order, replay and damage tracking. Metal caches four conservative edge insets for each combination of corner radii and border widths. It binds that immutable buffer for the opaque interior at the logical quad’s original depth. The ordinary color pass shades the remainder because its strict Greater depth test rejects pixels already covered by the interior. Changes to position, clip or size reuse the same geometry. A full cache or failed allocation uses the ordinary rounded shader. Nonopaque fills keep the existing split. Both diagnostics are off by default. [Metal geometry cache](../../../crates/rustui-gpui-fast-apple/src/fast/rounded_interiors.rs)

### Startup pixel ownership

The same scripted typing fixture produced the following SHA-256 over raw RGBA bytes. Removing and restoring scene primitives took place only in disposable measurement builds. Each restored readback exactly matched its original.

| Source and geometry | Startup SHA-256 |
| --- | --- |
| v0.6.0 | `41ccf2ea5cf78362bc620a020846f59356b1308ab9cdd845fa6c67e04fa87fb3` |
| Pre-ticket, candidate split and candidate unsplit | `115d66b5883d895e9d364479ddb9b3f4e14a2ff162ffef8d93389432f46d579b` |

All 5,900 differing pixels were within x=204…236 and y=162…1461 of the 2,400 × 1,600 capture. Red changed at 2,360 pixels, green at 2,360, blue at 5,900 and alpha at zero. Signed channel changes ranged from −2 to +2 (red/green) and −3 to +2 (blue). Each scene contained exactly one painted path and zero shadows. Removing the path from both scenes left zero differing pixels. Removing monochrome glyphs from both left all 5,900 differences. The version differences were already present at startup before an edit. The original L-0202 work counts continue to apply.

A second control removed only the indent-guide paint call in the Kit editor on the tag and the pre-ticket build. Each image matched the corresponding all-paths-omitted image byte for byte. The two no-guide images also matched each other. The owning call is [the editor indent-guide path](../../../crates/rustui-gpui-base/src/input/base/element.rs#L4955), at line 4089 on the tag. The split accounted for zero startup pixel differences. This control covers startup; the other 400 typing captures retain their existing parity requirement.

### Isolated paired measurements

Fresh startup readbacks from the final renderer in shipping and cached modes also matched the pre-ticket RGBA SHA-256 byte for byte.

The [measurement data](r-perf-1c-measurements.json) contain the binary and source identities, A/A controls, individual arm medians and paired deltas. The CPU study uses the pinned release benchmarks with G5 enabled, damage disabled and the shipping display-sync setting. Each timed arm has 2,000 common operations or 100 separately initialized rare edits. The Lab CPU fixture uses a test window and measures editing and scene construction. Its CPU numbers do not include a native Metal encoder; the Metal command-buffer timings below were measured separately. Warm typing requires both Immediate and Total to qualify. Mixed pairs and failed controls leave the gate open. Negative percentages mean unsplit used less time.

| Workload | Split → unsplit CPU (ms/op) | Median paired CPU / wall p10 | Split → unsplit verdict | Cached CPU | Cached vs split | Cached vs pre-ticket | Cached vs v0.6.0 |
| --- | ---: | ---: | --- | ---: | --- | --- | --- |
| typing.immediate | 0.3273 → 0.3234 | -1.09% / -0.21% | INCONCLUSIVE | 0.3281 | +0.97% NEUTRAL | +0.43% INCONCLUSIVE | -2.91% INCONCLUSIVE |
| typing.total | 1.5997 → 1.5910 | -0.45% / -0.16% | INCONCLUSIVE | 1.6009 | +0.32% NEUTRAL | +0.97% INCONCLUSIVE | -0.77% NEUTRAL |
| newline-middle.immediate | 0.8934 → 0.8864 | -0.37% / -0.61% | INCONCLUSIVE | — | — INCONCLUSIVE (A/A) | — INCONCLUSIVE (A/A) | — INCONCLUSIVE (A/A) |
| newline-middle.total | 3.7128 → 3.7092 | -0.35% / +0.25% | NEUTRAL | — | — INCONCLUSIVE (A/A) | — INCONCLUSIVE (A/A) | — INCONCLUSIVE (A/A) |
| block-close.immediate | 0.8891 → 0.8810 | +0.93% / +0.24% | INCONCLUSIVE (A/A) | 0.8821 | -0.79% INCONCLUSIVE (A/A) | -2.57% INCONCLUSIVE (A/A) | +4.96% INCONCLUSIVE (A/A) |
| block-close.total | 15.5185 → 15.5236 | +0.37% / +0.53% | INCONCLUSIVE (A/A) | 15.5958 | +0.25% INCONCLUSIVE (A/A) | +0.20% NEUTRAL | +1.61% INCONCLUSIVE |
| string-close.immediate | 0.9060 → 0.9294 | +1.81% / +0.04% | INCONCLUSIVE (A/A) | 0.9234 | +0.71% INCONCLUSIVE | -0.89% INCONCLUSIVE | +8.51% REGRESSION |
| string-close.total | 12.3724 → 12.3675 | +0.19% / +0.85% | NEUTRAL | 12.4231 | +0.82% NEUTRAL | -0.04% INCONCLUSIVE | +1.46% INCONCLUSIVE |
| scroll | 0.1464 → 0.1482 | +0.46% / +1.12% | INCONCLUSIVE | — | — PENDING | — PENDING | — PENDING |
| log | 0.5841 → 0.5847 | +0.06% / -0.08% | NEUTRAL | — | — PENDING | — PENDING | — PENDING |

The schedule reserved the remaining time for full 2,000-operation split and unsplit scroll and log arms before either workload started. The cached comparisons with the pre-ticket and release binaries for these workloads remain pending. Their separate five-pair GPU results are below.

For the requested middle Enter and delimiter comparisons, the release runner selected the three named edit cards before any fixture setup. It omitted start/end Enter and eight unrelated matrix cards from these paired runs. All three source versions used the identical selection. A local file search also ran during the middle-Enter A/A window. The table retains the measured controls and all five pairs. Each arm ran the unchanged middle Enter, block-close and string-close fixtures and their final text and scene assertions 100 times each, with fresh A/A controls on all five arms. The separate P3b ceiling gate used every original workload and all 14 rows.

Original P3b on the default split path: 9/14 within both ceilings on qualified controls; 4 exceeded a qualified ceiling and 1 remained unqualified (exit 1). Qualified ceiling misses: block-close.immediate, block-close.total, log, string-close.immediate. Unqualified: newline-middle.immediate.

Middle Enter Immediate on the default path was **0.8729 ms CPU/key** in the P3b control, against the ticket target of **≤0.831 ms** and the historical **0.807 ms**. Its CPU A/A was +4.12%, outside the ±3% band. The table gives the independently measured unsplit and cached values when those arms qualified.

### Metal timings and primitive counts

The split/unsplit treatments use the same Metal fixture and explicit completed-buffer GPU start and end timestamps. Readbacks render the first painted revision or settled scene into a texture. Submitted times sum the ordinary Metal command-buffer intervals attributed to the operation. Interval-union times count overlaps once. Both describe this headless workload. Counts below sum quads, paths, shadows, underlines, monochrome/subpixel/polychrome sprites and surfaces in the captured scene. First two operations in each arm were excluded from GPU medians. A GPU-time comparison needs both A/A arm changes within ±3% and five consistent paired results.

| Workload and frame | Primitives split → unsplit (median) | GPU ms split → unsplit | Median GPU difference | A/A split / unsplit | Five-pair result |
| --- | ---: | ---: | ---: | ---: | --- |
| block-close.first | 1006 → 995 | 0.2755 → 0.7033 | +155.60% | -0.09% / +0.59% | REGRESSION |
| block-close.interval-union | — | 0.4972 → 1.2735 | +156.07% | +0.74% / -0.30% | REGRESSION |
| block-close.settled | 1006 → 995 | 0.2659 → 0.7169 | +164.29% | +0.62% / -7.40% | INCONCLUSIVE (A/A) |
| block-close.submitted | — | 0.5449 → 1.7491 | +219.26% | +1.15% / -9.58% | INCONCLUSIVE (A/A) |
| log.interval-union | — | 0.2412 → 0.2432 | +0.83% | +0.16% / +1.30% | NEUTRAL |
| log.settled | 765.5 → 765.5 | 0.2385 → 0.2400 | +0.54% | -0.17% / +0.25% | NEUTRAL |
| log.submitted | — | 0.2412 → 0.2432 | +0.83% | +0.16% / +1.30% | NEUTRAL |
| newline-middle.first | 989 → 978 | 0.2744 → 0.7070 | +158.33% | -0.66% / +0.01% | REGRESSION |
| newline-middle.interval-union | — | 0.5165 → 1.2760 | +147.82% | +4.38% / +2.64% | INCONCLUSIVE (A/A) |
| newline-middle.settled | 989 → 978 | 0.2681 → 0.7004 | +161.02% | -2.82% / -0.03% | REGRESSION |
| newline-middle.submitted | — | 0.5220 → 1.6922 | +223.18% | +2.38% / -9.68% | INCONCLUSIVE (A/A) |
| scroll.interval-union | — | 0.2686 → 0.2688 | +0.22% | -0.83% / +1.35% | NEUTRAL |
| scroll.settled | 684 → 684 | 0.2635 → 0.2645 | -0.25% | -0.75% / -0.54% | NEUTRAL |
| scroll.submitted | — | 0.2686 → 0.2688 | +0.22% | -0.83% / +1.35% | NEUTRAL |
| string-close.first | 1018 → 1007 | 0.2759 → 0.7034 | +155.35% | +0.55% / -0.38% | REGRESSION |
| string-close.interval-union | — | 0.5227 → 1.2753 | +146.30% | -1.61% / +0.01% | REGRESSION |
| string-close.settled | 1018 → 1007 | 0.2696 → 0.6926 | +158.88% | +1.82% / -0.53% | REGRESSION |
| string-close.submitted | — | 0.5254 → 1.6399 | +198.16% | +1.16% / -5.03% | INCONCLUSIVE (A/A) |
| typing.first | 793.5 → 786.5 | 0.2652 → 0.6971 | +162.41% | -0.71% / +0.30% | REGRESSION |
| typing.interval-union | — | 0.4212 → 1.2670 | +200.50% | +13.73% / -0.29% | INCONCLUSIVE (A/A) |
| typing.settled | 793.5 → 786.5 | 0.2603 → 0.7165 | +175.89% | -0.45% / -4.28% | INCONCLUSIVE (A/A) |
| typing.submitted | — | 0.6743 → 1.9504 | +189.98% | -9.04% / -0.17% | INCONCLUSIVE (A/A) |

23/30 independent-process RGBA captures matched. Every settled frame matched. Separate runs of the same edit also produced different first-paint images with the geometry setting held fixed. The data give the count and bounds for each mismatch.

For the transient frames, a separate control froze each actual editor display list. It replayed the same non-rounded paint operations, chose split or unsplit for each original rounded quad, finished the scene, and compared the complete Metal readback to the original immutable frame. All 36 readbacks matched exactly across the first paint and settlement of three fresh operations for each of middle Enter, block close and string close. Frozen replay with the original geometry was the positive control.

**Cached interior against the default split.** The separate same-build Metal trial used eight common operations and four independently initialized rare operations in each arm, discarding the first operation from each arm median. Times are GPU milliseconds for the complete scene readback. The data contain all A/A medians and five paired percentages.

| Scene and frame | Primitives split → cached | Split → cached GPU ms | Paired change | A/A split / cached | Result |
| --- | ---: | ---: | ---: | ---: | --- |
| block-close.first | 1006 → 1002 | 0.2775 → 0.3017 | +8.21% | -0.30% / +0.95% | INCONCLUSIVE |
| block-close.settled | 1006 → 998 | 0.2688 → 0.3000 | +11.66% | +4.05% / +1.64% | INCONCLUSIVE (A/A) |
| log.settled | 693.5 → 693.5 | 0.2361 → 0.2355 | -0.16% | -0.63% / +0.62% | NEUTRAL |
| newline-middle.first | 989 → 985 | 0.2749 → 0.3012 | +9.02% | +1.01% / +1.01% | INCONCLUSIVE |
| newline-middle.settled | 989 → 981 | 0.2659 → 0.2920 | +9.93% | +0.78% / -17.95% | INCONCLUSIVE (A/A) |
| scroll.settled | 684.5 → 684.5 | 0.2674 → 0.2619 | -2.26% | -1.68% / +4.82% | INCONCLUSIVE (A/A) |
| string-close.first | 1018 → 1014 | 0.2764 → 0.3059 | +10.53% | +0.27% / -0.22% | REGRESSION |
| string-close.settled | 1018 → 1010 | 0.2671 → 0.2953 | +10.87% | +0.42% / -2.29% | REGRESSION |
| typing.first | 785.5 → 781.5 | 0.2630 → 0.2934 | +11.55% | +0.52% / -0.61% | REGRESSION |
| typing.settled | 785.5 → 781.5 | 0.2586 → 0.2889 | +11.52% | -0.65% / -1.38% | REGRESSION |

On the 2,272 × 1,400 scaled-pixel startup editor panel (12-pixel radii), the shipping interior mask covered 2,258.586 × 1,394.4297, about 3,149,439 square pixels. The cached prototype’s conservative insets left a 2,246 × 1,374 interior (3,086,004 square pixels). About 63,435 more square pixels remain for shaped rendering, and the prototype adds an interior draw call for each eligible logical quad. [Existing interior calculation](../../../crates/rustui-gpui-fast/src/window.rs#L5363) · [Cached Metal pass](../../../crates/rustui-gpui-fast-apple/src/fast/rounded_interiors.rs)

The qualified typing and string-close first-paint GPU regressions rule out enabling this prototype. A subsequent design would cache the original largest-interior geometry with its subpixel snapping and batch the per-quad cache indices into one instanced opaque draw. The present experiment establishes the area and submission differences; it does not apportion the residual GPU time between them.

Energy per operation is **PENDING**. Spotlight indexing reached 87.7% of one core on this mains-powered Mac, with other applications active. The diagnostic stays off. The owner’s default decision and the Stage G/P performance gates remain open.

### Delimiter first-paint attribution

Separate release builds timed the foreground thread inside [uncached line shaping](../../../crates/rustui-gpui-fast/src/fast/text.rs#L799). The probe stopped its first interval at the first painted editor revision and its second interval at settlement. Each measured arm used 20 fresh edits per delimiter. These are scoped thread-CPU measurements; they cannot partition all foreground and background process CPU into percentages. The uninstrumented isolated experiment above measures the total effect of toggling rounded geometry.

| Operation | First-paint calls tag / split / unsplit | Shaping CPU µs tag / split / unsplit | Split minus tag, µs | Tag → split shaping result |
| --- | ---: | ---: | ---: | --- |
| block-close | 3 / 6 / 6 | 26.04 / 48.98 / 46.77 | +23.27 | INCONCLUSIVE (A/A) |
| string-close | 3 / 6 / 6 | 30.23 / 75.56 / 77.79 | +45.48 | REGRESSION |

- block-close showed a descriptive difference of +7.95 µs/key in whole-operation Immediate CPU when the split was removed. The paired verdict was INCONCLUSIVE (A/A).
- string-close showed a descriptive difference of +16.60 µs/key in whole-operation Immediate CPU when the split was removed. The paired verdict was INCONCLUSIVE (A/A).

A causal fraction attributable to shaping requires isolating the extra shaping without delaying visible content. That belongs to R-PERF-1d. The two scopes above have different clocks and baselines; subtracting their medians would not identify a residual cause.

Across the full check, 1,912 Rust tests passed and seven were ignored. Seven normal Lab budgets passed, both typing budgets failed and all nine injected-work controls rejected extra work. Total: **1,928 passed, two failed, seven ignored** (exit 1). The public API gate and report exited 0; the Fast/Kit report exactly matched the existing reference. The four locked dependency graphs each contained zero Zed engines. No timing row or performance ledger item was closed.

## R-PERF-1d editor first paint

L-0202 remains open. The first-paint trace identified a per-edit CoreText space measurement in the wrap pass. Its tab stop was unused in all three tab-free edit fixtures. Commit `ea8d92966` makes the scratch text system and its tab stop local lazy values, shared only within that wrap pass. v0.6.0 also computed this tab stop. The window-only middle-Enter counts remain one on the tag and six on the candidate. The previous-frame row and glyph caches retain their existing keys and bounds. Kit still reveals the new caret in its first painted revision.

The pre-ticket count test detected one avoidable shape on block close. On the candidate the same test detected zero through first paint and settlement on each edit. The native fixture compared source, selection and visible caret on middle Enter, block close and string close. All six delimiter RGBA frames and both Arabic and Japanese preedit images matched the pre-ticket source at identical scrollbar animation times. The proportional-digit fixture initially selected a face that produced three glyphs for `ffi`. Both builds were captured again with a verified ligature and a positive tab advance. Both complete preedit surfaces again matched. The full-shape verifier also passed on the three delimiter edits. The native Rust and JSON syntax-style regressions passed in the workspace suite.

[Per-string trace, native tests and capture method](editor-1d/README.md) · [Full-surface delimiter and preedit comparisons](editor-1d/delimiter-pixels.json)

| First paint | Shape misses | Cache lookup | Numeric assembly¹ | Input fonts | CoreText line | Output fonts | Glyph copy | Row reuse² | Editor prepaint² | Editor paint² |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| newline-middle | 2 / 7 / 6 | 17.7 / 21.9 / 21.7 | 0.0 / 5.2 / 5.6 | 3.7 / 27.3 / 27.6 | 6.8 / 26.1 / 30.0 | 0.9 / 5.5 / 5.8 | 0.5 / 4.8 / 4.4 | 33.7 / 100.3 / 118.4 | 441.6 / 565.2 / 593.4 | 164.1 / 180.8 / 183.9 |
| block-close | 3 / 6 / 5 | 18.0 / 21.9 / 21.7 | 0.0 / 3.7 / 3.5 | 6.4 / 18.4 / 16.6 | 11.3 / 17.7 / 18.4 | 1.7 / 2.9 / 2.8 | 1.4 / 2.4 / 2.5 | 35.4 / 65.5 / 75.4 | 444.1 / 533.0 / 545.0 | 187.3 / 197.6 / 205.7 |
| string-close | 3 / 6 / 5 | 18.3 / 21.7 / 21.8 | 0.0 / 3.8 / 4.2 | 10.5 / 31.9 / 27.5 | 16.6 / 30.0 / 23.2 | 3.1 / 6.6 / 5.6 | 2.7 / 5.6 / 4.8 | 45.4 / 97.5 / 94.2 | 468.8 / 569.2 / 565.1 | 191.3 / 196.3 / 189.3 |

Values are v0.6.0 / pre-ticket / candidate. Times are median foreground thread CPU in microseconds. ¹ Includes assembly overhead after subtracting measured native digit and pair probes. ² Inclusive scopes overlap their child timers. The counters include dispatch and both prepaints when a pre-edit draw precedes the changed revision.

Measured CPU for the removed one-space metric, before the change:

| Edit | Attributed string and fonts | CTLine | Output font | Glyph copy |
| --- | ---: | ---: | ---: | ---: |
| newline-middle | 5.17 µs | 5.38 µs | 0.79 µs | 0.46 µs |
| block-close | 5.00 µs | 4.46 µs | 0.83 µs | 0.42 µs |
| string-close | 5.67 µs | 5.58 µs | 0.92 µs | 0.42 µs |

On the pre-ticket middle Enter, inclusive row handling cost 33.3 µs for `value_5004` and 27.3 µs for `value_5005`. Both were cold source rows. A scratch one-row reduction in the lookahead shifted the cold rows and labels and left the miss count unchanged. The first edit’s native stack was `DisplayMap::on_text_changed → TextWrapper::update_wrapped_ranges → WindowTextSystem::layout_width → LineShaping::shape_line`.

[Build identities and flags](editor-1d/builds.json) · [String-level counters and timings](editor-1d/first-paint-items.csv) · [Eleven per-edit samples after warmup](editor-1d/first-paint-profile.json)

The public RustUI API gate exited 0. The Fast/Kit report exited 0 and its 703,316 bytes match the [committed reference report](public-api/reports/R-LATEST-4.txt). The locked default dependency graphs contain zero Zed-engine crates across 476 macOS, 555 Linux, 447 Windows and 428 static wasm32 packages.

| Row | vs v0.6.0, CPU / wall p10 | vs pre-ticket, CPU / wall p10 | Candidate CPU ms/key¹ |
| --- | --- | --- | ---: |
| newline-middle.immediate | PENDING (candidate A/A) | PENDING (candidate A/A) | 0.8856 |
| newline-middle.total | GAIN (-7.85% / -7.44%) | INCONCLUSIVE (-0.63% / -0.42%) | 3.7257 |
| block-close.immediate | INCONCLUSIVE (+2.71% / +3.02%) | INCONCLUSIVE (-1.38% / -1.01%) | 0.8418 |
| block-close.total | INCONCLUSIVE (+0.99% / +1.64%) | NEUTRAL (-0.19% / -0.31%) | 15.1621 |
| string-close.immediate | PENDING (tag/candidate A/A) | PENDING (candidate A/A) | 0.8777 |
| string-close.total | PENDING (tag A/A) | NEUTRAL (-0.79% / -0.60%) | 12.0263 |
| typing.immediate | PENDING (candidate A/A) | PENDING (candidate A/A) | — |
| typing.total | PENDING (warm companion timer A/A) | PENDING (warm companion timer A/A) | — |

¹ Candidate CPU is descriptive for a timer whose A/A failed. A qualified companion timer can generate observations for that fixture. In the independent P3b run all 14 rows qualified on the first A/A. Middle Enter Immediate measured **0.8908 ms CPU/key** and 0.8189 ms wall p10. The owner target is 0.831 ms CPU/key against the 0.807 reference.

Nine original P3b rows passed. Middle Enter Immediate exceeded CPU and wall limits. Block-close Immediate exceeded its wall limit, block-close Total exceeded both, string-close Immediate exceeded both, and log append exceeded its wall limit. These five remain blocking. The prior R-PERF-1c run had nine passes, four qualified failures and one unqualified row. Both original typing work gates remain open. The source suite including the new native guard group reported 1,931 passed, two failed and seven ignored. All nine injected-work controls rejected the extra operation, including frame 224 in both typing modes. No performance ledger item closed. Calendar remains a separate R-PERF-2 blocker.

[Original ceilings, absolute readings and controls](editor-1d/p3b.json) · [All A/A and five-pair values](editor-1d/matched.json)

## R-PERF-1e source rows and gutter probes

L-0202 remains open. Both source revisions reveal the new caret on Kit's first changed frame. The first change compares the current rope slice with the previous shaped row by exact text, borrowing contiguous bytes when available and comparing the entire segmented slice otherwise. It keeps the existing syntax, shaping and wrap checks. The native editor fixture also checks the selection direction and caret after scrolling the selected row away and back. [Source-row attribution](editor-1e/source/README.md) · [Eleven source-change frame comparisons](editor-1e/source-frames.json)

The second change retains each new gutter pair's native kerning probe and reuses the adjacent glyphs and immutable italic decision for that face. The native guard compares glyph IDs, indices, positions, fallback font, line metrics and extent. [Gutter evidence](editor-1e/gutter/README.md)

[Paired results and all 14 absolute ceilings](editor-1e/MEASUREMENTS.md) · [Known failures and acceptance blockers](KNOWN-FAILURES.md#r-perf-1e-source-rows-and-gutter-probes)

Both isolated changes matched all eleven pre-ticket 2400 × 1600 RGBA surfaces. Both implementations also produced identical full layout records for all 56 tested gutter inputs. The workspace suite reported 1,933 passed, 2 failed and 7 ignored, including nine injected-work rejections. The failed normal and copy-text typing scenes each rendered 451 views, visited 4,045 layout nodes and performed 6,760 prepaints. Their original budgets are 452, 4,048 and 6,764. The four locked graphs each resolved one owned GPUI Fast 0.1.20 engine and zero Zed engines. [Final pixel hashes](editor-1e/gutter-frames.json) · [Native glyph comparisons](editor-1e/gutter/native-layouts.json) · [Test groups, budgets, controls and graph counts](editor-1e/checks.json)

The rustui public API gate exited 0. The Fast/Kit report exited 0 and matched all 703,316 bytes of the [existing report](public-api/reports/R-LATEST-4.txt). The pinned `nightly-2026-09-01` rustdoc generated the JSON consumed by cargo-public-api.

Across first-paint preparation for middle Enter, the tag reused 73 of 74 source rows and the branch reused 71. Kit prepared two additional newly visible rows. The source change reduced the exact candidate search from 39.70 to 27.79 µs per key and its allocations from 194 to 2, saving 24,576 requested bytes. The gutter change reduced the 74-label bracket from 142.21 to 134.46 µs while performing the same three cold native pair probes.

All three final middle Enter Immediate A/A controls qualified. Across five pairs its candidate CPU median was 0.8715 ms/key versus 0.8093 on v0.6.0. The median paired change was +8.19% CPU and +7.72% wall p10, a REGRESSION. Against the preceding source change it was NEUTRAL. String-close Immediate also regressed against v0.6.0. Block-close Immediate and warm typing Total were inconclusive against the tag. Middle Enter Total and warm typing Immediate gained. Neither cause closes a performance item. [Controls, per-pair readings and scope-specific verdicts](editor-1e/MEASUREMENTS.md)

The unfiltered final P3b gate qualified all 14 rows on the first A/A and passed 10. Middle Enter Immediate, block-close Total, string-close Immediate and log append exceeded their original ceilings. [Final P3b readings and limits](editor-1e/gutter-p3b.json)

## R-PERF-2 calendar navigation

L-0034 and L-0049 retain date limits and keyboard selection. The picker was notifying observers whenever a render copied the same month count back into its state. The native window guard checks a real change, a repeated value and requests that clamp to the same value at the civil upper limit. The original CPU gates and the separate control for month-changing keys are described in the [calendar measurements](calendar-perf/MEASUREMENTS.md).

The day-cell trace found 63 ordinary and 77 extended-year date formatting calls per key. The day element ID and ISO accessibility name repeated the same conversion. The calendar now retains the immutable date slots and identifiers for two visited grids. Its label callback, selection, disabled state, focus handling and styling still run on the current state. [Calendar profile and test evidence](calendar-perf/MEASUREMENTS.md)

The final calendar CPU medians improved versus v0.6.0 in both ranges. The five-pair verdicts are INCONCLUSIVE because one ordinary and three extended wall p10 readings fell short of 3% improvement. The original calendar gates remain open. The subsequent P3b run switched from mains to battery and left all 14 ceilings pending. [Five pairs, original limits and key attribution](calendar-perf/MEASUREMENTS.md#reusing-immutable-day-identities) · [Functional, API and CI verification](https://github.com/abouzoubaa/rustui2/pull/13#issuecomment-7439581937)

The authorized full P3b repeat ran on the same binary under continuous AC power. Eleven rows passed, string-close Immediate and log append exceeded both ceilings, and middle Enter Immediate failed its CPU A/A. The gate exited 1. Both calendar verdicts remain INCONCLUSIVE. [Every row and its original limits](calendar-perf/cell-p3b-ac.json)

The public rustui gate passed. The month-grid storage changes the Kit reference auto trait for `gpui_base::CalendarState` from `Freeze` to `!Freeze` (L-0034/L-0049). [API report and explanation](calendar-perf/MEASUREMENTS.md#calendar-controls-and-release-checks)

### R-PERF-1f · L-0202 and editor first paint

Two previously unseen source rows reach the native shaper before the earlier caret reveal. The Apple backend now reads the immutable native fallback style once for ten syntax spans on the two five-span rows. The focused guard checks a distinct italic face and a fresh lookup after application-font registration. Eleven full-frame comparisons preserve the pre-ticket text, caret and rendering. L-0202 stays pending for the separate tagged visual difference and the two exact work budgets. [Measurements, controls and build identities](editor-1f/MEASUREMENTS.md)

The two five-span rows also reduce sized-font lookups from ten to four by sharing native inputs across adjacent spans of the same face. Middle Enter Immediate on the grouped-span build is PENDING (A/A) versus the tag. The absolute suite passed 13/14. The relative calendar rows meet the new rule, and the independently controlled equal-action workload earned GAIN in both years. The complete local source suite still has two L-0202 failures. [Native row costs](editor-1f/MEASUREMENTS.md#foreground-native-cpu-per-cold-row) · [Final editor gates](editor-1f/MEASUREMENTS.md#final-editor-gates)

### R-TOOLS-1 Workflow acceleration

| Command | Existing workflow |
| --- | --- |
| `scripts/rustui-tools test --fast [FILTER]` | Locked offline Cargo Lab tests, with the editor first-paint group as the default. |
| `scripts/rustui-tools test --fast --work-budgets` | Stage the instrumented allocator fixture and run all nine work budgets and their injected-work controls. |
| `scripts/rustui-tools ref CHECKOUT` | Print the verified immutable Lab and F0 artifact directory for a clean macOS checkout. |
| `scripts/rustui-tools bench BEFORE AFTER NEW_RESULTS` | Run the existing relative benchmark with A/A and matched pairs. Use `bench --perf` for the original absolute gate. |
| `scripts/rustui-tools pixels NEW_OUTPUT --reference REFERENCE_JSON` | Run the existing full editor frame oracle. |
| `scripts/rustui-tools ci-wait PR` and `report RESULTS` | Watch PR checks and render the existing paired report. |

The fixture key covers copied manifests, lockfiles, staging code and link layout. Cargo still checks live source fingerprints with the shared target. Frozen references bind a clean Git tree, lockfile, build command and environment, pinned compiler and SDK, and the SHA-256 of each executable. Both caches live under the checkout's ignored `target/rustui-tools` directory and reject changed entries. The original Cargo acceptance commands remain authoritative. R-PERF-3 and the remaining editor gates still block final migration.

Blaze v0.20261203.1 is blocked on this Mac by SIGILL at startup. Screening uses pinned Cargo.

### L-0202 · 5 Dec 2026 owner decision

The owner accepted the indent-guide difference versus v0.6.0. Both typing modes matched text, caret geometry and the independent Metal readback without the guide on all 401 frames per appearance. The current exact view, layout-node and prepaint counts are 451, 4,045 and 6,760. The tagged expectations were 452, 4,048 and 6,764. The frame expectation stays at 223. [Light comparison](editor-1d/light-comparison.png) · [Dark comparison](editor-1d/dark-comparison.png) · [Four 401-frame runs](editor-1d/pixel-comparison.json)

### R-PERF-3 · Log append

All five log-append pairs qualified against v0.6.0. The median changes were +0.45% CPU and +0.26% wall p10 (NEUTRAL). The independent log ceiling returned PASS at 0.5570 ms CPU/append and 0.5165 ms wall p10. The retained-layer Metal oracle matched a full redraw on 141/141 frames. Both L-0202 typing modes met their approved exact counts and all nine injected operations were rejected. These results satisfy the log-specific gate without a source change. Eleven of 14 P3b workloads passed. Middle Enter Immediate exceeded both ceilings. String-close Immediate and Total remain PENDING after unstable CPU controls. [Five pairs, build identities and verification](log-perf/MEASUREMENTS.md)

### R-TOOLS-2 Build acceleration

`scripts/rustui-build-loop --screen` opts into the pinned screening profile for the five Lab first-paint tests. The existing `scripts/rustui-tools test --fast` remains the fallback. For a type-check-only loop, source `scripts/pinned-toolchain.sh` at the repository root and run `pinned_cargo check --profile test -p rustui-lab --lib --features headless-bench --locked --offline`. The original Cargo acceptance commands and optimized scoring profiles still apply.

```sh
scripts/rustui-build-loop --link-probe 0ea0f9d5fef72dfc8b90239820a9748d42907c99 wal-pinned baseline screening check
scripts/rustui-build-loop --nightly-rustup-home target/rustui-build-loop/isolated-rustup 0ea0f9d5fef72dfc8b90239820a9748d42907c99 wal-nightly nightly frontend cranelift
```

The 5 December trials used a MacBookPro18,2 (10 CPUs, 64 GiB), macOS 27.3 (26C5047e), Xcode clang 17.0.0 (clang-1700.4.4.1), Apple ld-1230.1 and SDK 26.1. The pinned lane used Rust 1.100.1 (20ddd0171) and Cargo 1.100.1 (3acc79c0c). The isolated nightly lane used nightly-2026-09-01, Rust 1.100.0-nightly (0dfb098f3) and Cargo 1.100.0-nightly (e8cb624d5).

The tool exports the same Git tree once per run and uses fresh Cargo targets per variant. Cold means an empty Cargo target with normal OS file caches. Warm repeats the command. The edit changes one assertion diagnostic string in the Lab first-paint test module and forces that test crate to rebuild. Each test command uses `RUSTUI_G5_PROFILE=1`, locked offline dependencies, `headless-bench`, and one test thread. The screening profile inherits dev with 16 codegen units, no LTO, line-tables-only debug info and incremental compilation. The existing Headstart profile inherits dev, uses debug level 1, and disables incrementality specifically for `rustui-macros` because of its alternate compiler's metadata mismatch. Headstart was inspected and excluded from the pinned comparison.

The following are the `/usr/bin/time -l` wall, user and system seconds and maximum resident set size in bytes. Target files count all file entries under each fresh Cargo target, including Cargo bookkeeping. The ignored `target/rustui-build-loop` run directories retain the exact commands, identities, compiler and test output, raw timing and Cargo timing reports.

| Variant | Phase | Wall s | User s | Sys s | Max RSS bytes | Target files | Passed tests |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Pinned Cargo | Cold | 87.96 | 399.59 | 40.68 | 2171568128 | 11126 | 5 |
| Pinned Cargo | Warm | 7.85 | 7.47 | 0.31 | 175833088 | 11127 | 5 |
| Pinned Cargo | Edit | 10.82 | 10.45 | 1.27 | 1564229632 | 11384 | 5 |
| Pinned screening | Cold | 80.18 | 338.10 | 39.39 | 2035482624 | 10024 | 5 |
| Pinned screening | Warm | 7.12 | 6.74 | 0.32 | 176898048 | 10025 | 5 |
| Pinned screening | Edit | 9.82 | 9.64 | 0.81 | 1445838848 | 10042 | 5 |
| Pinned check | Cold | 47.41 | 194.60 | 30.33 | 1830993920 | 5210 | — |
| Pinned check | Warm | 0.60 | 0.33 | 0.23 | 176439296 | 5211 | — |
| Pinned check | Edit | 0.85 | 0.51 | 0.30 | 222478336 | 5212 | — |
| Nightly LLVM | Cold | 86.91 | 358.09 | 38.02 | 2166177792 | 9441 | 5 |
| Nightly LLVM | Warm | 7.04 | 6.73 | 0.27 | 175882240 | 9442 | 5 |
| Nightly LLVM | Edit | 9.82 | 9.68 | 0.74 | 1445904384 | 9479 | 5 |
| Nightly LLVM, four frontend threads | Cold | 71.80 | 397.44 | 40.70 | 2480472064 | 9441 | 5 |
| Nightly LLVM, four frontend threads | Warm | 7.04 | 6.74 | 0.27 | 175308800 | 9442 | 5 |
| Nightly LLVM, four frontend threads | Edit | 9.76 | 9.75 | 0.75 | 1445167104 | 9479 | 5 |
| Nightly Cranelift | Cold, exit 101 | 37.43 | 202.64 | 29.29 | 1898545152 | 7766 | — |

The pinned baseline and screening runs selected the same five fully qualified test names, with eight filtered out and zero failures in each phase. Screening reduced wall time by 8.8% cold and 9.2% after the assertion edit. A preliminary comment edit also reduced cold time from 88.95 to 81.29 seconds and edit time from 10.76 to 9.72 seconds. The assertions cover tab-free delimiter shaping, cold source shaping, first and settled frames, wrapped mixed-script preedit, and reversed selection and caret after scrolling. The warm test runs include normal Metal test-time variation. Cargo check type-checked the same Lab test harness, recorded as `(check-test)`, without linking or executing it.

The baseline cold Cargo report's longest units were `gpui-component` (22.01 s), `gpui-fast` (21.17 s) and `gpui-base` (17.33 s). Only the Lab test unit rebuilt after the edit (1.47 s baseline, 1.29 s screening). The separate Apple linker probe for that harness returned 0.62 s wall, 2.40 s user and 0.36 s system, with 1566048256 bytes reported maximum RSS. Its wall time was less than 6% of the end-to-end edited test loop. Alternate linker evaluation stays deferred.

The initial frontend invocation exited 101 because `--jobs-frontend` requires `-Zunstable-options`. With that flag, four frontend threads reduced nightly cold wall time by 17.4%, used 42.03 more CPU seconds (user plus system) and reported about 300 MiB more peak RSS. Its warm and edited measurements were essentially even with nightly LLVM, with the same five tests passing. The isolated Cranelift component was installed successfully. With `-Zcodegen-backend=cranelift`, the `gpui-fast-apple` build script received SIGSEGV and the compiler rejected the Mach-O `__mod_init_func` link section.

| WAL item | Status |
| --- | --- |
| Official Cargo and cache layout | Measured. The shared `~/.cache/rustui-target` keeps routine acceptance and scoring artifacts. The content-keyed R-TOOLS-1 fixture and frozen references keep their existing `target/rustui-tools` paths. |
| Screening profile | Opt-in for the focused Lab group, with repeatable wall-time improvement and equal test selection. |
| Cargo check | Measured for type-check feedback. Keep the original test gate. |
| Apple linker | Measured. The alternate linker trial was deferred based on the measured share of the edit loop. |
| Nightly frontend threads | Measured in the isolated toolchain. Cold-only improvement with higher CPU and peak RSS. Keep pinned Cargo for routine screening. |
| Nightly Cranelift | Blocked by the native build-script crash and unsupported Mach-O section. Test parity remains unverified. |
| sccache | Deferred. The tool was absent from PATH, and the primary loop relies on incremental artifacts and a linked test executable. [sccache Rust limitations](https://github.com/mozilla/sccache/blob/main/docs/Rust.md) |
| Blaze | Blocked. The checksum-verified v0.20261203.1 arm64 binary exited 132 (SIGILL) on the M1. The upstream release page listed that build as latest and did not document an M1/CSSC-compatible replacement. [Blaze releases](https://github.com/indexable-inc/blaze/releases) |
| Ultrafast model | PENDING. No matched same-task trial was available in this session. |

### R-TOOLS-3 Verification tooling

```sh
scripts/rustui-tools test --fast
scripts/rustui-tools test --fast --work-budgets
scripts/rustui-build-loop --screen
scripts/rustui-tools ref /absolute/path/to/clean-reference
scripts/rustui-tools pixels target/r-tools-3/frames --reference /absolute/path/to/frames.json
scripts/rustui-tools ci-register PR --head FULL_SHA --output target/r-tools-3/ci.json
```

Both focused test commands print the complete libtest selection and fail if nothing executes. Run the negative control with `test --fast r_tools_3_nonexistent_filter` or `--screen --filter r_tools_3_nonexistent_filter`. The work-budget command retains the original nine-scene harness and its injected-operation controls. The pinned Cargo groups in `scripts/check.sh` remain the final local gate.

The shared frozen reference cache is under `~/.cache/rustui-target/rustui-tools-references`. It keys a clean Git revision and tree, verified LFS payloads, the lockfile and freezer, the pinned compiler/Cargo tool identities, the host SDK/linker and normalized environment. First use materializes a canonical checkout from local Git objects and verified local LFS data. Fresh chats and independent clean checkouts on that host reuse the same frozen binaries. Each hit verifies the receipt and all file hashes, including raw build artifacts. Entries are published atomically and made read-only. Quarantine and investigation of invalid entries require an explicit decision. Preserve the original checkout-local reference directories as historical evidence.

Tool builds, references, tests, relative/absolute runners and frame captures serialize on `~/.cache/rustui-target/.rustui-tools-native.lock`, as does direct `scripts/check.sh` on macOS. The descriptor lets nested native commands retain the same lock. For direct pinned Cargo, release source, API, or standalone native evidence commands use `python3 scripts/rustui_native.py -- COMMAND …` from the repository root, with the ordinary Cargo target configuration for that command. The lock coordinates participating commands across worktrees. A quiet host, existing A/A and matched-pair rules, original pinned build profiles and the corresponding product gates still qualify scored evidence.

The CI receipt records the PR, base and exact head SHA, the associated workflow run and attempt IDs, exact-head jobs and other checks, review commits, thread resolution, and separate optional local acceptance and performance JSON keyed by the same `head_sha`. Jobs inherited after a partial retry retain their actual attempt ID. A trigger-time base change, a skipped job, an absent job, a cancellation, pending work and a read error remain visible as different states. Historical workflow runs remain available by ID. `ci-register` is a one-shot collection for draft PRs and handoffs. Use `ci-wait PR --head FULL_SHA --merge-dependent --timeout 300` once only when this PR’s merge is required. With drafts, missing runs or no active matching workflow the watch returns after one snapshot. Automated review approval and merge authorization still follow AGENTS.md.

Every frame keeps its original lossless PNG. The capture manifest records the file hash, dimensions and SHA-256 of the decoded RGBA bytes for each frame. It accepts the existing RGBA reference manifests. Failed comparisons write `comparison.json` and keep every differing frame. Compare decoded RGBA hashes even when lossless encodings have different file hashes.

#### Historical CI coverage audit

The checkout used the historical source job at the R-TOOLS-2 base. The table maps its tagged phases to live coverage. Historical content and fixture invariants stay under their original checks. Coverage marked partial or historical-only remains open as a replacement candidate. [Exact workflow at the base](https://github.com/abouzoubaa/rustui2/blob/d5a68ed2227fb0505d461acb5477b1152f6742c3/.github/workflows/ci.yml#L112-L198)

| Historical phase | Live coverage and limits |
| --- | --- |
| Verify the tagged revision and unchanged patch inventory | The current native release preflight authenticates live inputs and `check_latest_gpui_sources.py` checks current provenance. The fixed tag SHA and unchanged historical patch inventory stay in their existing CI steps. |
| Verify approved Kit and Fast reverse/replay and owned images | Live latest sources are authenticated by the native preflight, vendor-origin checks and the migration ancestry ledger. Exact old patch replay and byte-identical vendor transitions are historical-only. |
| Six tagged G5 scheduling cases | The same six test IDs execute on live Fast via `verify-release.sh source`, with the migrated source paths and highlighter adapter assertion. This covers exact pool/scope and default-off, coalescing, CPU admission, draw-first ordering, runtime handoff, and ordered presentation/drain/retry/capacity. [Case crosswalk](KNOWN-FAILURES.md#mandatory-r-latest-3-release-source-acceptance) |
| Isolated GPUI fixture build targets | Live work-budget staging isolates allocator dependencies and verifies target artifacts; the Kit 0.8/0.9 disjoint-target and overlap rejection assertions remain historical fixture controls. |
| Kit 0.9.1 fixture harness and pinned source extraction | Current vendoring checks pin origins and checksums, and the vendor-origin rejection controls run in the source job. Archive extraction, path traversal rejection, and the old archive checksum and expected-file list remain the historical harness’s responsibility. |
| Kit 0.9 core candidate order and compiled proof | Current locked workspace checks, library tests, native release controls and API snapshot exercise the integrated crate graph and exported API. Exact historical provider order and its compiled candidate proof stay in the tagged fixture. |
| Kit 0.9 cumulative family candidate order and compiled proofs | Live controls cover menu/select keyboard and focus, list/tree/grid structure and accessibility, slider and resize, calendar/date, input validation, toolbar RTL, editor syntax/diff, and popup lifecycle. The exact per-family proof selection, locked resolution and historical provider ordering remain tagged. [Family ledger](LEDGER.md#r-latest-6-widgets-theme-rtl-and-root) |
| Fast candidate core and copied families | The same live family checks run against the integrated Fast sources, with independent native editor first-paint and accessibility controls and extended date-picker fixtures. Historical byte-identical Kit copies, promoted inventory, and reversible patch replay remain historical-only. [Extended date coverage](LEDGER.md#r-latest-6a-calendar) |
| Historical worktree and fixture cache retirement after verification | These are runner housekeeping steps. Current hosted gates still own their caches. The WAL inventory preserves prior raw runs and flags archive candidates without deleting or relocating active references. |

#### Scratch and remaining WAL

| Location | Disposition |
| --- | --- |
| `target/headstart/r-tools-1` | Preserve original Cargo and budget results, the frozen reference, eleven-frame capture and CI/API receipts. |
| `target/rustui-tools/fixtures`, `target/rustui-tools/references` | Keep existing checkout-local fixtures and frozen reference evidence in place. |
| `target/rustui-build-loop` | Preserve pinned runs, isolated nightly runs (including the Cranelift crash), Linux-label evidence and pinned acceptance. Large experimental Cargo targets are archive candidates only after accounting for their raw receipts. |
| `target/r-tools-3`, shared canonical cache | Keep this ticket’s raw timing, hashes, CI and acceptance receipts, capture files and diagnostic attempts. |

Blaze remains blocked by the prior M1 SIGILL and Cranelift by the native build-script crash/Mach-O section. Ultrafast still lacks a matched same-task trial and sccache lacks measured evidence on the linked edit loop. Keep every original product acceptance gate, including all 14 P3b limits, unresolved relative rows, the presented text-plus-caret latency gate and GPU/energy parity. See [outstanding product results](KNOWN-FAILURES.md#r-perf-1-blockers-for-r-latest-v) and [the historical WAL trials](#r-tools-2-build-acceleration).

### R-TOOLS-4 Native workflow handoff

The trial used R-TOOLS-3 at `1617263002e8f75f49f38ec6b0ca045d6dd1cd9f` on Apple Silicon. All build trials held the shared native lock. The raw commands, logs, identities and exit codes are under `target/r-tools-4/` on the trial host. The draft PR holds the final-head acceptance and CI handoff.

#### Blaze and source identity

Pinned Cargo 1.100.1 selected 464 distinct package/version pairs with `tree -p rustui-lab --features headless-bench --locked --offline --target aarch64-apple-darwin -e normal,build,dev --format "{p} [{f}]"`. The tree includes `block2 0.6.2`. Neither `block 0.1.6` nor the explicit `cosmic-text 0.19.0` path patch occurs in this selection. Both have other roles in the workspace. The package- and feature-labelled trees matched byte-for-byte after normalizing the checkout path.

The base archive matched the checkout across 4,034 product, manifest and patch files, plus all 34 LFS payloads. Scanning 52,039 catalog entries found 37 differing file hashes in 11 packages. The existing origin verifier authenticated all 1,000 vendor directories against registry archives and approved patch streams. Only `block 0.1.6` overlapped the **838 locked registry identities**. The standalone fixture gave Cargo a separate directory source containing exactly those identities. Each retained its original catalog. For `block`, the fixture materialized the four catalogued files from the archive with lock SHA-256 `0d8c1fef690941d3e7788d328517591fecc684c084084702d6ff1641e993699a` and checked each digest. Its upstream `src/lib.rs` starts with digest `eb31678a`; the approved `798f4b28` postimage, original path dependencies and patch stream remain in the snapshot. The root manifest and lockfile stayed byte-identical.

The handoff's original Blaze run stopped at the block checksum in 45.43 s. This ticket's first fixture lived under the checkout. Cargo selected its local registry, but Blaze read the enclosing checkout's vendor file and stopped in 47.84 s. The second attempt used a standalone copy outside all Cargo ancestors. It cleared the checksum and compiled dependencies with the official arm64 Blaze v0.20261105.4 (`e930296`, archive SHA-256 `27da522a507cba1716ecbfbf91fc99546956b6a6f9da21c608539bb70c0da45b`). Its compiler identifies as Rust 1.101.0-nightly `16d1ffac`.

In the standalone build, the `ULE` derive in `icu_provider 2.4.0` and `make_varule` in `icu_collections 2.4.0` failed. Blaze reported that `zerovec-derive 0.11.7` left a heap address in a `proc_macro2` static across fresh macro instances. It also failed to lower generated `multiversion_no_op 1.0.0` entry points, including calls to `ManuallyDrop::new` and `Vec::from_raw_parts`. The same cross-instance macro failure also appeared in Core Graphics and cbindgen. The trial stopped after those errors, at 284.80 s wall with client exit 101. The isolated daemon status then reported null. Lab linking and test execution remain unverified. Upstream can reproduce against the locked versions, implement correct macro instance state and generated entry-point lowering, then exercise these cases on M1 with a matching release toolchain. Pinned Cargo remains the screening path. The December 3 binary's SIGILL and November 22 release's missing toolchain manifest remain separate historical results.

The fixture preparation and invocations are in `prepare-fixture.py` and `run-standalone.sh` in the evidence directory. See `vendor-audit.json`, `origins.log`, `fixture-identity.json`, `native-tree.txt`, `standalone-normalized-tree.txt`, `blaze-digests.json`, `blaze-toolchain.json`, and `standalone.out`. Preserve the standalone path in `external.path` and the archived release inputs.

#### Historical CI coverage proposal

The tagged workflow fixes v0.6.0 at `b9a7a5040188eb7ff44677c3e7476fdb8022e594`. The following proposal uses its actual proof flags and the live test binaries selected by `scripts/check.sh` and `scripts/verify-release.sh source`. A matching test name alone does not prove the scope of a historical runner.

| Tagged stage | Proposed live selection and remaining historical responsibility |
| --- | --- |
| Tag SHA, patch inventory, Kit/Fast reverse-replay and byte-identical owned copies | Keep these assertions on the tag. On the live tree keep `scripts/check_native_release.py --verify`, including `check_latest_gpui_sources.py`, the dependency boundary and full vendor-origin replay. The rejection test `VendorOriginTests.test_matching_local_catalog_cannot_authorize_a_missing_source_file` checks the independent source witness. |
| Six G5 checks | The same six IDs run against live Fast in the source suite. Use `PYTHONPATH=scripts/tests python3 -m unittest test_g5_candidate.CandidateStateTests.test_exact_pool_and_scope_tests_and_default_off test_g5_draw_first test_g5_frame_sources test_g5_present_order_safety` on both trees and compare all six IDs and outcomes. [Six exact cases](KNOWN-FAILURES.md#mandatory-r-latest-3-release-source-acceptance) |
| Fixture targets, source harness, core and family order | The four Python modules `test_fixture_target_dir`, `test_prepare_gpui_kit_09_fixture`, `test_check_kit09_core_stack` and `test_check_kit09_family_stack` are byte-identical to the tag. R-TOOLS-3's source log contains 4, 5, 2 and 16 passing cases respectively. The corresponding four scripts and pinned source manifest also match. Historical archive extraction, independent target directories, candidate locking/order and compiled proof on the old source remain tagged evidence. |
| Core focus/bidi and family A | Live `animation::transition::focus_tests::inert_scope_skips_tab_and_rejects_direct_focus`, `backend_wrapped_rows_use_row_local_bidi_geometry_for_caret_and_hits`, `core_text_plain_line_hits_and_caret_follow_visual_rtl_edges`, `modal_scope::modal_scope_restores_focus_and_restricts_traversal`, `tracked_dialog::tracked_dialog_can_be_queried_and_closed_by_id` and `sheet_accessibility::named_sheet_close_button` cover the named behavior. Keep the historical `bidi_` group until every selected tagged ID is reconciled. `aria_disabled_tree::aria_disabled_sets_disabled_on_the_accessibility_tree_node` proves the live node result; retain the tagged writer-level assertion. |
| B and C, menu, grid and tree | Live `overlay_focus_recovery_tests::popup_confirmation_without_selection_keeps_menu_open_and_arrows_skip_disabled_items`, `components::disabled_tests::menu_item::keys`, `components::data::editable_data_grid::tests::grid_accessibility_tree_exposes_readonly_sort_and_header_indices` and `components::data::tree::rendered_accessibility_tests::rendered_tree_projects_root_name_and_one_based_row_levels`. Keep the tagged disabled-confirm and wrap cases until the live suite exercises the same starting states. The tagged grid delegate test is listed twice for two historical labels. |
| D, sliders and resize | Use the three `slider_accessibility::` tests for advertised actions, minimum-relative steps and pointer clamping, plus `resize_panel::resize_handle_applies_the_first_pointer_position_immediately` and `resize_panel::resize_drag_finishes_when_left_button_is_no_longer_pressed` in `native_release_controls`. The tagged zero-origin assertion and the owner's live minimum-origin decision each require their own expected value. |
| E, F and G, calendar, input and toolbar | Select `calendar_date_picker::{calendar_catalog_has_french_and_arabic_months_and_weekdays,calendar_keyboard_cursor_stays_uncommitted_until_activation,date_picker_arrow_cursor_activates_only_on_confirm,rtl_multi_month_navigation_and_date_picker_accessibility_are_exposed,calendar_multi_month_count_stays_within_date_limits}`, `input_placeholder::{placeholder_override_survives_palette_resolution,validation_description_reaches_the_editor_accessibility_node}` and `toolbar_rtl::rtl_toolbar_arrows_follow_visual_order` in `native_release_controls`. |
| H, I and Fast copies | The tagged compile command includes I and omits H. Propose explicit live selections in the excluded owned crates: the `gpui-component` test filters `json_string_content_is_string_context`, `test_changed_source_matches_fresh_provider`, `setting_or_clearing_a_syntax_highlighter_prepares_the_files_again` and `selection_recovery_skips_disabled_items_and_wraps`; the `gpui-fast-macos` filters `anchored_popup_placement_tests`, `nested_grabbing_popups_dismiss_leaf_before_parent` and `parent_close_only_dismisses_managed_grabbing_popups`. These require independent locked builds and nonzero selections before claiming equivalence. Live RustUI popup focus tests do not cover native placement. All 12 live `test_f0_fast_core_stack` cases still operate on historical fixture images; that module now materializes the images explicitly. |
| Cleanup | Keep worktree and runner cache cleanup scoped to the historical job. Preserve the WAL evidence directories and shared reference entries. |

In R-TOOLS-3 source job 145874649011, run 47583987302 attempt 1, preparation through the core proof took 234 s, including 187 s for the core proof. The cumulative-family proof was still running when the job record was read. These are observed CI costs. Realized CI savings are zero because all steps remain active. [Job steps](https://github.com/abouzoubaa/rustui2/actions/runs/47583987302/job/145874649011)

Owner decision pending on separating the tagged provenance and compiled-fixture checks into a historical job. Keep the existing triggers and required checks until exact remaining selections, rejection controls and job policy have been reviewed.

#### Local compiler cache

Mozilla's official sccache v0.21.0 arm64 archive matched both the published release digest and its checksum file (`64d017986906adbec6cadbae46d3c43ede9ce9a330c5a79fc4f00aaa80abecb1`). The trial used a private Unix socket, an empty config, a private disk cache, independent Cargo targets and `CARGO_INCREMENTAL=0` in both arms. Each command used the standalone fixture, pinned compiler, same profile, five tests and one test thread. The edit changed the first-paint assertion's diagnostic, from file SHA-256 prefix `d901250340a0` to `e6384d127f59`, then restored the original bytes. [Official release](https://github.com/mozilla/sccache/releases/tag/v0.21.0)

| Wall seconds, one run per cell | Fresh target and cache | Unchanged warm target | After the source edit | Fresh target with primed cache |
| --- | ---: | ---: | ---: | ---: |
| Pinned Cargo | 80.99 | 7.89 | 11.58 | — |
| Pinned Cargo with sccache | 93.58 | 7.98 | 11.52 | 68.42 |

All seven commands passed 5 tests with 8 filtered out. Each emitted the same 551 Cargo artifact records by package, target kind, enabled features and profile, including build scripts and proc macros. The linked Lab executables had the same dynamic libraries. The edit yielded zero cache hits. The primed fresh target hit 381 Rust and four C compilations and ran 12.56 s faster than the uncached clean build. The first cache fill cost 12.60 s more. The single 0.06 s edit difference provides no basis to change the daily loop. Keep sccache local to the trial. The server received a stop request after the last statistics capture. `compare-cache.py`, `cache-comparison/results.json`, per-phase Cargo output, timing, stats and `stop.log` preserve the comparison.

#### Available model modes

Codex CLI 0.173.0-alpha.4.1 listed both `fast_mode` and `ultrafast_mode` as enabled client features. The account catalog returned by `codex debug models` listed 12 entries, all advertising only the additional speed `fast` and service tier `priority` labelled **Fast**. No entry advertised an Ultrafast tier. See `client-features.txt` and `model-tiers.json`. A matched Ultrafast run and any speed or quality difference remain unverified. The owner can identify an available Ultrafast model/tier or explicitly select a Fast-versus-standard comparison as a different experiment. Preserve the same task, base, permissions, context, acceptance and clock for both arms. The catalog's advertised speed is not a timing sample.

#### Reading the handoff on the trial host

Use the PR head, base and draft CI receipt to identify this ticket. `target/r-tools-4/HANDOFF.md` indexes its exact commands, selection, timing, remaining decisions and raw files. For the incoming R-TOOLS-3 reference, read `target/r-tools-3/pr18-ci.json` and `ref-publish.path`, then check the recorded revision against the immutable reference's `identity.json`. Run `scripts/rustui-tools ref CHECKOUT` on the corresponding clean canonical checkout. Check the returned directory and both executable hashes. A prior CI receipt describes the time it was captured. Use the target PR's own receipt and source for new decisions.

The exact Lab selector is `-p rustui-lab --lib --features headless-bench --locked --offline first_paint_tests -- --test-threads=1` with `RUSTUI_G5_PROFILE=1`. Under `g0::headless::warm::edits::first_paint_tests::`, the five required names are:

```text
cold_visible_source_rows_reach_the_native_shaper_before_first_paint
first_and_settled_delimiter_frames_keep_text_and_visible_caret
first_paint_of_tab_free_delimiters_does_not_shape_an_unused_space
reversed_selection_and_caret_return_with_the_scrolled_source_row
wrapped_mixed_script_preedit_keeps_its_text_caret_and_pixels
```

R-TOOLS-4 consumed the R-TOOLS-3 files on this host. `consume-handoff.py` checked the incoming exact head and reference revision, passed the canonical checkout to the normal cache verifier, and independently checked both binary hashes. Verified reuse took **3.60 s**. The earlier build reached verified binaries in 378.36 s before its publication error. The observed difference was **374.76 s**. This measures reuse of the existing Lab/F0 artifacts. Human handoff and model-token savings were not timed. `reuse.json` records the command, hashes and timings.

| Remaining WAL item | Disposition at this checkpoint |
| --- | --- |
| Day-to-day screening | Pinned Cargo. The prior opt-in screening profile and type-check lane remain available. The original acceptance and scoring profiles still govern their respective gates. |
| Toolchain and linker alternatives | Prior pinned/nightly and linker measurements retained. Nightly frontend gain was cold-only, Cranelift remains blocked, and the prior alternate-linker deferral stands. |
| Blaze | Blocked at native dependency compilation. Both fixture attempts recorded, zero Lab tests executed. Requires upstream compiler fixes and an M1-compatible release/toolchain before comparison. |
| sccache | Measured locally with identical tests. No adoption for the edit loop. |
| Ultrafast | No advertised account tier for a matched trial. Needs an available model/tier or an explicitly different comparison. |
| File handoff, shared references, screening selection, CI receipts, native lock and PNG evidence | Reference reuse exercised from the incoming handoff. Retain existing R-TOOLS-3 receipts, pixel captures and negative controls. The new draft carries its own exact-head receipt. |
| Historical CI and scratch | Coverage proposal and observed job times recorded. Changing CI or deleting archived material needs an owner decision. |
| Product and migration gates | No scored product run on this ticket. Outstanding relative and P3b rows, presented latency, GPU/energy and final migration approval remain with their product tickets. |

### R-TOOLS-5 Historical CI coverage

The [assertion crosswalk](R-TOOLS-5-CI-COVERAGE.md) accounts for 34 distinct compiled tagged cases, the separate six G5 selectors and the 39 fixture harness cases. R-TOOLS-5 restores the disabled-item starting state, the accessibility writer's set/clear assertions, nested inert focus and the Kit Tree fixture. It runs the original grid delegate fixture from the live release source suite. Preserve the original mixed-direction plain line and the separately tested slider snapping expectation.

The historical source block took 702 s on PR #18 and 628 s on PR #19. Both are completed Jobs API measurements. The proposed job split keeps the tagged fixture flags, replay, controls and cache cleanup together. It requires owner approval for job and branch-protection policy and for the remaining live coverage gaps. The running workflow continues to use the existing source job.

The raw local and CI evidence is under `target/r-tools-5/` on the trial host. Keep the original R-TOOLS-3 and R-TOOLS-4 handoffs and the frozen reference at revision `094409e61bf946cbe335c37268ab16a8a6214b24`. The draft PR carries its exact-head receipt and evidence index. The [outstanding product gates](KNOWN-FAILURES.md#r-perf-1-blockers-for-r-latest-v) still apply, including all 14 absolute P3b limits, the presented text-plus-caret gate and GPU/energy parity.

## R-CONSOLIDATE register

Candidate branch `r-consolidate`, from `0a9171afce6d7c688524424077628d20e563a219`; target `r-latest-foundation` at `8d48252f19eba5596246c900de5d11916f6590ed`. One docs-only commit. No product, test, tooling, dependency or CI changes. Only the owner approves merges. Main, PR #8 and the open state of PRs #11–#20 are preserved.

### Exact-head historical CI

Each job link below identifies the exact head, run and job. Run attempts are listed below from the workflow-run API. “Green” means source, linux and windows succeeded; conditional native jobs retain their skipped disposition and do not establish native acceptance.

| PR | Head SHA | Source | Linux | Windows | Conditional build | Native smoke | Run attempt |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [#11](https://github.com/abouzoubaa/rustui2/pull/11) | `754acc521df7109d6f70e4cb3894aac93d610809` | [cancelled](https://github.com/abouzoubaa/rustui2/actions/runs/47372601245/job/145190182871) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47372601245/job/145190185747) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47372601245/job/145190186276) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47372601245/job/145190185628) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47372601245/job/145190185929) | 2 |
| [#12](https://github.com/abouzoubaa/rustui2/pull/12) | `9898328247c3143eff53c47fcacb983b7e0760c0` | [failure](https://github.com/abouzoubaa/rustui2/actions/runs/47463012192/job/145492870092) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47463012192/job/145492870304) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47463012192/job/145492870373) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47463012192/job/145492871583) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47463012192/job/145492871633) | 1 |
| [#13](https://github.com/abouzoubaa/rustui2/pull/13) | `e7ded2022bbeeb269d16e2693b08592dd46dda77` | [failure](https://github.com/abouzoubaa/rustui2/actions/runs/47533401635/job/145715597882) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47533401635/job/145715598216) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47533401635/job/145715598102) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47533401635/job/145715598930) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47533401635/job/145715599213) | 1 |
| [#14](https://github.com/abouzoubaa/rustui2/pull/14) | `094409e61bf946cbe335c37268ab16a8a6214b24` | [failure](https://github.com/abouzoubaa/rustui2/actions/runs/47547832086/job/145760394866) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47547832086/job/145760394540) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47547832086/job/145760394896) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47547832086/job/145760395700) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47547832086/job/145760439452) | 1 |
| [#15](https://github.com/abouzoubaa/rustui2/pull/15) | `9dbffeb0e89bffd7f6ee585eb9e0732874849cf3` | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47553818802/job/145779284124) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47553818802/job/145779283898) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47553818802/job/145779284098) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47553818802/job/145779285368) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47553818802/job/145779285688) | 1 |
| [#16](https://github.com/abouzoubaa/rustui2/pull/16) | `0ea0f9d5fef72dfc8b90239820a9748d42907c99` | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47561372986/job/145803187497) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47561372986/job/145803187524) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47561372986/job/145803187379) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47561372986/job/145803188459) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47561372986/job/145803188833) | 1 |
| [#17](https://github.com/abouzoubaa/rustui2/pull/17) | `d5a68ed2227fb0505d461acb5477b1152f6742c3` | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47578933021/job/145858679220) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47578933021/job/145858679384) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47578933021/job/145858679084) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47578933021/job/145858680251) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47578933021/job/145858680341) | 1 |
| [#18](https://github.com/abouzoubaa/rustui2/pull/18) | `1617263002e8f75f49f38ec6b0ca045d6dd1cd9f` | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47583987302/job/145874649011) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47583987302/job/145874649139) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47583987302/job/145874649155) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47583987302/job/145874650645) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47583987302/job/145874650605) | 1 |
| [#19](https://github.com/abouzoubaa/rustui2/pull/19) | `cbd7c46fc51a02896cba657a01e8e39d365e79fe` | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47587225186/job/145884980905) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47587225186/job/145884980923) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47587225186/job/145884980633) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47587225186/job/145884982341) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47587225186/job/145884982202) | 1 |
| [#20](https://github.com/abouzoubaa/rustui2/pull/20) | `0a9171afce6d7c688524424077628d20e563a219` | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47596451303/job/145914448156) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47596451303/job/145914447871) | [success](https://github.com/abouzoubaa/rustui2/actions/runs/47596451303/job/145914448116) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47596451303/job/145914449726) | [skipped](https://github.com/abouzoubaa/rustui2/actions/runs/47596451303/job/145914449706) | 1 |

PR #11 source was cancelled (infrastructure/execution status, no completed
source acceptance). PRs #12, #13 and #14 first fail the same **test** assertion
at `scripts/check_work_budgets.py:39`: typing views budget 452, measured 451;
layout nodes 4,048 versus 4,045 and prepaints 6,764 versus 6,760 follow, in both
typing modes. These are not compiler or measurement failures. PR #15 resolves
this historical source failure with `9dbffeb0e89bffd7f6ee585eb9e0732874849cf3`,
applying the explicit 5 Dec L-0202 owner decision. It keeps 223 frames and all
nine negative controls. PRs #15–#20 have successful source/linux/windows jobs;
this does not resolve independent performance or native acceptance gates.

### Ancestry, scope and candidate acceptance

Native `git merge-base --is-ancestor <head> HEAD` returned 0 for each of the
ten full heads above. The sole PR #21-exclusive commit
`cf391cb7e00b38310042a2447c489ff749b3bfe0` returned 1 (excluded). Shared prior
history is included through #20. `git rev-list --count
HEAD..origin/r-latest-foundation` returned 0. Repeat these commands against the
final candidate and link their raw output in the same PR.

Raw evidence is outside Git at
`/Users/Abium/Developer/rustui2-evidence/R-CONSOLIDATE/`. Historical REST PR,
check-run and workflow-run responses are `pr-N.json`, `pr-N-checks.json` and
`pr-N-runs.json`; failed source logs are `pr-N-source.log` for N=12,13,14.
`ancestry-precommit.txt` preserves the initial ancestry results. The PR handoff
must name the final candidate SHA, final ancestry and docs-only diff output,
local gate commands and exit codes/totals, CI run/attempt IDs, exact-head review
and unresolved findings. Final-SHA evidence belongs in that handoff to avoid a
second documentation commit changing the tested head.

Use Cargo 1.100.1 and `CARGO_TARGET_DIR=$HOME/.cache/rustui-target`.
Required local commands are `scripts/check.sh`,
`python3 scripts/rustui_native.py -- scripts/verify-release.sh source`,
`python3 scripts/rustui_native.py -- scripts/public-api-snapshot.sh --gate`,
`python3 scripts/rustui_native.py -- scripts/public-api-snapshot.sh --report
/Users/Abium/Developer/rustui2-evidence/R-CONSOLIDATE/public-api-report.txt`, and
`python3 scripts/rustui_native.py -- python3 scripts/check_platform_dependency_graphs.py`.
The dependency guard must establish zero Zed engines in all four graphs. No
performance measurement is authorized. Capture CI once with
`scripts/rustui-tools ci-register PR --head SHA --output NEW.json`; request
`@codex review` explicitly for that head. Source, linux and windows must each
complete successfully and that SHA's independent review must have zero open
findings. Queued, cancelled, skipped or older results do not satisfy these
requirements. Keep this PR open and unmerged, even if all pass.

[Proposed next sequence](../R-PLAN.md#r-consolidate-and-proposed-post-consolidation-order).
[Separate text and cosmic-text blockers, plus all retained gates](KNOWN-FAILURES.md#r-fix-1--mixed-direction-plain-line-caret-and-hit-testing).

## R-FIX-1 scope stop

Foundation `7844a8d731c44faab4ee936b7ae7e4b8238776bd`, Cargo and rustc 1.100.1.
The PR #21 integration test was copied byte-for-byte (Git blob
`e85651565c49b279b4adf4718b42bf1409ddeb40`). The unfiltered
`cargo test -p rustui --test gpui_plain_bidi --locked --offline -- --nocapture`
selected both cases on macOS. Both failed (exit 101). The following values are
the measured baseline and the original assertions. No corrected values have
been measured.

| Probe | Observed | Required |
| --- | --- | --- |
| Tagged closest bytes at x = 1, 9, 11, 19, 21, 29, 31, 39 | 4, 2, 2, 0, 0, 6, 7, 7 | 6, 4, 4, 2, 2, 0, 6, 7 |
| Tagged carets for bytes 0, 2, 4 (px) | 0, 0, 0 | 30, 20, 10 |
| Tagged direct hit at x = 25 | Some(0) | Some(0) |
| CoreText visual byte order for AאבגZ | 0, 5, 3, 1, 7 | 0, 5, 3, 1, 7 |
| CoreText byte 3 caret (px), closest and direct hit | 12.84502, 1, Some(3) | 32.130203, 3, Some(3) |

A native probe shaped two strings in Helvetica at 20 pt: A + LRO (U+202D) +
period + PDF (U+202C) + Z, and the same text with RLO (U+202E). Both produced
glyph IDs 36, 17, 61 at x = 0, 13.3398, 18.8965, width 31.1133, in the same
font with UTF-16 indices 0, 2, 4 (UTF-8 offsets 0, 4, 8). CoreText reported
the period's run as LTR in the first case and RTL in the second. Its leading
edge is therefore at 13.3398 or 18.8965 px respectively.

The [Apple plain-line producer](../../../crates/rustui-gpui-fast-apple/src/text_system.rs#L682-L742)
merges consecutive native runs by font and stores neither their direction nor
the source string. That gives the two lines identical plain layout inputs.
A downstream choice of affinity still needs the missing direction to identify
the appropriate edge. The tagged multi-glyph case alone cannot prove correctness
for these singleton runs or a single-glyph lam-alef ligature. Wrapped backend
rows already carry explicit cluster ranges and direction.

**Blocked pending owner scope decision.** Preserve resolved direction and
cluster boundaries when the shaper constructs plain layouts, then exercise
both affinities and round trips before closing the blocker. The present WIP
contains the red tests. Affinity, round trips, pixels, IME, work counts and
final acceptance remain unverified. See the PR handoff for the WIP identity,
CI receipt and raw evidence at
`/Users/Abium/Developer/rustui2-evidence/R-FIX-1/`.

### R-FIX-1 continuation — tagged hunk map and producer ownership

The owner authorized restoring cluster direction and boundaries in plain-line producers.
The selected baseline is the pushed WIP `1f0d5413dfd650f54951ede2499de70f24cdf05f`.
The map below uses original hunk start lines at `b9a7a504`. For plain hits the
approved Kit 0.9 series is `patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch`.
For wrapped rows it is `patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch`.

| Tagged native file and hunk starts | Fast 0.1.20 implementation and disposition |
| --- | --- |
| Plain, core line_layout.rs 30, 130, 150, 180, 250, 259, 991, 1219 | Owned core `src/text_system/line_layout.rs`: layout payload, direct/closest/caret queries (162, 179, 216), both halves of `split_at` (253), synthetic layout constructor and tagged pointer test. The tagged test supplied explicit clusters. The unchanged #21 synthetic case supplies only shaped glyphs. |
| Plain, core line.rs 100, 367, 1081, 1572, 1744, 1812 | Owned core `src/text_system/line.rs` layout reconstruction at 114 and 384 and test literals at 1074, 1459, 1678, 1705. Tagged code initialized optional geometry on these paths. |
| Plain, platform.rs 1713 | Owned core `src/platform.rs`, NoopTextSystem layout_line at 1805. |
| Plain, Apple text_system.rs 639 | Owned Apple `src/text_system.rs:682–741`. Tagged Apple supplied no plain cluster payload. Current code merges consecutive equal-font runs. Capture native direction before this merge. |
| Plain, WGPU cosmic_text_system.rs 808, 967 | `vendor/gpui-fast-wgpu-0.1.20/src/cosmic_text_system.rs:783,832–866`. Empty layout and conversion of cosmic glyphs. Tagged conversion carried start/end/x/width/level. Current adapter copies the start, discarding end and direction. Paragraph joining at 620 also rebuilds a layout. |
| Plain, Windows direct_write.rs 596 | `vendor/gpui-fast-windows-0.1.20/src/direct_write.rs:596`. Tagged Windows supplied no payload. Current native callback reads the UTF-16 cluster map at 1421 and emits glyph starts. Windowed Windows selects DirectWrite in `src/platform.rs:196`. |
| Plain, Kit tab_stops.rs 114, 149, 225 and text/inline.rs 2503 | `crates/rustui-gpui-base/src/input/base/tab_stops.rs:96–137` reconstructs the layout with shifted glyph coordinates. The tagged production hunk shifted cluster x by the corresponding tab expansion, with a dedicated regression and a test constructor. The inline test layout is now at `src/text/inline.rs:2700`. |
| Wrapped, core platform.rs 38, 1591 | Owned core imports and `PlatformTextSystem::layout_line_wrapped` at 1712 already support backend rows. |
| Wrapped, core line.rs 472, 502, 1389 | Owned core `src/text_system/line.rs:497,548,1348` contains the row paint paths and test layout initialization. |
| Wrapped, core line_layout.rs 56, 304, 334, 393, 447, 633, 647, 970 | Owned core carries explicit direction and byte ranges in `WrappedGlyphCluster`, row-local geometry in `BackendWrappedRow`, row storage and sizing at 421/453, hit and caret dispatch at 514/577, cache construction at 775–800, and the wrapped-row unit test. This payload is specific to backend rows. |
| Wrapped, WGPU cosmic_text_system.rs 5, 272, 690, 752, 776 | Imports, platform hook, row shaping, unwrapped selection and row conversion belonged to the 0.1.14 adapter. The 0.1.20 registry adapter implements plain layout at 280 and shapes at 707. It has no wrapped-row override. |
| Package checksum hunks | Historical vendor package checksums describe the tagged artifacts. Current registry inputs are supplied through Cargo's directory source. |

Pinned offline Cargo metadata resolves Apple to the owned crate, but resolves both
`gpui-fast-wgpu@0.1.20` and `gpui-fast-windows@0.1.20` to registry packages in
`vendor/`. Linux re-exports the WGPU cosmic text system. Preserving the native
cluster data on both platforms requires editable sources for those adapters.
Importing and routing two new owned packages changes the dependency graph beyond
the approved metadata change. The tagged layout-payload port also requires a
scope decision for Kit tab expansion. The cosmic-text library itself is not the
source of this ownership blocker.

Both unchanged #21 tests were rerun with Cargo 1.100.1 (2 selected, 2 failed,
exit 101). The observed and expected values match the table above. First failure
is the behavior assertion at `gpui_plain_bidi.rs:29`, followed by line 61.
Producer and consumer implementation stopped before edits. Post-fix values,
affinity/round trips, cache/coalescing, work counts and acceptance gates remain
unverified. The verified frozen reference and raw Cargo metadata, tagged patches
and test output are in the handoff directory
`/Users/Abium/Developer/rustui2-evidence/R-FIX-1/continued-1f0d5413/`.

## R-FIX-1b adapter ownership preflight

Foundation `7844a8d731c44faab4ee936b7ae7e4b8238776bd`. A pinned rustc 1.100.1 field-compatibility probe compiled the two exhaustive initializer expressions copied from WGPU cosmic_text_system.rs:859 and DirectWrite direct_write.rs:596 against the old field set (exit 0). Adding the tagged optional `bidi_clusters` field produced E0063 for both expressions (exit 1). This isolates initializer compatibility and does not constitute a platform build. Ownership is required.

Initializer inventory at foundation (line numbers include inactive versions and test fixtures, before importing the two adapters). The complete search with surrounding declarations and return types is in `/Users/Abium/Developer/rustui2-evidence/R-FIX-1b/constructors.txt`.

| Rust source | Named LineLayout / ShapedRun literal lines |
| --- | --- |
| `crates/rustui-gpui-base/src/input/base/tab_stops.rs` | 113, 129, 161, 166, 277 |
| `crates/rustui-gpui-base/src/text/inline.rs` | 2693, 2700 |
| `crates/rustui-gpui-fast-apple/src/fast/release_gpui/src/platform.rs` | 1796, 1804 |
| `crates/rustui-gpui-fast-apple/src/text_system.rs` | 706, 734 |
| `crates/rustui-gpui-fast/src/fast/line_break.rs` | 294, 299 |
| `crates/rustui-gpui-fast/src/fast/number_shaping.rs` | 201, 206 |
| `crates/rustui-gpui-fast/src/fast/tests/em_metrics.rs` | 82, 87 |
| `crates/rustui-gpui-fast/src/fast/tests/interactive_text.rs` | 305, 332 |
| `crates/rustui-gpui-fast/src/fast/tests/number_shaping.rs` | 124, 129 |
| `crates/rustui-gpui-fast/src/fast/tests/text_shaping.rs` | 98, 103 |
| `crates/rustui-gpui-fast/src/fast/text.rs` | 964, 972 |
| `crates/rustui-gpui-fast/src/platform.rs` | 1834, 1842 |
| `crates/rustui-gpui-fast/src/text_system/line.rs` | 114, 337, 384, 1074, 1079, 1459, 1465, 1488, 1678, 1705, 1711, 1734 |
| `crates/rustui-gpui-fast/src/text_system/line_layout.rs` | 264, 280, 287, 296, 1072, 1077 |
| `crates/rustui/tests/gpui_bidi_input_hit.rs` | 7, 73 |
| `vendor/gpui-base-0.9.1/src/input/base/tab_stops.rs` | 94, 110, 151, 156, 257 |
| `vendor/gpui-base-0.9.1/src/text/inline.rs` | 2491, 2498 |
| `vendor/gpui-fast-0.1.14/src/fast/line_break.rs` | 294, 299 |
| `vendor/gpui-fast-0.1.14/src/fast/number_shaping.rs` | 194, 199 |
| `vendor/gpui-fast-0.1.14/src/fast/tests/em_metrics.rs` | 82, 87 |
| `vendor/gpui-fast-0.1.14/src/fast/tests/interactive_text.rs` | 305, 332 |
| `vendor/gpui-fast-0.1.14/src/fast/tests/number_shaping.rs` | 123, 128 |
| `vendor/gpui-fast-0.1.14/src/fast/tests/text_shaping.rs` | 98, 103 |
| `vendor/gpui-fast-0.1.14/src/fast/text.rs` | 931, 939 |
| `vendor/gpui-fast-0.1.14/src/platform.rs` | 1742, 1750 |
| `vendor/gpui-fast-0.1.14/src/text_system/line.rs` | 97, 317, 364, 1086, 1091, 1533, 1539, 1562, 1752, 1779, 1785, 1808 |
| `vendor/gpui-fast-0.1.14/src/text_system/line_layout.rs` | 224, 240, 247, 256, 981, 986 |
| `vendor/gpui-fast-apple-0.1.14/src/fast/release_gpui/src/platform.rs` | 1706, 1714 |
| `vendor/gpui-fast-apple-0.1.14/src/text_system.rs` | 616, 644 |
| `vendor/gpui-fast-web-0.1.14/src/run_replacements.rs` | 168, 192, 376, 382, 440 |
| `vendor/gpui-fast-web-0.1.20/src/run_replacements.rs` | 168, 192, 376, 382, 440 |
| `vendor/gpui-fast-wgpu-0.1.14/src/cosmic_text_system.rs` | 628, 804, 952, 963 |
| `vendor/gpui-fast-wgpu-0.1.20/src/cosmic_text_system.rs` | 626, 783, 848, 859 |
| `vendor/gpui-fast-windows-0.1.14/src/direct_write.rs` | 183, 427, 489, 594, 1391, 1454 |
| `vendor/gpui-fast-windows-0.1.20/src/direct_write.rs` | 183, 429, 491, 596, 1393, 1456 |
| `vendor/gpui-pre-0.3.12/src/platform.rs` | 1704, 1712 |
| `vendor/gpui-pre-0.3.12/src/text_system/line.rs` | 96, 318, 365, 1078, 1083, 1527, 1533, 1556, 1748, 1777, 1783, 1806 |
| `vendor/gpui-pre-0.3.12/src/text_system/line_layout.rs` | 287, 303, 310, 321, 1052, 1057 |
| `vendor/gpui-pre-apple-0.3.12/src/text_system.rs` | 607, 635 |
| `vendor/gpui-pre-apple-0.3.12/vendor/gpui/src/platform.rs` | 1688, 1696 |
| `vendor/gpui-pre-web-0.3.12/src/run_replacements.rs` | 168, 192, 376, 382, 442 |
| `vendor/gpui-pre-wgpu-0.3.12/src/cosmic_text_system.rs` | 628, 804, 954, 965 |
| `vendor/gpui-pre-windows-0.3.12/src/direct_write.rs` | 182, 425, 487, 592, 1391, 1454 |

Explicit constructor calls at foundation:

- `crates/rustui-gpui-base/src/input/base/element.rs` — 3152, 3332, 3357, 3481
- `crates/rustui-gpui-base/src/input/base/prepaint_reuse.rs` — 348, 412
- `crates/rustui-gpui-base/src/input/editor/display_map/text_wrapper.rs` — 2492, 2535, 2551, 2821, 2832, 2834, 2840
- `crates/rustui/tests/gpui_bidi_input_hit.rs` — 14, 83, 93
- `vendor/gpui-base-0.9.1/src/input/base/element.rs` — 2470, 2645, 2670, 2763
- `vendor/gpui-base-0.9.1/src/input/editor/display_map/text_wrapper.rs` — 1816, 1848, 1864, 2127

The Kit editor's display-map `LineLayout::new()` is a separate type. Fast's default initializers accept a new defaulted field. On the PR #23 branch the additional unchanged `gpui_plain_bidi.rs` fixture uses a `ShapedRun` literal and a `LineLayout` literal with default update syntax.

### R-FIX-1b ownership results

The WGPU copy matches all 36 vendor files by path and SHA-256. The Windows copy matches all 57, including each published manifest, checksum catalog, license and package lock. The workspace lock changes only the registry source and checksum lines for those two packages. Comparing locked Cargo trees with normal, build and dev edges, including resolved features on every row, gave identical results after removing the two owned path annotations. The dependency guard reported zero Zed engines and one owned Fast engine on each of the four graphs.

The existing Windows CI preparation fails before native tests. At `scripts/test_windows_platform.py:72`, its registry-entry matcher requires source and checksum fields for gpui-fast-windows 0.1.20. Those fields are absent by design for path packages. The same helper copies its test subject from vendor and inserts a second Windows override into the scratch manifest. Updating this fixture to test the owned candidate while keeping the original tagged control requires a change outside the approved hunk map. The mixed-direction blocker remains open. See the ownership PR for exact-head validation and the raw evidence directory.

The pinned native Playground release build produced 439 observed packages and zero unresolved notice gaps. Repackaging changed only the lockfile digest in the two notice manifests. Package entries, license text and all other snapshot files matched.

## R-OWN-ADAPTERS

[PR #24 and final-head acceptance receipt](https://github.com/abouzoubaa/rustui2/pull/24). The PR description carries the final SHA, run and attempt, review, selected native counts, release output and links to jobs. Raw host output is under `/Users/Abium/Developer/rustui2-evidence/R-OWN-ADAPTERS/`. Foundation is `7844a8d7`, the ownership input is `6e1b25ed`, and the fixture commit is `4891c1d8d`. Cargo and rustc are 1.100.1 on aarch64-apple-darwin. The frozen reference receipt is `ref.log`, revision `094409e6`.

| Check | Evidence |
| --- | --- |
| Original infrastructure failures | [Source job](https://github.com/abouzoubaa/rustui2/actions/runs/47608984985/job/145954048412) rejected the consumer's registry identities under `--locked` at `examples/external-consumer/Cargo.lock:2345` and 2373. The Windows fixture failed at `scripts/test_windows_platform.py:72` before selecting tests. |
| Fixture | Revised `prepare` succeeded for the tag (0.1.14), foundation (0.1.20 registry) and owned 0.1.20. In a disposable checkout it verifies the two owned manifest identities, both sets of path overrides and both lock entries, then instruments the selected Windows source. The registry control keeps its isolated copy. All cases keep the release manifest and exact locked serde edge. See `fixture-prepare.log`. |
| Native selection | Same `cargo test -p gpui-fast-windows --lib --locked --offline` with a nonzero passing-count assertion. [Foundation Windows run](https://github.com/abouzoubaa/rustui2/actions/runs/47607449228/job/145949198233) ran 39 passed / 1 ignored for the tag and 71 passed / 3 ignored for foundation 0.1.20. Zero failed or filtered in both. See the final-head receipt for the new Windows run. |
| Consumer lock | Pinned targeted update of the two 0.1.20 adapters. Only their registry source and checksum pairs were retained from the update. Every package version and dependency list is unchanged. Existing path resolution serves both in-tree and copied consumers. See `consumer.diff`. |
| Graphs | Compared foundation and candidate using pinned `cargo tree --manifest-path MANIFEST --workspace --locked --offline --target TARGET --edges normal,build,dev --format '{p}\|{f}'`. All eight full trees match after normalizing checkout roots and the two adapter path annotations. See `graphs.log` and the raw trees. `check_platform_dependency_graphs.py` found zero Zed engines in all four workspace graphs. |
| Distribution | WGPU tree `c80ab875` (36 files) and Windows tree `46b8045a` (57 files) match vendor including modes. Recursive byte comparisons passed. Both license SHA-256 values match `5f78a733701db49b73da93addad8cb74f816f3789ef30c3c0e959e943ecd99b4`. Notice freshness passed for 439 observed packages. See `identity.txt` and `notices.log`. |

Final local gates use `scripts/check.sh` and, under `python3 scripts/rustui_native.py --`, both native release modes (`scripts/verify-release.sh source` and `macos`) and `scripts/public-api-snapshot.sh --gate` and `--report FILE`. The PR retains independent results for each. Adapter behavior and bidi restoration belong to the separate implementation ticket.

## R-FIX-1c matched release qualification

### R-FIX-1c qualification of `cdb2bcf46240d3c7fe050ce0cd7976ca93d056ad`

Foundation `7844a8d731c44faab4ee936b7ae7e4b8238776bd`. Candidate `cdb2bcf46240d3c7fe050ce0cd7976ca93d056ad`. All four invocations of `python3 scripts/rustui_native.py -- scripts/verify-release.sh macos` exited 1. The three named failures reproduced on both commits; all other release steps passed. This qualifies #24 for the owner-authorized foundation merge. Final release remains blocked.

MacBookPro18,2, arm64, macOS 27.3 (26C5047e), Cargo/rustc 1.100.1, console session 100014. The runs used the same physical checkout path, shared target cache, bundle destination, release command and native lock. Display and idle sleep were inhibited for the comparison. The WindowServer session was unlocked. Each native probe became frontmost after launch and remained frontmost until termination.

| Run | UTC interval | Window / panel frontmost samples | Gate exit | Raw output SHA-256 |
|---|---|---|---:|---|
| foundation-1 | 2026-12-06T05:37:13Z – 2026-12-06T05:39:10Z | 69 / 82 | 1 | `4db566eb66af5863dc103c0facd8e30e630d837ead9f05b4a36d88de4d413dba` |
| candidate-1 | 2026-12-06T05:39:12Z – 2026-12-06T05:41:08Z | 67 / 82 | 1 | `6e606e78bd2de3d348be09c6e5ec1c09d19c224c6cda25d7626cab947719d10f` |
| candidate-2 | 2026-12-06T05:41:09Z – 2026-12-06T05:43:05Z | 69 / 82 | 1 | `fc08fc3cbf0b176f2ba29a4529d5d5d33d9b9ee2ac56add545a9b3dc4a91672b` |
| foundation-2 | 2026-12-06T05:43:06Z – 2026-12-06T05:45:02Z | 68 / 83 | 1 | `94669273d2a457902c16ea27feaa1caca7c403ed68c3cd8264360364430bf90e` |

| Check | Foundation 1 / 2 | Candidate 1 / 2 | Type and first diagnostic |
|---|---|---|---|
| Native focus | FAIL / FAIL | FAIL / FAIL | Test. [focused-element.swift line 47](https://github.com/abouzoubaa/rustui2/blob/cdb2bcf46240d3c7fe050ce0cd7976ca93d056ad/scripts/native-release/focused-element.swift#L47). Both window and panel reported `AXWindow` for the named input. |
| Full-workspace formatting | FAIL / FAIL | FAIL / FAIL | Code. First difference at [alert_dialog.rs line 1](https://github.com/abouzoubaa/rustui2/blob/cdb2bcf46240d3c7fe050ce0cd7976ca93d056ad/crates/rustui-gpui-base/src/alert_dialog.rs#L1). Same 21 files in every run. |
| Apple rounded-clip fixture | FAIL / FAIL | FAIL / FAIL | Test infrastructure. Rustfmt could not load `rounded_clip_fixtures.rs` at [layers/tests.rs line 31](https://github.com/abouzoubaa/rustui2/blob/cdb2bcf46240d3c7fe050ce0cd7976ca93d056ad/crates/rustui-gpui-fast-apple/src/fast/layers/tests.rs#L31). It is a separate diagnostic inside the format step. |

The complete format diagnostic blocks match after removing the checkout prefix (SHA-256 `f34ce3c1c2bd84fd8c838988e15ce60b8da496cd704593e1eb9328eded91d52d`).

Each run passed source verification, focus build, workspace check, locked external consumer, library tests, integration tests, doctests, metadata, release build and notices (439 packages, zero gaps). Packaging was withheld by the original gate in all four runs.

[Three open blockers and proposed tickets](https://github.com/abouzoubaa/rustui2/blob/1deab0c916943bb5ac2d471b717923d04049ff28/docs/stage-r/latest/KNOWN-FAILURES.md#r-fix-1c-inherited-full-macos-release-blockers)

[Foundation merge with both verified parents](https://github.com/abouzoubaa/rustui2/commit/44f7282966fd8b7150868d0edd8cfcf91810912b).

### R-FIX-1c producer and caret restoration

PR #23 incorporates foundation by merge commit `582ab8606a6bcad097808471d9a787c2ffef5a56`. Cargo 1.100.1 selected both original controls before the change. The only construction change in the tagged fixture supplies its original four visual clusters. All original assertions remain intact.

| Assertion | Before | Required and observed on CoreText |
|---|---|---|
| Closest byte at x = 1, 9, 11, 19, 21, 29, 31, 39 | 4,2,2,0,0,6,7,7 | 6,4,4,2,2,0,6,7 |
| Carets for bytes 0, 2, 4 | 0,0,0 | 30,20,10 |
| Direct hit at x = 25 | 0 | 0 |
| Native AאבגZ at byte 3 | 12.84502 px, closest 1, direct 3 | Right edge of the shaped Bet (32.130203 px on the preflight host), closest 3, direct 3 |
| Visual glyph byte offsets | 0,5,3,1,7 | 0,5,3,1,7 |

CoreText reads direction before adjacent equal-face runs join. Cosmic supplies visual bounds, byte ranges and resolved levels for each row. DirectWrite supplies direction and advances from the native glyph run and maps UTF-16 clusters back to UTF-8. Fast shares the resulting geometry across cache copies. Kit shifts each visual cluster and its glyphs together when expanding tabs.

The native test selects each positive-width cluster in both halves, tests direct and closest hits and round-trips both affinities at shared edges. It probes the interior UTF-8 character boundaries of lam-alef, e plus acute and the ZWJ emoji, the two period overrides, adjacent equal-font runs, cached and fixed-cell layouts, three mixed tab arrangements and wrapped rows. The first macOS run exposed an affinity mismatch at a shared edge after tab expansion. Visual-order tab placement and rounding-aware shared-edge ownership fixed it. The final macOS selection passed 19 cases (14 cluster and Kit controls, two PR #21 assertions and three existing bidi tests).

Reproduce with `python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test -p rustui --test gpui_plain_bidi --test gpui_bidi_cluster_controls --test gpui_bidi_input_hit --locked --offline -- --test-threads=1 --nocapture`. The candidate receipt on PR #23 tracks the independent CI, review, release and work-count results. The three inherited release blockers remain mandatory.

### R-FIX-1c scope stop

Implementation stopped at `e6c7a24e0c35daf02d00c66136211b04e0ce847b`. The independent review of that commit raised four open findings.

| Finding | Evidence on the reviewed commit |
|---|---|
| DirectWrite's RTL cluster pen advances left, while emitted glyph positions advance right. | [Native callback](https://github.com/abouzoubaa/rustui2/blob/e6c7a24e0c35daf02d00c66136211b04e0ce847b/crates/rustui-gpui-fast-windows/src/direct_write.rs#L1458) · [Review](https://github.com/abouzoubaa/rustui2/pull/23#discussion_r4815420174) |
| Backend paint paths force left alignment. | [Wrapped line painter](https://github.com/abouzoubaa/rustui2/blob/e6c7a24e0c35daf02d00c66136211b04e0ce847b/crates/rustui-gpui-fast/src/text_system/line.rs#L510) · [Review](https://github.com/abouzoubaa/rustui2/pull/23#discussion_r4815420175) |
| A retained measurement treats an empty boundary list as an unwrapped line. | [Measurement reuse](https://github.com/abouzoubaa/rustui2/blob/e6c7a24e0c35daf02d00c66136211b04e0ce847b/crates/rustui-gpui-fast/src/fast/text.rs#L425) · [Review](https://github.com/abouzoubaa/rustui2/pull/23#discussion_r4815420179) |
| Interactive hitboxes use unwrapped glyphs and cannot represent the later Cosmic rows. | [Production row iteration](https://github.com/abouzoubaa/rustui2/blob/e6c7a24e0c35daf02d00c66136211b04e0ce847b/crates/rustui-gpui-fast/src/fast/interactive_text.rs#L128) · [Review](https://github.com/abouzoubaa/rustui2/pull/23#discussion_r4815420181) |

The mapped test initializer lives in `fast/tests/interactive_text.rs`. The production hitbox implementation lives in `fast/interactive_text.rs`. A list of offsets into the original single-line glyphs cannot encode the reordered, row-local clusters from the wrapped shaper. Adapting this consumer requires a scope decision. The code and all four findings remain available for independent review.

On this code head, `scripts/check.sh` exited 101 at Clippy before running its test groups. The newly included Kit tests surfaced two redundant f32 conversions at lines 285 and 299 and a chunks_exact lint at line 373. [First diagnostic location](https://github.com/abouzoubaa/rustui2/blob/e6c7a24e0c35daf02d00c66136211b04e0ce847b/crates/rustui-gpui-base/src/input/base/tab_stops.rs#L285)

The pinned source release gate passed. The RustUI public API gate passed in all three configurations. The Fast/Kit report completed and shows Fast's added plain cluster field, affinity and visual-side enums, cluster constructor and three caret queries. Those Fast API additions await owner review. The dependency guard found zero Zed engines across all four locked graphs.

The separate `scripts/rustui-tools test --fast --work-budgets` run passed nine scenes and rejected all nine injected operations. Both typing modes produced 223 frames, 451 views, 4,045 layout nodes, two leaves, eight dirty layouts, 6,760 prepaints and zero full injections or highlights. Borrowed typing made 355,238 allocations totaling 397,115,039 bytes. Copied typing made 359,463 allocations totaling 730,032,488 bytes. These are work counts.

The Linux workspace passed the tagged PR #21 assertion. Thirteen of fourteen cluster and tab tests passed. Font lookup failed when selecting Noto Sans Arabic at line 120 of the new test. The remaining Arabic, ligature, combining and emoji cases in that test did not execute. The separate wrapped, tab, period and coalescing tests passed. [Linux job, run 47615832402 attempt 1](https://github.com/abouzoubaa/rustui2/actions/runs/47615832402/job/145975699089)

Windows passed the original tagged PR #21 test. The first failure was a loader error, 0xc0000139 (`STATUS_ENTRYPOINT_NOT_FOUND`), before the new native integration binary ran any test. The loader supplied no file or line. The separately staged current adapter selected 74 original tests, with 70 passed, one failed and three ignored. Its first failed assertion requires logical byte zero in Hebrew `אב` to sit at zero instead of the observed 14.484375 px (Consolas, 12 px, unsplit). Preserving that assertion conflicts with the requested direction-aware default caret. Both requirements remain visible for an owner decision. [Original Windows assertion](https://github.com/abouzoubaa/rustui2/blob/e6c7a24e0c35daf02d00c66136211b04e0ce847b/crates/rustui-gpui-fast-windows/src/direct_write.rs#L1942) · [Windows job, run 47615832402 attempt 1](https://github.com/abouzoubaa/rustui2/actions/runs/47615832402/job/145975699290)

The five existing first-paint, selection and editor guards passed. The Arabic/Japanese UTF-16 preedit fixture selected one test and passed.

The matched-clock pixel oracle compared all eleven 2400 × 1600 RGBA surfaces. Nine matched. The Arabic and Japanese preedit captures differed from the recorded reference. The test executables themselves passed. The oracle exited 1 at [the full-surface comparison](https://github.com/abouzoubaa/rustui2/blob/e6c7a24e0c35daf02d00c66136211b04e0ce847b/docs/stage-r/latest/editor-1e/verify-frames.py#L94). The first capture's Python environment lacked Pillow. Repeating the original command with Pillow installed in a disposable environment completed the comparison with no missing or extra frames.

| Preedit surface | Recorded RGBA SHA-256 | Candidate RGBA SHA-256 |
|---|---|---|
| arabic-preedit | `9721bf12ae282e39a94576d4c901f06d201bf097f3f335052b028b55c860836c` | `ddab918c83f35a961ae9aa3d869f3f35f6ce44c06eaf9da9343b277872921811` |
| japanese-preedit | `26fc0ba57fc706350411abf08717cc7f3bd117ea04efd9f47c26d19b172c344f` | `9ad7cbf1c8c9f06bcc80224bb97495d7659234276f792876cf2b4ce72ea134ea` |

Full `scripts/verify-release.sh macos` exited 1. Native focus, full-workspace formatting and the missing rounded-clip fixture reproduced the Phase 1 blockers. The source preflight, focus build, workspace and external-consumer checks, library and integration tests, doctests, metadata, release build and notices passed. Notices covered 439 observed packages with zero gaps. Packaging remained blocked.

An auxiliary attempt to build WGPU alone on Darwin hit Cargo's inactive-target resolver assertion at `cargo/src/cargo/core/resolver/features.rs:326` before compiling that adapter. The Linux and Windows job logs provide the native platform evidence. Resume requires an owner scope decision on wrapped-row consumers and the preserved Windows caret assertion. PR #23 stays open.

### R-FIX-1d wrapped consumers and preedit surfaces

R-FIX-1d starts at `161b59acb671c5574d74707b8346536b911ab25c` with pinned Cargo 1.100.1. The owner authorized testing DirectWrite caret and pointer coordinates against native visual geometry. Its regression still checks each font, size, run split, source character, piece width and total native advance. The tagged PR #21 assertions remain unchanged.

DirectWrite uses a direction-aware pen for glyphs and cluster bounds. The wrapped paint and pointer paths use the same visual row alignment. The retained size guard distinguishes backend rows from an unwrapped measurement. The Linux integration fixture exercises real mouse events on later Cosmic rows. A separate intrinsic-size fixture measures the same element narrow and unconstrained. Windows test executables embed the existing Common Controls v6 manifest. The bundled OFL Arabic face supplies the primary-font advance and native ligatures.

On the same Mac, foundation reproduced 11 reference images. Both R-FIX-1c preedit images changed exactly 39,223 pixels in the same two bands. Glyph and emoji sprites moved at x=173–2245, y=162–194 (30,855 pixels) and x=173–1195, y=202–234 (8,368 pixels). The marked input and caret lie outside the changed pixels. In an RTL-leading shaped row, the first visual glyph starts at byte 150. The old forward byte scan consequently uses that glyph to measure logical tabs at earlier offsets. For example, the tab at byte 127 starts at x=134.32373 with zero native advance. Its visual advance to the next 15.65332-pixel stop is 6.55615 pixels. The prior scan assigns a cumulative shift of 70.43994 pixels there. Restoring only the old measurement still changed both captures. Restoring both old measurement and glyph shifts in the diagnostic fixture recovered the historical RGBA hashes in full. Keep the recorded hashes and require the owner's decision on the side-by-side images.

The PR receipt links the two comparisons at the tested SHA, the exact selected tests, platform results, CI attempt and review. The existing three inherited full-release blockers and the separate cosmic-text ownership decision stay open.

Independent review of `abe68d6a191de43886d7b91e4dde2882f0a3c343` found that the foreground painter added a positioned first glyph to the row's right edge a second time for trailing underlines and strikethroughs. The correction uses the current row's coordinate origin. A render test compares underline, strikethrough and background endpoints for left, center and right alignment at five scale factors. All 13 line tests passed in Fast’s staged upstream fixture. [Review finding](https://github.com/abouzoubaa/rustui2/pull/23#discussion_r4815605498)

On that review input, Linux selected 16 cluster and Kit controls, two bidi controls and one tagged PR #21 control. Windows selected 15, two and one respectively, plus 71 current adapter tests passed with three existing ignores. macOS selected 15, three and both PR #21 controls. The full check passed 1,918 native tests with seven existing ignores plus all nine work budgets and nine injected-work controls. Both typing modes recorded 223 frames, 451 views, 4,045 layout nodes and 6,760 prepaints. The PR receipt identifies the superseding tested head. [Linux](https://github.com/abouzoubaa/rustui2/actions/runs/47620171920/job/145989239726) · [Windows](https://github.com/abouzoubaa/rustui2/actions/runs/47620171920/job/145989239941)

Review of `2aa837e96155314e368ff690483b706530010d28` found a second paint issue. Reversing DirectWrite's RTL glyph clusters exposed a forward-only decoration iterator. The painter now follows the logical byte ranges in either direction, retains the current run for adjacent glyphs and coalesces compatible underline ranges in either order. A three-color Hebrew test checks glyph sprites, backgrounds, underline byte ranges and strikethroughs at five scales. The staged Fast binary selected 13 line tests and 11 interactive-text tests. All 24 passed. [Review finding](https://github.com/abouzoubaa/rustui2/pull/23#discussion_r4815657513)

### R-FIX-1d remaining blockers

The product revision `4cead2f906b3ed0fbf0888c56b77208073535041` passed all four original findings' regression controls and both decoration follow-ups. A subsequent review identified another caller outside the authorized files. `TextLayout::wrapped_text()` walks the legacy glyph boundaries even when Cosmic provides independently shaped rows. With a hard newline at the end, the focused extraction control expected `"AאבגZ \nAאבגZ\n"` and returned `"AאבגZ AאבגZ\n"`. The soft newline was lost. The extraction finding stays open. [Public method](https://github.com/abouzoubaa/rustui2/blob/4cead2f906b3ed0fbf0888c56b77208073535041/crates/rustui-gpui-fast/src/elements/text.rs#L807) · [Independent review](https://github.com/abouzoubaa/rustui2/pull/23#discussion_r4815695603)

The fixed-clock Metal oracle on that product revision matched nine of eleven full surfaces. All eleven captures were present. The two remaining differences each affect 38,833 pixels of the existing wrapped text, with 30,979 changed pixels in the first band and 7,854 in the second. Compared with the earlier PR image, restoring styles by logical byte colors the number tokens in those rows, changing 7,526 pixels. The marked text and caret remain outside both changed bands. Foundation matched all eleven reference hashes. The diagnostic result above isolates the earlier tab placement. The new comparisons show the final geometry and syntax colors together. [Arabic comparison](r-fix-1d/arabic-preedit-final.png) · [Japanese comparison](r-fix-1d/japanese-preedit-final.png)

The exact product passed the local check, source verification, public RustUI API gate and internal report. The internal report is byte-identical to the R-FIX-1c report. All four locked dependency graphs have zero Zed engines. The Linux and Windows cluster/Kit selections passed 16 and 15 tests respectively. The Windows adapter passed 71 tests with three existing ignores. The prior receipt and all release, performance and ownership gates remain in force. The current head and complete gate results are in the PR receipt. [Linux](https://github.com/abouzoubaa/rustui2/actions/runs/47622520630/job/145996653237) · [Windows](https://github.com/abouzoubaa/rustui2/actions/runs/47622520630/job/145996653247)

### R-FIX-1e wrapped-text extraction and preedit geometry

Continue PR #23 from `fe62c22ba12d4223b81200ccabe178043000f80a`. The two extraction reproductions failed on that base. The candidate reads logical rows and preserves the native spacing of each “office” after a zero-width tab expands. Historical references fail the row-three tab-stop check. The visual decision and per-consumer coverage remain open following the Kit fixture stop. See the [consumer inventory, raw-coordinate table and triptychs](r-fix-1e/README.md) and [PR handoff](https://github.com/abouzoubaa/rustui2/pull/23). R-FIX-2 and all inherited gates retain their existing disposition.

### R-FIX-1f paragraph reflow and Kit selection

Start on PR #23 at `3cd7909b027872d5e4f5015487a87e9bee9b7437`. Fallback soft rows reuse CoreText or DirectWrite’s glyph substitutions and resolved direction from the whole paragraph. At a soft break, trailing whitespace takes the paragraph direction. The reflow control compares override, isolate and mixed-digit continuations against native paragraph clusters and checks the physical ends of both caret affinities. Its first CoreText run reversed four ASCII letters under a continued RTL override. The counter control independently observes calls reaching the native shaper. On its first run, the cold numeric path recorded one of twelve calls. The accessibility range control originally returned negative width for a selected Hebrew letter.

The exact-source fixture links the owned Kit source into an isolated workspace member with a libtest target. Cargo uses the original dev features and checksum-verified dev-only archives. At the starting revision this library test target could not compile. Seven calendar diagnostics appeared once its dev requirements were available. The owner authorized converting the actual keyboard day to a civil date in the test. The original four date expectations, two weekdays, selected value and keyboard operations are preserved. The mechanical diff follows. The [complete inventory](r-fix-1f/kit-inventory.md) enumerates the other library tests that this target had not run.

```diff
@@ -1231 +1231,4 @@ mod tests {
-                assert_eq!(s.keyboard_day(), civil::date(2026, 2, 1));
+                assert_eq!(
+                    s.keyboard_day().kit().expect("ordinary civil date"),
+                    civil::date(2026, 2, 1)
+                );
@@ -1234 +1237,4 @@ mod tests {
-                assert_eq!(s.keyboard_day(), civil::date(2026, 1, 25));
+                assert_eq!(
+                    s.keyboard_day().kit().expect("ordinary civil date"),
+                    civil::date(2026, 1, 25)
+                );
@@ -1236 +1242,4 @@ mod tests {
-                assert_eq!(s.keyboard_day(), civil::date(2026, 2, 25));
+                assert_eq!(
+                    s.keyboard_day().kit().expect("ordinary civil date"),
+                    civil::date(2026, 2, 25)
+                );
@@ -1238 +1247,4 @@ mod tests {
-                assert_eq!(s.keyboard_day(), civil::date(2025, 2, 25));
+                assert_eq!(
+                    s.keyboard_day().kit().expect("ordinary civil date"),
+                    civil::date(2025, 2, 25)
+                );
@@ -1240 +1252,7 @@ mod tests {
-                assert_eq!(s.keyboard_day().weekday(), Weekday::Sunday);
+                assert_eq!(
+                    s.keyboard_day()
+                        .kit()
+                        .expect("ordinary civil date")
+                        .weekday(),
+                    Weekday::Sunday
+                );
@@ -1242,2 +1260,8 @@ mod tests {
-                assert_eq!(s.keyboard_day().weekday(), Weekday::Saturday);
-                let day = s.keyboard_day();
+                assert_eq!(
+                    s.keyboard_day()
+                        .kit()
+                        .expect("ordinary civil date")
+                        .weekday(),
+                    Weekday::Saturday
+                );
+                let day = s.keyboard_day().kit().expect("ordinary civil date");
```

Run the guarded selection from the repository root with pinned Cargo 1.100.1. Use a fresh fixture directory and seed the registry cache with the Kit lock’s indoc and hdrhistogram archives. The runner verifies both SHA-256 digests.

```sh
python3 scripts/rustui_native.py -- python3 docs/stage-r/latest/r-fix-1f/kit-tests.py \
  "$EVIDENCE/kit" gpui-base text::inline::range_highlight_tests:: \
  text::inline::row_selection_tests:: wrapped_whole_leaf_carets_keep_their_line \
  wrapped_mixed_leaf_carets_keep_their_line calendar_keyboard_moves_pages_and_selects \
  selected_rtl_grapheme_has_logical_accessibility_range_and_visual_bounds --integrations
```

| Additive Fast method | Consumer and compatibility |
|---|---|
| `BackendWrappedRow::alignment_shift(&self, align: crate::TextAlign, width: Pixels) -> Pixels` | Paint and hit testing use the same row-local origin for left, center and right alignment. |
| `WrappedLineLayout::row_count(&self) -> usize` | Clamp and retained sizing include the rows supplied by a backend whose legacy wrap-boundary list is empty. |
| `WrappedLineLayout::row_width(&self, row: usize) -> Pixels` | Truncation measures the actual final visible row, including its reordered glyphs. |

These inherent methods preserve existing caller signatures and carry no new trait obligations. The two [Arabic](r-fix-1f/arabic-preedit.png) and [Japanese](r-fix-1f/japanese-preedit.png) comparisons display unscaled crops from v0.6.0, foundation and this candidate. Each candidate full surface differs from foundation in 38,632 pixels. The owner retains the final visual decision. The exact-head CI, suite and release results are tracked in the [PR receipt](https://github.com/abouzoubaa/rustui2/pull/23).

The first pushed candidate selected all 10 focused Kit library tests, including the original calendar keyboard test. Its five previously excluded integration binaries also selected and passed 17 tests. The [inventory](r-fix-1f/kit-inventory.md) gives every integration ID. The owner-approved calendar diff above remains the full calendar change. The Linux host caret control exposed a soft-wrap blank that Cosmic omits from its glyph output. Retain that source range at the paragraph's visual trailing edge. The follow-up native painter control checks cluster order and preserves the native ordering of glyphs within a cluster. [Linux caret failure](https://github.com/abouzoubaa/rustui2/actions/runs/47661435942/job/146119627902) · [Painter review](https://github.com/abouzoubaa/rustui2/pull/23#discussion_r4817235637)

The pinned release build observed 439 packages and collected their notices with zero unresolved gaps. Regeneration updates the lock binding, the two changed GPUI manifests and the RustUI package’s existing font notice. The shipped graph adds a direct Fast edge to unicode-bidi 0.3.18, which was already locked and observed in the release binary. The isolated Kit fixture adds three test-only package identities and preserves every shipped package identity.

CoreText reproduced the painter finding on the row `A\u{202e}abc `. The painters visited source bytes 0, 7, 6, 5, 4 while the visual clusters required 0, 6, 5, 4, 7. Rows now group glyphs by visual cluster with a stable sort, preserving the original glyph sequence inside each cluster. The independent counter also checks cold one- and two-character numbers, which can reuse their native digit or pair probe for validation.

### R-TOOLS-7 Pre-push checks and workflow timing

Base `82f0591e247890845b94d147c5293d09595276f2` on `r-fix-1`. Run `scripts/rustui-tools pre-push --head FULL_SHA` on a clean macOS checkout. Omit the SHA for a working-tree screen. The command checks the packaged notice collection, the acceptance format packages, the three locked native graphs, the work-budget fixture identity and three exact R-FIX-1f regressions. The original Linux and Windows host executions remain necessary. Fixtures now key the builder independently of CLI help and reporting changes.

| Workflow area | Checkpoint |
|---|---|
| Ticket timing | `scripts/rustui-tools timing --jobs JOBS.json --head SHA --attempt N --session ROLLOUT.jsonl --output NEW.json` measures the span from first platform start to last finish. Session categories are interval unions within each category and can overlap. On R-FIX-1f, commands occupied 4,999 s and reasoning events 1,372 s of a 6,091 s session. The event stream cannot independently time human review or assign concurrent waiting to coding. |
| Local feedback | The PR #23 stale notice failed locally in 0.13 s. Its original source job took 244 s to conclude. A warm pre-push run took 4.44 s, including the three passed test IDs. No hosted or cross-platform saving is inferred from this comparison. |
| Python and native utilities | The inventory covers 320 tracked Python files under scripts and nine top-level one-offs in the R-FIX-1f evidence directory. On 53,039 files in 1,000 vendor packages, the median of three serial passes fell from 3.79 s to 2.57 s with identical per-file SHA-256 maps. Directory entries supply type information directly. Ripgrep 15.2 omitted the dangling symlink in the rejection control. Keep the Python verifier. Cargo-nextest was absent. The targeted tests ran in 0.05 s and the warm Cargo build took 0.54 s. Nextest coverage and savings are unverified. |
| Cargo build and link | On the base revision, pinned baseline vs opt-in screening took 95.26/86.33 s cold, 8.27/7.53 s warm and 11.33/10.37 s edited. All six first-paint IDs matched. Apple linker wall time was 0.65 s. Keep screening opt-in. The historical sccache trial rejected adoption for incremental edits. Blaze's current release is the previously tested M1-incompatible build. Its older hybrid used Cargo after the edit. Cranelift's documented native build-script and Mach-O failures remain open. |
| CI and cache reuse | Base run 47664065403 attempt 1 took 2,190 s across the three concurrent jobs. The source job took 2,189 s, Linux 663 s and Windows 694 s. On source, stable workspace checks took 621 s, source/replay 592 s and the tagged core and family steps 479 s together. The hosted build cache restored 4,065,980,417 bytes, then a save exceeded the remaining 4.9 GiB. Linux and Windows build/test pairs reuse their job-local target and keep tagged controls isolated. The source verifier now shares the checkout-local archive directory used by the origin audit. Each read authenticates its archive. With an empty Cargo home, the original took 5.40 s, first fill 5.68 s and verified reuse 2.48 s. Hosted end-to-end improvement requires matched runs. |
| Historical equivalence | The base passes the original PR #21 geometry assertions. That resolves the earlier geometry failure. Private-test graph identity and complete historical replacement remain unproved. Keep every historical job, selection and branch requirement. Removal requires owner approval. |
| Workflow and evidence | Direct macOS timing commands join the existing native lock, including the independent calibration subprocesses. Use the pushed SHA, exact-head receipt, raw evidence and frozen reference in the handoff. Preserve raw output under `target/r-tools-7` and build records under `target/rustui-build-loop/r-tools-7`. The account catalog offers Fast only. Ultrafast has no matched trial. |
| Product acceptance | PR #23's 35 inherited Kit failures, the two preedit visual decisions, full native release and outstanding Stage R performance and migration gates stay open. The ticket changes tooling only. |

[Base per-platform jobs and original assertions](https://github.com/abouzoubaa/rustui2/actions/runs/47664065403) · [Historical crosswalk](R-TOOLS-5-CI-COVERAGE.md) · [R-TOOLS-6 graph comparison](https://github.com/abouzoubaa/rustui2/pull/21) · [Open product gates](KNOWN-FAILURES.md#r-fix-1f-acceptance-on-pr-23)

### R-TOOLS-PARALLEL coordinator workflow and CPU build admission

Separate milestone based on fd505e178a21ed6aad19fd7bb16e79a2d130cb41. All eight original WAL sections and their open decisions remain in the [R-TOOLS-7 handoff](https://github.com/abouzoubaa/rustui2/pull/26#issuecomment-7461898615). Three concurrent read-only assignments covered installed configuration, native lock consumers and the historical acceptance handoff. The coordinator owns integration and acceptance.

On the 10-core, 64 GiB M1 Max, three fresh and three immediately reused target pairs per arm ran the same 11 core and 40 macro library test IDs with pinned Cargo 1.100.1, the Apple linker, two Cargo jobs per process and separate targets. Serial and two-process median elapsed times were 5.148/4.181 s fresh and 0.944/0.673 s reused. Summed user/system CPU medians were 5.85/5.77 s and 0.86/0.86 s respectively. Each target pair occupied 38,492 KiB. Sampled VM pressure stayed normal and swap used stayed at 1,337.56 MiB. Fresh targets used the existing vendored source and OS file cache. Use two only for the measured pair. A third build has no independent member in this selection. Product performance and whole-ticket speedup remain unmeasured. Trial order, full test IDs, raw logs and resource samples are under `target/r-tools-parallel/trials/`.

### R-INTEGRATE-1 foundation candidate

`r-integrate-1` targets `r-latest-foundation` from the qualifying PR #27 head and retains the ancestry of PRs #23, #26 and #27. The candidate records inherited failures and the three pending owner decisions. Exact-head source, Linux and Windows checks and Codex review qualify the candidate for owner review. All remaining Stage R gates stay open. [Starting CI](https://github.com/abouzoubaa/rustui2/actions/runs/47682283092) · [Known failures and owner decisions](KNOWN-FAILURES.md#r-integrate-1-inherited-blockers)

### R-CLOSE-1 owner decisions on PR #28

Adil approved both decisions at candidate `49ef8c143cb65bc4d03511443b8963fd5a12cb44` in Command Center revision 14 on 2026-12-06. Receipts #1 (20:22:01.856 UTC) and #3 (20:22:24.435 UTC) authorize the two RGBA hashes from the R-FIX-1f full-surface captures at `82f0591e247890845b94d147c5293d09595276f2`. [Arabic comparison](https://github.com/abouzoubaa/rustui2/blob/82f0591e247890845b94d147c5293d09595276f2/docs/stage-r/latest/r-fix-1f/arabic-preedit.png) · [Japanese comparison](https://github.com/abouzoubaa/rustui2/blob/82f0591e247890845b94d147c5293d09595276f2/docs/stage-r/latest/r-fix-1f/japanese-preedit.png)

Receipt #2 (20:22:09.456 UTC) accepts these three additive Fast methods.

- `BackendWrappedRow::alignment_shift(&self, align: crate::TextAlign, width: Pixels) -> Pixels`
- `WrappedLineLayout::row_count(&self) -> usize`
- `WrappedLineLayout::row_width(&self, row: usize) -> Pixels`

Final-head qualification and the separate owner merge decision remain pending.

## R-FIX-2 — cosmic-text source ownership

The workspace and external consumer resolve cosmic-text 0.19.0 from `crates/cosmic-text`. The move keeps the approved initial-span bidi postimage, pristine upstream checksum catalog, package licenses and lockfiles. The native release verifier checks the owned postimage directly. The origin audit retains its registry archive and scratch replay checks, and the retired helper and tests are in [historical scripts](../../../scripts/historical/cosmic-text-0.19.0). Acceptance still requires the native behavior, locked graph, oracle, release and review receipts for the final PR head.

## PATCH-CLOSURE-2 — manual replay guard and ordered backlog

The manual archive helper requires an explicit, isolated temporary root for both apply and reverse. The default read-only check still verifies the repository postimages. `test_archive_replay_refuses_checkout_and_round_trips_explicit_fixture` checks refusal before Git starts and exercises both directions in an isolated fixture. [Replay guard](../../../scripts/archive_unused_gpui_sources.py#L54) · [Guard test](../../../scripts/tests/test_archive_unused_gpui_sources.py#L34)

| PATCH-CLOSURE-1 finding | Write boundary |
| --- | --- |
| `apps/rustui-playground/package-app.sh:92,184` | Can move and remove owned source through the unrestricted bundle destination override. The release verifier invokes replacement mode. [Destination](../../../apps/rustui-playground/package-app.sh#L6) · [Release caller](../../../scripts/verify-release.sh#L194) |
| `vendor/xcb-1.7.1/build/main.rs:73` | Can overwrite owned source when `RXCB_EXPORT` points there. Normal generation writes to `OUT_DIR`. [Export selection](../../../vendor/xcb-1.7.1/build/main.rs#L27) · [Write](../../../vendor/xcb-1.7.1/build/main.rs#L73) |
| `scripts/materialize_windows_ci_checkout.py:31` | Supported callers populate new or disposable checkouts. The helper checks the commit and empty index, then uses `checkout-index` without force. A manual invocation can create missing files in another empty-index checkout. [Helper](../../../scripts/materialize_windows_ci_checkout.py#L14) · [CI caller](../../../.github/workflows/ci.yml#L265) · [Test caller](../../../scripts/test_windows_platform.py#L93) |

### First 16 ordered patch paths

The approved patches remain as historical evidence. PC-2 integrates the two companion feature changes and one Rust test. PR #31 merged at `53dfba259` with all 16 dispositions recorded. PC-3 corrects paths 8 and 12 to vendor-only and carries their owned syntax verification into the existing deferred Web phase. [Qualification sequence](../IMPLEMENTATION-PLAN.md#metal-fix-and-ci-r2-qualification)

| Order | Path under `patches/approved/` | SHA-256 hash group | Disposition | Evidence | Covering test or assertion |
| --- | --- | --- | --- | --- | --- |
| 1 | `fast/gpui-base-fast-feature-wiring-v1.patch` | `f8549b215a803bed80c8e74ed58adbe986dc7c5e93ab41842c145e331e961350` | Integrated | Base now forwards platform `test-support` only from Base `test-support` in `crates/rustui-gpui-base/Cargo.toml:46–51`. Component’s explicit feature at `crates/rustui-gpui-component/Cargo.toml:76–79` previously forwarded only to Base and Fast core. Its isolated Windows dependency tree lacked Fast Platform and the backend feature. | `test_base_test_support_reaches_owned_fast_platform_only_when_enabled` in `scripts/tests/test_check_platform_dependency_graphs.py` |
| 2 | `fast/gpui-base-fast-platform-test-dep-v1.patch` | `ccddc8fe180578ae1ff5c1783a9b438d6d848ad67eb8dbc9b8c62a8f95091498` | Integrated | The paired optional normal edge is `crates/rustui-gpui-base/Cargo.toml:107–112`, pinned to owned Fast Platform 0.1.20 with its defaults disabled. Compare the default dependency snapshots below. | `test_base_test_support_reaches_owned_fast_platform_only_when_enabled` in `scripts/tests/test_check_platform_dependency_graphs.py` |
| 3 | `fast/gpui-base-fast-test-support-path-v1.patch` | `47e3ffca8455f1c7d0212a5f9d71bab8aba48daf9f05e254f7dae8c3a9d3a25c` | Superseded | The owned dev path at `crates/rustui-gpui-base/Cargo.toml:218–230` replaces the old vendor pin. `owned-fast-path-wiring-v1.patch:92–95` explicitly redirects the historical edge and `ea7c19760514749b452acfc8273a765ba271d930` pins the current version. | `test_base_and_assets_keep_owned_fast_fixture_dependencies` in `scripts/tests/test_check_platform_dependency_graphs.py` |
| 4 | `fast/gpui-base-fast-test-support-v1.patch` | `06b2d3206dfb4d97ea2c85b75b11420508cab55d176e021fcda3a92df9d792a0` | Superseded | Owned Base’s Criterion, Indoc, Fast core and platform dev requirements at `crates/rustui-gpui-base/Cargo.toml:205–236` retain the historical roles and feature flags. The platform’s former default `multithreaded` is explicit. | `test_base_and_assets_keep_owned_fast_fixture_dependencies` in `scripts/tests/test_check_platform_dependency_graphs.py` |
| 5 | `fast/gpui-base-owned-gpui-pre-optional-v1.patch` | `5c08f8637fc5aa09a445f1841012ef5ec3462715f9849c7f6f302df96020ea2c` | Superseded | The owner-approved Fast-only graph replaces optional GPUI Pre selection. Base retains Fast, inspector forwarding and owned Fast macros at `crates/rustui-gpui-base/Cargo.toml:38–51,100–117`. See `IMPLEMENTATION-PLAN.md:130,135` and `ea7c19760514749b452acfc8273a765ba271d930`. | `test_owned_fast_routes_preserve_the_archive_wiring` in `scripts/tests/test_check_platform_dependency_graphs.py` |
| 6 | `fast/gpui-component-owned-gpui-pre-optional-v1.patch` | `a2ff9f2e26588410bbd737b2633e1d5528794d2c3a5673df2e87a8834cf955a7` | Superseded | The same owner-approved Fast-only replacement selects owned Component, Base and Assets. `crates/rustui-gpui-component/Cargo.toml:44–54,286–309` and `ea7c19760514749b452acfc8273a765ba271d930`. | `test_owned_fast_routes_preserve_the_archive_wiring` in `scripts/tests/test_check_platform_dependency_graphs.py` |
| 7 | `fast/gpui-component-vendor-manifest-normalize-v1.patch` | `252bf4e400094acbcb68eeb513a5d0f1b52ede8cadc1533fa9b60cd57efb8e96` | Already present | The approved final vendor postimage is exact at `vendor/gpui-component-0.9.1/Cargo.toml:278–283` (approved manifest `gpui-component-vendor-manifest-normalize-v1.json:9`). Shipping uses the owned Fast replacement at `Cargo.toml:44–48`. | `test_patch_checks_applies_and_reverses_exact_vendor_manifest` at `scripts/tests/test_f0_component_manifest_normalize.py:14–31` |
| 8 | `fast/gpui-component-web-syntax-v1-kit09.patch` | `5858f8a4e9ea7dcbe71d066b24ffba6b25bc7502a35696741661135230e5b604` | **VENDOR-ONLY-POSTIMAGE** | The approved postimage is present in historical Kit 0.9.1 at `vendor/gpui-component-0.9.1/Cargo.toml:397,423,491,527`, as recorded by `gpui-component-web-syntax-v1-kit09.json:14`. Shipping selects owned Kit 0.12 at `Cargo.toml:46`, where the syntax selectors differ (`crates/rustui-gpui-component/Cargo.toml:429,497,533`). Owned syntax verification is owed in the existing deferred Web phase. | `test_syntax_dependency_provider_precedes_runtime_consumers` (`scripts/tests/test_check_kit09_family_stack.py:132–145`) asserts historical fixture layer order. |
| 9 | `fast/gpui-kit-assets-owned-gpui-pre-optional-v1.patch` | `48837d56c8310da5a0d34dc79d96004b69efb60f5a6498a1c7405e40ff6f2195` | Superseded | The owner-approved Fast-only Assets wiring replaces optional GPUI Pre. `crates/rustui-gpui-kit-assets/Cargo.toml:38–42,66–71` and `ea7c19760514749b452acfc8273a765ba271d930`. | `test_owned_fast_routes_preserve_the_archive_wiring` in `scripts/tests/test_check_platform_dependency_graphs.py` |
| 10 | `fast/kit-assets-fast-dev-platform-v1.patch` | `5a6fd6c6878be2a9005af8212b039cb2a311715697a6d13028ac3750fe05f3fc` | Superseded | The Assets platform dev edge at `crates/rustui-gpui-kit-assets/Cargo.toml:76–87` selects owned Fast Platform 0.1.20 with the historical features. Former default `multithreaded` is explicit. | `test_base_and_assets_keep_owned_fast_fixture_dependencies` in `scripts/tests/test_check_platform_dependency_graphs.py` |
| 11 | `fast/owned-fast-path-wiring-v1.patch` | `9767da73cc79c4b088e8d724bf12737bf13274498068e878a742c692c89ac929` | Superseded | Owned Fast 0.1.20 paths in `ea7c19760514749b452acfc8273a765ba271d930` retain twelve original edges. The L-0036 companion restores the thirteenth at `crates/rustui-gpui-base/Cargo.toml:107–112` for explicit test support. The shipping graph remains identical. | `test_owned_fast_routes_preserve_the_archive_wiring` in `scripts/tests/test_check_platform_dependency_graphs.py` |
| 12 | `kit09/gpui-component-web-syntax-v1-kit09.patch` | `5858f8a4e9ea7dcbe71d066b24ffba6b25bc7502a35696741661135230e5b604` | **VENDOR-ONLY-POSTIMAGE** | The SHA-256 matches path 8. The alias entry at `patches/approved/kit09/kit09-stack.json:719–725` records the same historical manifest postimage. Owned syntax verification is owed in the existing deferred Web phase. | `test_syntax_dependency_provider_precedes_runtime_consumers` (`scripts/tests/test_check_kit09_family_stack.py:132–145`) asserts historical fixture layer order. |
| 13 | `v060-kit/release-kit-vendor-manifest-origin.patch` | `84ac562eecd99d3c71a59f799aa7fd7c9dd68220f0657e757360591348828b30` | Already present | `vendor/gpui-base-0.9.1/Cargo.toml` and `vendor/gpui-kit-assets-0.9.1/Cargo.toml` match both approved postimage hashes in `patches/approved/v060-kit/release-kit-vendor-manifest-origin.json:7–12`. | Isolated replay and digest assertion at `scripts/check_vendor_origins.py:143–187` |
| 14 | `block-0.1.6-stack-symbol-v1.patch` | `d0fc7338cf3e8cc97477157e1cff3719257566105909a2a3f2af788c03e5fac6` | Already present | The raw symbol address is retained at `vendor/block-0.1.6/src/lib.rs:64,261` and the archived owned copy. Both match `patches/approved/block-0.1.6-stack-symbol-v1.json:14`. Shipping macOS uses the raw address in `vendor/block2-0.6.2/src/stack.rs:260–267,393–398`. | Exact SHA-256 assertion for both retained files. Expected and observed `798f4b286defc8fa722247a4b6c031d2a9b5144fc916e2e5c4cbb0ed85c8b4dd`. The inherited legacy replay fixture stops before replay at its vendor metadata check (`scripts/apply_block_stack_symbol_patch.py:44`). |
| 15 | `fast/rustui-bidi-tab-layout-fast-v1.patch` | `29257ab2be464ca0edd7f74f70d00f65c23d766cb8d83456fa8ab15aa90ebf61` | Superseded | The retention of cluster geometry at `crates/rustui-gpui-base/src/input/base/tab_stops.rs:131–196` supersedes stripping clusters. The owned replacements are `e6c7a24e0c35daf02d00c66136211b04e0ce847b` and `abe68d6a191de43886d7b91e4dde2882f0a3c343`. | `directional_period_cache_coalescing_and_tabs` and `source_adjacent_tab_moves_the_entire_ffi_ligature` at `crates/rustui/tests/gpui_bidi_cluster_controls.rs:156–218,611–648` |
| 16 | `fast/rustui-bidi-tab-layout-test-fast-v1.patch` | `d86e7a917c8e67eda6bcc4814e6cbf729ccd71374e93b685b321a9a3b7970904` | Integrated test | The historical synthetic RTL glyph-order assertion is integrated as test-only code at `crates/rustui-gpui-base/src/input/base/tab_stops.rs:340`. | `rtl_glyphs_move_with_expanded_tab_stops` is included by `crates/rustui/tests/gpui_bidi_cluster_controls.rs:1–4` |

Pinned locked and offline Cargo trees for the default members and all workspace members are byte-identical before and after the paired feature change for macOS, Linux and Windows. The nine receipts include a standalone Component consumer with default features on each platform. All six shipping graphs exclude platform `test-support`. The isolated Component consumer enables the owned platform feature when it explicitly enables `test-support`. Raw trees and the feature-test reproduction are under `target/patch-closure-2/`.

The scoped prior-row crosswalk in `target/patch-closure-2/prior-reconciliation.csv` covers 48 relevant rows, including 40 with explicit shared-target or multi-target ambiguities. The other eight rows have exact caller bindings and fixture or target citations. It preserves the original D5 dispositions. [Carried audit residual](PATCH-AUDIT-RESIDUAL.md)

### Legacy Block replay qualification

**OUTSTANDING.** The inherited fixture fails its vendor checksum setup. The exact Block source postimages are recorded in the PC-2 table. The later deferred release check is retained and remains **NOT PASSED**. The helper, test, source, patch and metadata are byte-identical between foundation `5340b5fc` and PC-2. [Block postimage](LEDGER.md?plain=1#L2116) · [Qualification disposition](../IMPLEMENTATION-PLAN.md#outstanding-qualification-blocker)

### METAL-FIX — pending texture upload ordering

One renderer could remove an update from the shared pending list before submitting its command buffer. A second renderer could then submit first and sample the previous texture content. The Metal backend submits pending blits on the shared queue before releasing the pending-list lock. The empty list returns before Metal allocation, and failed setup leaves pending bytes available. The renderer does not wait for GPU completion under that lock.

`metal_texture_upload_precedes_other_renderer_readback` holds the other renderer's frame unsubmitted and checks exact pixels. `metal_texture_upload_setup_failure_preserves_pending_data` verifies that a setup error keeps the queued upload's identity, region, stride and bytes. [Historical failure record](KNOWN-FAILURES.md?plain=1#L390) · [Qualification sequence](../IMPLEMENTATION-PLAN.md#metal-fix-and-ci-r2-qualification)

The no-upload performance result is **INCONCLUSIVE** due to host noise. The measurement is **DEFERRED (owed)** as a release blocker in the existing performance-qualification phase. [METAL-FIX disposition](../IMPLEMENTATION-PLAN.md#metal-fix-and-ci-r2-qualification)

## PATCH-CLOSURE-3 — macOS RTL and ordered dispositions

macOS Source selects `tab_stops::tests::rtl_glyphs_move_with_expanded_tab_stops` through `scripts/check.sh:36`. The shared fixture includes the owned implementation at `crates/rustui/tests/gpui_bidi_cluster_controls.rs:1–4`. Ordered work verified paths 19, 22 and 25 and integrated path 20. Paths 29 and 32 share the verified owned behavior of paths 22 and 25. Path 43 verifies lazy standalone presentation-order registration. Paths 21, 23, 24 and 26 and their identical copies at 28, 30, 31 and 33 are owed in R-UNIFY. Paths 17, 18, 27, 34–42 and 44–61 remain for PC-4 in frozen order.

| Order | Path under `patches/approved/` | Canonical SHA-256 | Class | Evidence | Test | R-UNIFY-AFFECTED |
| --- | --- | --- | --- | --- | --- | --- |
| 17 | `fast/gpui-macos-popup-defer-frame-v1-fast.patch` | `88da1a806bfd492bd86dee7ea3f41d21c8c7b38844667201b51ba90602b4c3b5` | **OUTSTANDING** | Owned port L-0080 changes the parent lookup and keeps the async AppKit call outside the state lock with the closed guard (`crates/rustui-gpui-fast-macos/src/window.rs:1979–1983,2002–2036,4114–4119`). Native re-entry and close-before-dispatch proof is owed. | Existing `crates/rustui/src/runtime/window.rs:566,601` tests use the mock platform. Historical replay verifies patch bytes. | no |
| 18 | `kit09/gpui-macos-focused-element-forwarder-v1-kit08.patch` | `3bbdcd1d154d87b724512a2d98ca46aabb24ad2f87bbdf54c92c7e521a6b5ca1` | **VENDOR-ONLY-POSTIMAGE** | Both selector forwarding registrations survive at `vendor/gpui-pre-macos-0.3.12/src/window.rs:107,109`. Owned Fast initializes a content-view adapter (`crates/rustui-gpui-fast-macos/src/window.rs:109–110,3099–3115`). Native window and panel focus parity is owed. | The real [focused-element assertion](../../../scripts/native-release/focused-element.swift#L47) has an [inherited failure](KNOWN-FAILURES.md?plain=1#L439) in both window and panel modes. | no |
| 19 | `kit09/gpui-macos-map-or-default-v1-kit09.patch` | `6e8067c1d6adb67e16000515634db777742cc8ef3f8e97d0e1351a69102def5f` | **OWNED-REPLACEMENT** | The compatibility patch substitutes default mapping syntax. The owned visible rectangle, content size and display rectangle branches keep the same selected value and missing-value default at `crates/rustui-gpui-fast-macos/src/window.rs:937,998,1535`. `Option::map_or_default` is stable at the workspace Rust 1.98 minimum. | [Standard library Some/None doctest](https://doc.rust-lang.org/1.100.1/std/option/enum.Option.html#method.map_or_default) and the pinned differential proof `window_geometry_option_matches_historical_fallback` under `target/patch-closure-3/`. The proof covers the Option mappings. Native geometry is unchanged. | no |
| 20 | `kit09/gpui-pre-test-a11y-activation-v1.patch` | `a1643d255d20ce71b97b86ee8454a500dda83106af0e249dfd7a97589a77b835` | **INTEGRATED** (opt-in variant) | `add_window_with_accessibility` sets the test activation flag before the first draw (`crates/rustui-gpui-fast/src/app/test_context.rs:333–343`, `app.rs:1712–1721`). Owner note: “default intentionally unchanged; pre-activation coverage preserved; owner decision 11 Dec”. The historical sheet proof relied on ordinary `add_window` (`scripts/kit08_family_proofs/tests/sheet_accessibility.rs:12–29`). Its owned equivalent already opts in through `add_window_view` (`crates/rustui/tests/native_release_controls.rs:64–78`). No owned caller relied on default activation. | `test_window_accessibility_opt_in` (`crates/rustui/tests/native_release_controls.rs:4–19`) checks the first frame of both variants. `turning_accessibility_on_builds_every_view` (`crates/rustui-gpui-fast/src/fast/tests/a11y.rs:286–309`) retains its pre-activation assertions. | no |
| 21 | `fast/gpui-calendar-multi-month-heading-v1-kit08.patch` | `3e980c7114a194b172e8e6e39b6b41ab9d6dfca21fd6f8df77c8b9dc5d9b696d` | **OUTSTANDING** | [TRANSFERRED for R-LATEST-V](../IMPLEMENTATION-PLAN.md#r-unify-transfer-checklist) · OPEN. Adil assigned the layout to the [native RustUI Calendar in R-UNIFY](../IMPLEMENTATION-PLAN.md#r-unify-native-calendar-layout) on 11 December 2026. The owned Kit Calendar still lays out buttons in the header flow and sizes headings by content (`crates/rustui-gpui-base/src/calendar.rs:922–952,988–1043`). | `calendar_mirrors_week_month_and_year_positions` (`crates/rustui/src/components/input/date_picker.rs:927–1016`) checks cell order. R-UNIFY owes a passing native geometry test for navigation outside the header flow and equal-width headings, plus light and dark side-by-side screenshots for owner approval. [Tracked failure](../../../crates/rustui/tests/native_release_controls/calendar_date_picker.rs#L540-L553). | yes |
| 22 | `fast/gpui-component-calendar-fr-ar-v1-kit09.patch` | `07d62cdb69cc4dcb596599a88e32939a66332e36ed646ff637a60562e698f75c` | **OWNED-REPLACEMENT** | All 38 intended French and Arabic calendar values are present at `crates/rustui-gpui-component/locales/ui.yml:19–221`. Adil approved a hunk-level **EXCLUDED** disposition for the defective December assignments to 101 unrelated keys (`patches/approved/fast/gpui-component-calendar-fr-ar-v1-kit09.patch:136–842`, 11 December 2026). The intended behavior is retained. | `calendar_catalog_has_french_and_arabic_months_and_weekdays` and `unrelated_calendar_patch_keys_keep_their_own_labels` (`crates/rustui/tests/native_release_controls/calendar_date_picker.rs:302,369`). | yes |
| 23 | `fast/gpui-component-date-picker-rtl-alignment-v1-kit08.patch` | `82203bf6a9aa59ba6231b108d61707af42f0d73727f309d1566286b738c7e5ac` | **OUTSTANDING** | [TRANSFERRED for R-LATEST-V](../IMPLEMENTATION-PLAN.md#r-unify-transfer-checklist) · OPEN. Kit picks `Align::End` for the RTL override (`crates/rustui-gpui-component/src/time/date_picker.rs:824–826,1030–1034`). The shared positioner already mirrors `End` to physical left for global RTL (`crates/rustui-gpui-base/src/positioner.rs:50–57,467–478`). The shared behavior is correct, as asserted by `rtl_aligns_start_with_the_right_edge_of_the_trigger` (`positioner.rs:607–628`). Adil assigned the Kit-specific defect to the [native RustUI Date Picker in R-UNIFY](../IMPLEMENTATION-PLAN.md#r-unify-native-date-picker-popup-alignment) on 11 December 2026. | `date_picker_popup_tracks_the_trigger_leading_edge` in `target/patch-closure-3/path-23-reproducer.diff` passed both picker directions in a globally LTR test window. With global RTL and the picker set RTL, widening the trigger by 80 px moved the popup by 0 px. Raw failure is in `target/patch-closure-3/path-23-geometry.log`. [Tracked failure](../../../crates/rustui/tests/native_release_controls/calendar_date_picker.rs#L452-L456). | yes |
| 24 | `fast/gpui-component-select-popup-rtl-v1-kit08.patch` | `e85c5514e331d07da6454af9c60aac8e4523a447849050f83df43001c583762e` | **OUTSTANDING** | [TRANSFERRED for R-LATEST-V](../IMPLEMENTATION-PLAN.md#r-unify-transfer-checklist) · OPEN. The owned Select resolves its direction and sets the outer popup alignment, but its List update passes only searchability, size and highlighting (`crates/rustui-gpui-component/src/select.rs:643–655,783–787`). The search field uses app-wide direction (`src/list/list.rs:799–808`, `src/input/input.rs:686–699`). The option adapter and row lack the picker-relative right alignment (`src/searchable_list/adapter.rs:127–155`, `src/searchable_list/item.rs:128–151`). | `select_popup_alignment_follows_trigger_direction_at_either_width` (`crates/rustui/tests/native_release_controls/select_rtl.rs:36–80`) verifies only the outer popup. The focused `searchable_select_propagates_the_control_direction` reproducer captures the search icon and option content staying on the left in both directions (`target/patch-closure-3/path-24-reproducer.diff`, `path-24-geometry.log`). The [native Select requirement](../IMPLEMENTATION-PLAN.md#r-unify-native-select-direction-propagation) retains this failure. Adil, 11 December 2026. [Tracked failure](../../../crates/rustui/tests/native_release_controls/select_rtl.rs#L308-L317). | yes |
| 25 | `fast/gpui-component-select-rtl-alignment-v2-kit08.patch` | `3577af6ee95698d1616d1337eddcdfdce486c97d53c6b1b46e3e7dc527ecdb4f` | **OWNED-REPLACEMENT** | Owned Select reverses the trigger row and aligns the selected title (`crates/rustui-gpui-component/src/select.rs:694–721`). | `select_trigger_mirrors_title_alignment_and_caret_position` (`crates/rustui/tests/native_release_controls/select_rtl.rs:137`) samples the real selected title’s inherited text alignment and its horizontal bounds with the default caret in LTR and RTL. | yes |
| 26 | `fast/gpui-component-select-rtl-alignment-v3-kit08.patch` | `1f698104d9fdd2afb632543ad516f207b03ec2dc85f45a37831b0bfb1b63c8ea` | **OUTSTANDING** | [TRANSFERRED for R-LATEST-V](../IMPLEMENTATION-PLAN.md#r-unify-transfer-checklist) · OPEN. The per-control direction resolved in owned Select never reaches the list or its option renderer (`crates/rustui-gpui-component/src/select.rs:643–655,763–776`). Carry the behavior into the [native RustUI Select](../IMPLEMENTATION-PLAN.md#r-unify-native-select-direction-propagation) under Adil’s 11 December standing rule. | `searchable_select_propagates_the_control_direction` fails on the search field and option row for a picker-local RTL override (`target/patch-closure-3/path-24-geometry.log`). [Tracked failure](../../../crates/rustui/tests/native_release_controls/select_rtl.rs#L308-L317). | yes |
| 27 | `fast/gpui-component-select-rtl-auto-width-v6-kit08.patch` | `9475c66be8b02732e77def0ba05da54086b8f426aa7f95404f62b136b84d8353` | **OUTSTANDING** | The owned cache keys on titles, font and size (`crates/rustui-gpui-component/src/select.rs:575–642`). Cache reuse remains unverified. The focused draft is outside Git. The standalone lock selects an unvendored Jiff version. The crate is excluded from the root workspace, and the isolated membership probe needs unvendored Syntect. | `automatic_menu_width_fits_long_options_and_respects_explicit_width` (`crates/rustui/src/components/input/picker.rs:452`) and `select_popup_alignment_follows_trigger_direction_at_either_width` (`crates/rustui/tests/native_release_controls/select_rtl.rs:36`) cover visible sizing. The cache sentinel probe did not reach execution. Setup logs are under `target/patch-closure-3/path-27-*.log`. | yes |
| 28 | `kit09/gpui-calendar-multi-month-heading-v1-kit08.patch` | `3e980c7114a194b172e8e6e39b6b41ab9d6dfca21fd6f8df77c8b9dc5d9b696d` | **OUTSTANDING** | [TRANSFERRED for R-LATEST-V](../IMPLEMENTATION-PLAN.md#r-unify-transfer-checklist) · OPEN. Identical to path 21. This historical copy is pinned in `patches/approved/kit09/kit09-stack.json:619–625`. Carry the layout into the [native Calendar](../IMPLEMENTATION-PLAN.md#r-unify-native-calendar-layout). | Use path 21’s geometry and light/dark screenshot criteria. [Tracked failure](../../../crates/rustui/tests/native_release_controls/calendar_date_picker.rs#L540-L553). | yes |
| 29 | `kit09/gpui-component-calendar-fr-ar-v1-kit09.patch` | `07d62cdb69cc4dcb596599a88e32939a66332e36ed646ff637a60562e698f75c` | **OWNED-REPLACEMENT** | Identical to path 22. The separate history entry is `patches/approved/kit09/kit09-stack.json:629–635`. The owner-approved hunk-level exclusion applies to the same 101 unrelated keys. | The same owned catalog and focused translation guard cited in path 22. | yes |
| 30 | `kit09/gpui-component-date-picker-rtl-alignment-v1-kit08.patch` | `82203bf6a9aa59ba6231b108d61707af42f0d73727f309d1566286b738c7e5ac` | **OUTSTANDING** | [TRANSFERRED for R-LATEST-V](../IMPLEMENTATION-PLAN.md#r-unify-transfer-checklist) · OPEN. Identical to path 23. The separate history entry is `patches/approved/kit09/kit09-stack.json:663–669`. Carry the alignment into the [native Date Picker](../IMPLEMENTATION-PLAN.md#r-unify-native-date-picker-popup-alignment). | Path 23’s two-width reproducer records the global RTL failure. [Tracked failure](../../../crates/rustui/tests/native_release_controls/calendar_date_picker.rs#L452-L456). | yes |
| 31 | `kit09/gpui-component-select-popup-rtl-v1-kit08.patch` | `e85c5514e331d07da6454af9c60aac8e4523a447849050f83df43001c583762e` | **OUTSTANDING** | [TRANSFERRED for R-LATEST-V](../IMPLEMENTATION-PLAN.md#r-unify-transfer-checklist) · OPEN. Identical to path 24. The separate history entry is `patches/approved/kit09/kit09-stack.json:371–379`. The [native Select requirement](../IMPLEMENTATION-PLAN.md#r-unify-native-select-direction-propagation) carries the behavior. | Path 24’s search-prefix and option-row reproducer. [Tracked failure](../../../crates/rustui/tests/native_release_controls/select_rtl.rs#L308-L317). | yes |
| 32 | `kit09/gpui-component-select-rtl-alignment-v2-kit08.patch` | `3577af6ee95698d1616d1337eddcdfdce486c97d53c6b1b46e3e7dc527ecdb4f` | **OWNED-REPLACEMENT** | Identical to path 25. The separate history entry is `patches/approved/kit09/kit09-stack.json:399–405`. The owned Select trigger retains both behaviors at `crates/rustui-gpui-component/src/select.rs:694–721`. | `select_trigger_mirrors_title_alignment_and_caret_position` (`crates/rustui/tests/native_release_controls/select_rtl.rs:137`). | yes |
| 33 | `kit09/gpui-component-select-rtl-alignment-v3-kit08.patch` | `1f698104d9fdd2afb632543ad516f207b03ec2dc85f45a37831b0bfb1b63c8ea` | **OUTSTANDING** | [TRANSFERRED for R-LATEST-V](../IMPLEMENTATION-PLAN.md#r-unify-transfer-checklist) · OPEN. Identical to path 26. The separate history entry is `patches/approved/kit09/kit09-stack.json:409–415`. Carry propagation into the [native Select](../IMPLEMENTATION-PLAN.md#r-unify-native-select-direction-propagation). | Path 24’s reproducer, which also covers path 26’s missing direction propagation. [Tracked failure](../../../crates/rustui/tests/native_release_controls/select_rtl.rs#L308-L317). | yes |
| 34 | `kit09/gpui-component-select-rtl-auto-width-v6-kit08.patch` | `9475c66be8b02732e77def0ba05da54086b8f426aa7f95404f62b136b84d8353` | **OUTSTANDING** | Identical to path 27. The separate history entry is `patches/approved/kit09/kit09-stack.json:429–435`. The owned cache-hit assertion is still owed. | Existing width and outer alignment tests cited in path 27. The cache probe was blocked before execution. | yes |
| 35 | `fast/gpui-frame-phases-v1-fast.patch` | `6005682c37c45be7b4082d4c0b756d9b2d2f2ead897cd9ee3fa921bd4b889845` | **OUTSTANDING** | Owned `LayoutStats` records build, prepaint and paint durations (`crates/rustui-gpui-fast/src/fast/stats.rs:95–144`). The legacy setup/layout event identities and recorder format are still unverified. A per-frame port needs paired performance qualification. | `test_disabled_is_silent_and_enabled_records_draws_and_present_gaps` (`scripts/tests/test_f0_frame_recorder.py:13`) verifies the historical recorder. A live phase-event assertion is owed. | no |
| 36 | `fast/gpui-frame-recorder-v1-fast.patch` | `16c8cc141f7d7cc03312a55a0530fd7471589b4e65d4a98db40aa46a258ea0bd` | **OUTSTANDING** | The legacy recorder emitted draw and present-gap records from the historical Fast window (`vendor/gpui-fast-0.1.14/src/window.rs:1370–1377,3962,4089,4130,4223,4266,4293,5822`). The owned stats path (`crates/rustui-gpui-fast/src/fast/stats.rs:95–144`) has a different contract. Keep the format and opt-in verification owed. | `test_buffered_record_bytes_match_original_and_flush_on_process_exit` (`scripts/tests/test_f0_frame_recorder.py:54`) asserts the historical byte and flush contract. | no |
| 37 | `v060-fast/gpui-fast-g-r2d-view-provenance-v1-fast.patch` | `80af00ca19ce1d0e32dce47152d513629a61b7c25a7866312e7c831a6ab6991e` | **OUTSTANDING** | Owned sizing capture traverses scene slots and recurses into rounded clip groups (`crates/rustui-gpui-fast-apple/src/fast/damage/view_sizes.rs:6–49`). Its gate and recursive totals still need direct assertions. | `known_whole_frames_do_not_hash_and_clip_replay_reuses_signatures` (`crates/rustui-gpui-fast-apple/src/fast/damage/frame/proof.rs:806`) covers replay signatures, leaving the sizing capture unverified. | no |
| 38 | `v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch` | `254d9f0cfde35db01cfd61384674013ddbe83973cfcddd7e239fa59d2dcc3b41` | **OUTSTANDING** | Owned editor damage retains pixel and ring-loss telemetry. The separate lost-frame recorder event in `patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch:377–465` lacks an owned equivalence or approved retirement. | The editor oracle checks five operations (`scripts/test_g_r2e_editor_oracle.py:52–62`). `crates/rustui-gpui-fast-apple/src/fast/damage/ring.rs:72–79` covers ring loss. The recorder event assertion remains owed. | no |
| 39 | `v060-fast/gpui-fast-g5-closeout-v1-fast.patch` | `87215f10a0d0d3c5218dbef1287e68808f105de60ce4171b800c74f4d1ecb26a` | **OUTSTANDING** | The fullscreen/transition display-sync policy exists in the historical adapter (`vendor/gpui-fast-macos-0.1.14/src/fast/display_sync.rs:4–23`). The owned Metal callback reads the layer’s display-sync state (`crates/rustui-gpui-fast-apple/src/fast/present_order.rs:102–110`). Restoring the distinct native policy needs paired measurements. | `test_exact_pool_and_scope_tests_and_default_off` (`scripts/tests/test_g5_candidate.py:15`) covers scheduling switches and scope. Live fullscreen and transition-policy assertions are owed. | no |
| 40 | `v060-fast/gpui-fast-input-scoped-demand-v1-fast.patch` | `96da401fe2eb435b19ada8ac6a4786cfb66fa13b646a65653b6377b4b462e7f9` | **OUTSTANDING** | Owned input-scoped admission and fallback are present (`crates/rustui-gpui-fast/src/fast/immediate_present.rs:143–179,489–498`, `crates/rustui-gpui-fast-macos/src/window.rs:4206–4224`). Native frame ownership through both branches remains unverified. | `test_exact_pool_and_scope_tests_and_default_off` (`scripts/tests/test_g5_candidate.py:15`) tests scope and opt-in. A native callback assertion is owed. | no |
| 41 | `v060-fast/gpui-fast-p2-refresh-slot-v1-fast.patch` | `6c2f8bb9fd749896143786e4f7228f8af0bb7e8bfece93661957fe3c8b81416c` | **OUTSTANDING** | Owned callbacks observe a presented timestamp and carry a generation (`crates/rustui-gpui-fast-apple/src/fast/present_order.rs:102–110`, `crates/rustui-gpui-fast/src/fast/change_present.rs:132–183`). Both native timestamp producers still need a combined assertion. | `refresh_slots_consume_the_latest_input_once_across_boundaries` (`crates/rustui-gpui-fast/src/fast/change_present.rs:322`) covers state transitions and input coalescing. | no |
| 42 | `v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch` | `8b0794f2f03dbc7e447fe5cb147d33b99f10f02d25baabc03a3c236c430ff0ec` | **OUTSTANDING** | Owned prebuild admission retains independent overlay and dirty-state checks (`crates/rustui-gpui-fast-macos/src/fast/composition.rs:733–739`, `crates/rustui-gpui-fast/src/fast/change_present.rs:220–244`). The old frame-cause and build-deferred diagnostics need an owned mapping. | `prebuild_admission_preserves_independent_overlay_and_pending_dirty` (`crates/rustui-gpui-fast/src/fast/change_present.rs:375`) and the actual admission check (`scripts/tests/test_g5_draw_first.py:44–53`) cover readiness only. | no |
| 43 | `v060-fast/gpui-fast-standalone-present-order-v1-fast.patch` | `29b50853dc558bdd89df7e8d9a64d561fb4bfd93f26fd471fbb6bc22b04feb3f` | **OWNED-REPLACEMENT** | The owned renderer allocates the presentation registry lazily on the window or waker path (`crates/rustui-gpui-fast-apple/src/fast/present_order.rs:19–43,62–75`). Standalone rendering keeps it unregistered. | `standalone_metal_renderer_defers_presentation_order_registration` (`crates/rustui/tests/rendering_parity.rs:502`) renders in an isolated process with immediate presentation enabled. It checks before and after rendering, then verifies explicit waker registration as a positive control (`crates/rustui-gpui-fast-apple/src/metal_renderer.rs:1882`). | no |

The scoped crosswalk `target/patch-closure-3/prior-reconciliation-pc3.csv` records 29 related prior rows. 21 remain ambiguous because historical dispatchers share stacks and fixture targets. Eight cite distinct older operations or artifacts. The frozen D5 result stays failed.

## PATCH-CLOSURE-4 — serial checkpoint

PC-4 dispositions follow the 30-path queue frozen after PC-3. Five paths have verified owned behavior, including the two copies of one Select cache group. The 25 unresolved paths continue in the same order in PC-5. Paths 21, 23, 24, 26, 28, 30, 31 and 33 remain separately owed in R-UNIFY.

The scoped prior-row crosswalk is `target/patch-closure-4/prior-reconciliation-pc4.csv`. It records 241 links across 31 D5 prior rows, with snapshot citations and ambiguity reasons. It preserves the frozen D5 failure and residual. The one matching fixture mutation writes an isolated Cargo manifest.

| Order | Approved path | Canonical SHA-256 | Class | Evidence | Test or owed proof | Platforms | R-UNIFY-AFFECTED | D5 prior rows |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 17 | `patches/approved/fast/gpui-macos-popup-defer-frame-v1-fast.patch` | `88da1a806bfd492bd86dee7ea3f41d21c8c7b38844667201b51ba90602b4c3b5` | **OUTSTANDING** | Owned AppKit dispatch snapshots the frame before using the guarded foreground callback. The native resize delegate can re-enter the state lock (`crates/rustui-gpui-fast-macos/src/window.rs:1979–2036,3854–3857,4114–4119`). | All focused RustUI window tests passed. Anchor movement, parent resize and reopening exercise the mock platform (`crates/rustui/src/runtime/window.rs:534,573,1077`). Real re-entry and close-before-dispatch remain owed. | macOS AppKit popup lifetime | no | 16, 21, 112, 177, 179, 241, 243 |
| 18 | `patches/approved/kit09/gpui-macos-focused-element-forwarder-v1-kit08.patch` | `3bbdcd1d154d87b724512a2d98ca46aabb24ad2f87bbdf54c92c7e521a6b5ca1` | **INTEGRATED** | Owned Fast registers AccessKit’s focused-element forwarder immediately after creating `GPUIWindow` and `GPUIPanel` (`crates/rustui-gpui-fast-macos/src/window.rs:109–114`). This ports the two historical registrations in `vendor/gpui-pre-macos-0.3.12/src/window.rs:107,109`. | The pinned native `scripts/native-release/focused-element.swift:18–65` probe failed on G4 with `AXWindow` for both classes. With the port, both return `AXTextField` named `RustUI release focus`. See `target/patch-closure-4/path-18-before.log` and `path-18-after.log`. | macOS AppKit accessibility | no | 15, 18, 20, 145, 182, 183, 186, 188, 191, 209 |
| 27 | `patches/approved/fast/gpui-component-select-rtl-auto-width-v6-kit08.patch` | `9475c66be8b02732e77def0ba05da54086b8f426aa7f95404f62b136b84d8353` | **OWNED-REPLACEMENT** | Select keys its owned width cache on titles, font and size and separates the hit and re-shaping arms (`crates/rustui-gpui-component/src/select.rs:575–642`). | One detached G4 fixture ran `select_rtl::pc4_auto_width_cache_hit` under the pinned lock. Hits/misses: open (0,1), unchanged redraw (1,1), changed title (1,2). See `target/patch-closure-4/cache-hit.log` and `cache-hit-fixture.diff`. | macOS/Linux/Windows shared Select rendering. Probe on macOS. | yes | 15, 16, 145, 157, 179 |
| 34 | `patches/approved/kit09/gpui-component-select-rtl-auto-width-v6-kit08.patch` | `9475c66be8b02732e77def0ba05da54086b8f426aa7f95404f62b136b84d8353` | **OWNED-REPLACEMENT** | Same checked SHA-256 group as path 27. Separate Kit history entry (`patches/approved/kit09/kit09-stack.json:429–435`). | Uses path 27’s single locked cache-branch proof. No second probe. | macOS/Linux/Windows shared Select rendering. Probe on macOS. | yes | 15, 16, 145, 157, 179 |
| 35 | `patches/approved/fast/gpui-frame-phases-v1-fast.patch` | `6005682c37c45be7b4082d4c0b756d9b2d2f2ead897cd9ee3fa921bd4b889845` | **OUTSTANDING** | Owned Fast measures build, prepaint and paint (`crates/rustui-gpui-fast/src/fast/stats.rs:95–144`, `window.rs:4393–4461`). The older setup/layout event names and records still need an owned observer proof (`scripts/perf/p2_profile.py:246–250`). | Historical recorder assertions in `scripts/tests/test_f0_frame_recorder.py:13–49`. Live phase-event assertion and paired timing for any per-frame port remain owed. | macOS/Linux/Windows shared frame observer and hot path | no | 16, 17, 21, 112, 177, 178, 179, 180, 241, 243, 279 |
| 36 | `patches/approved/fast/gpui-frame-recorder-v1-fast.patch` | `16c8cc141f7d7cc03312a55a0530fd7471589b4e65d4a98db40aa46a258ea0bd` | **OUTSTANDING** | Tagged Fast’s draw/present recorder has a different contract from the owned Metal damage ring (`crates/rustui-gpui-fast-apple/src/fast/damage/log.rs:23–34`, `ring.rs:23–62`). The relative runner still expects original draw/present events (`scripts/perf/run_relative.py:112–123`). | The historical byte and flush assertion is `scripts/tests/test_f0_frame_recorder.py:54–87`. The actual owned draw/present record remains owed. | macOS/Linux/Windows shared window recorder. Replacement evidence currently Metal-only. | no | 16, 17, 21, 112, 177, 178, 179, 180, 241, 243, 279 |
| 37 | `patches/approved/v060-fast/gpui-fast-g-r2d-view-provenance-v1-fast.patch` | `80af00ca19ce1d0e32dce47152d513629a61b7c25a7866312e7c831a6ab6991e` | **OWNED-REPLACEMENT** | Owned Fast retains view provenance (`crates/rustui-gpui-fast/src/fast/damage/replay.rs:198,373`). The Metal sampler checks the capture flag and recursively counts nested views (`crates/rustui-gpui-fast-apple/src/fast/damage/view_sizes.rs:6–49`). | `view_size_sampling_counts_nested_primitives_only_when_enabled` (`crates/rustui/tests/rendering_parity.rs:1108`) checks disabled silence and the enabled record `RUSTUI_G_R2_VIEW_SIZE 0 4` for a nested scene. `deferred_layer_replay_preserves_each_painted_quads_owner_and_revision` at line 558 confirms distinct owners. | macOS Metal sampler. Scene provenance is shared by macOS/Linux/Windows. | no | 16, 17, 21, 178, 179, 180, 237, 241, 279 |
| 38 | `patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch` | `254d9f0cfde35db01cfd61384674013ddbe83973cfcddd7e239fa59d2dcc3b41` | **OUTSTANDING** | The Metal ring emits `RUSTUI_G_R2_LOG_LOST` (`crates/rustui-gpui-fast-apple/src/fast/damage/ring.rs:30–36`). The separate `RUSTUI_FRAME_LOG_LOST` contract from the tagged patch is still distinct (`scripts/run_g_r2.py:48–54`). | Five editor operations are exercised in `scripts/test_g_r2e_editor_oracle.py:52–62`. Ring capacity has a focused proof at `ring.rs:72–79`. The separate frame-loss record remains owed. | macOS/Linux/Windows shared scene provenance. Metal observer runs on macOS. | no | 16, 17, 21, 178, 179, 180, 218, 237, 241, 279 |
| 39 | `patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch` | `87215f10a0d0d3c5218dbef1287e68808f105de60ce4171b800c74f4d1ecb26a` | **OUTSTANDING** | The vendor adapter retains the windowed and fullscreen display-sync policy (`vendor/gpui-fast-macos-0.1.14/src/fast/display_sync.rs:4–23`). The owned callback observes layer sync (`crates/rustui-gpui-fast-apple/src/fast/present_order.rs:102–110`). | `scripts/tests/test_g5_candidate.py:15–51` covers scheduling toggles. `scripts/g_fs1_fullscreen.py:90–96` pins sync on. The live opt-out/transition proof remains owed. | macOS display sync. Shared scheduling flags compile on Linux/Windows. | no | 16, 17, 21, 178, 179, 180, 237, 241, 279 |
| 40 | `patches/approved/v060-fast/gpui-fast-input-scoped-demand-v1-fast.patch` | `96da401fe2eb435b19ada8ac6a4786cfb66fa13b646a65653b6377b4b462e7f9` | **OUTSTANDING** | Owned Fast scopes input and allows fallback (`crates/rustui-gpui-fast/src/fast/immediate_present.rs:143–179,489–498`). The AppKit link checks ownership before the ordinary request (`crates/rustui-gpui-fast-macos/src/window.rs:4206–4231`). | `scripts/run_g5_f1.py:39–44,81–115` checks the visible result. The actual native callback needs a held-owner assertion and an outside-scope fallback assertion. | macOS AppKit ownership. Shared Fast admission affects Linux/Windows. | no | 16, 17, 178, 179, 180, 279 |
| 41 | `patches/approved/v060-fast/gpui-fast-p2-refresh-slot-v1-fast.patch` | `6c2f8bb9fd749896143786e4f7228f8af0bb7e8bfece93661957fe3c8b81416c` | **OUTSTANDING** | Owned Metal supplies the presented timestamp and generation (`crates/rustui-gpui-fast-apple/src/fast/present_order.rs:102–110`, `crates/rustui-gpui-fast/src/fast/change_present.rs:142–183`). AppKit dispatches two native link paths (`crates/rustui-gpui-fast-macos/src/window.rs:4235–4279`). | `refresh_slots_consume_the_latest_input_once_across_boundaries` covers synthetic input and generation changes. Both live timestamp producer assertions remain owed. | macOS native timestamp production. Shared slot state compiles on Linux/Windows. | no | 16, 17, 178, 179, 180, 279 |
| 42 | `patches/approved/v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch` | `8b0794f2f03dbc7e447fe5cb147d33b99f10f02d25baabc03a3c236c430ff0ec` | **OUTSTANDING** | Owned prebuild preserves independent overlays and pending dirty state (`crates/rustui-gpui-fast-macos/src/fast/composition.rs:733–739`, `crates/rustui-gpui-fast/src/fast/change_present.rs:220–244`). The tagged observer separation removed the frame-cause and build-deferred diagnostics. | `prebuild_admission_preserves_independent_overlay_and_pending_dirty` and `scripts/tests/test_g5_draw_first.py:44–53` cover admission. The diagnostic disposition remains owed. | macOS prebuild composition. Shared admission affects Linux/Windows. | no | 16, 17, 178, 179, 180, 279 |
| 44 | `patches/approved/v060-fast/gpui-kit-draw-first-oracles-v1-kit09.patch` | `3975c2802fbf17e3a91f102fdd4eaa9667f024b5b1ee24747a976ca0d3d3ec44` | **OUTSTANDING** | The tagged observer separation removed `g53_list_paint_offset` (`patches/approved/v060-fast/release-fast-observer-separation.patch:36–46`). Owned UniformList still paints row content (`crates/rustui-gpui-fast/src/elements/uniform_list.rs:589–624`). | `scripts/tests/test_p23_metal.py:12–41` injects the marker in parser input. Rendering parity checks the pixels. Direct live frame-accounting evidence remains owed. | macOS/Linux/Windows shared list paint. Native frame accounting is Metal-only. | no | 16, 17, 178, 179, 180, 279 |
| 45 | `patches/approved/v060-fast/release-fast-observer-separation.patch` | `c7baa20a6f6643060b03531f5089c87933ce5986c4b033ead236cdef542cb919` | **OUTSTANDING** | The tagged separation changes Fast, Apple and macOS observer paths. The live release-trace and paired observer-overhead requirements remain open (`docs/stage-r/latest/RENDERING.md:160`). | Tagged Source replay verifies byte history. The owner-approved paired observer proof on the live build remains owed. | macOS Metal and native links. Shared Fast observer code can affect Linux/Windows. | no | 16, 17, 178, 179, 180, 279 |
| 46 | `patches/approved/v060-fast/release-fast-remove-unused-trace-hooks.patch` | `b2206d60f4dc64d81f5ecc29136e422450ebdd9c871cf2ca1076db195e255c93` | **OWNED-REPLACEMENT** | Owned Fast omits the extra list offset read and discarded cadence branch (`crates/rustui-gpui-fast/src/elements/uniform_list.rs:590–610`, `fast/change_present.rs:248–257`). The owned AppKit link omits the unused NativeTick storage and dispatch. The Metal planner records diagnostic witnesses with the two-argument path (`crates/rustui-gpui-fast-apple/src/fast/damage/plan.rs:1091–1095`). | `stage_g_damage_planner_classifies_scene_changes` (`crates/rustui/tests/rendering_parity.rs:343`) exercises the retained diagnostic witnesses (`crates/rustui-gpui-fast-apple/src/fast/damage/plan.rs:1446–1474`). Release observer overhead qualification remains owed. | macOS display link and Metal diagnosis. Shared Fast paths affect Linux/Windows. | no | 16, 17, 178, 179, 180, 279 |
| 47 | `patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch` | `f468ff79aface410b9bd5516d556031eb2a54b2ea56a11fe65135a996315e117` | **OUTSTANDING** | Owned Base exposes scoped prepaint controls (`crates/rustui-gpui-base/src/input/base/prepaint_reuse.rs:9–15`, `src/input/mod.rs:149–155`). The live scoped injection index (`crates/rustui-gpui-component/src/highlighter/rust_injection_ranges.rs:125–146`) differs from the historical Rust-empty shortcut and trace-trim contract. | `crates/rustui-gpui-component/src/highlighter/rust_empty_tests.rs:86,108,196,225` covers scoped negative-result reuse. The older trim and shortcut proof remains owed. | macOS/Linux/Windows shared editor and highlighter | no | 15, 16, 17, 143, 144, 145, 146, 147, 178, 179, 180, 279 |
| 48 | `patches/approved/v060-kit/gpui-fast-input-scoped-demand-v1-fast.patch` | `f05e5f3743660e334f6f091b4917271fd385266dad69b03d1742b48245606800` | **VENDOR-ONLY-POSTIMAGE** | The composed vendor image retains blink wake cause 9 (`vendor/gpui-base-0.9.1/src/input/base/state.rs:980–984`). Owned blink directly notifies at `crates/rustui-gpui-base/src/input/base/state.rs:1028`, taking generic cause 5 in owned Fast. This SHA-256 differs from path 40. | The source dispatch path and historical byte proof identify the gap. Direct owned macOS blink attribution is still owed. | macOS native wake tracing. Shared Base input compiles on Linux/Windows. | no | 15, 16, 17, 143, 144, 145, 146, 147, 178, 179, 180, 279 |
| 49 | `patches/approved/v060-kit/gpui-fast-native-scheduler-v1-fast.patch` | `026cb3f9c3723860a365d7153719edd7eecf3ba1e86e3810653828477e5cb4ad` | **OUTSTANDING** | Owned fold publication scopes wake cause 4 (`crates/rustui-gpui-component/src/highlighter/input_adapter.rs:213–218`). | Existing output parity in `input_adapter.rs:745–808` does not observe scheduler attribution. A tracked-editor native assertion remains owed. | macOS native wake tracing. Shared Component highlighter compiles on Linux/Windows. | no | 15, 16, 17, 143, 144, 145, 146, 147, 178, 179, 180, 279 |
| 50 | `patches/approved/v060-kit/release-kit-observer-separation.patch` | `ac2e69b4292fc3bd757db29f71b6337ec1c61c3beb59f6a5b34c53e279dcde8f` | **OUTSTANDING** | Owned Base and Component lack the older ad hoc trace markers. The real scoped cause 4 still participates in publication (`crates/rustui-gpui-component/src/highlighter/input_adapter.rs:192–219`). No removal of that attribution was approved. | Highlighter output parity covers publication results. The complete live observer split and overhead evidence remain owed. | macOS/Linux/Windows shared input and editor. Native wake attribution is macOS-specific. | no | 15, 16, 17, 143, 144, 145, 146, 147, 178, 179, 180, 279 |
| 51 | `patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch` | `735cecf4196f2349d06fbcf4c6e51161a5a000b22bb449fb42e6a879c047a804` | **OUTSTANDING** | Owned Fast derives wrapped-row geometry from the platform backend or common reorder fallback (`crates/rustui-gpui-fast/src/text_system/line_layout.rs:1305–1335`). The historical per-backend hunk crosswalk remains incomplete. | `backend_wrapped_rows_use_row_local_bidi_geometry_for_caret_and_hits` and the native row and partition probes cover relevant geometry. | macOS CoreText, Linux Cosmic and Windows DirectWrite with shared layout | no | 16, 17, 21, 112, 127, 177, 179, 241, 243, 279 |
| 52 | `patches/approved/fast/gpui-component-web-syntax-runtime-v1-kit08.patch` | `22ccf3cfd08e213a1308c3a018ed4495eded7a52a968b9789e56c1156ca7d0b7` | **OUTSTANDING** | Owned syntax opens the current registry and diff work uses a generation guard (`crates/rustui-gpui-component/src/highlighter/registry.rs:547`, `src/diff/state.rs:1618–1645`). The historical v2 stack reverses v1’s singleton edit (`patches/approved/kit09/kit09-stack.json:729–753`). | `crates/rustui/tests/native_release_controls/code_editor.rs:733` covers the owned native editor. Full provider parity and the deferred syntax verification remain owed. | macOS/Linux/Windows shared editor syntax and diff | no | 16, 17, 139, 179, 279 |
| 53 | `patches/approved/fast/gpui-component-web-syntax-runtime-v3-kit08.patch` | `01e34f34c754c959753e29b3e7a9db967981219abfaec63b1356e7345f374cae` | **VENDOR-ONLY-POSTIMAGE** | The older clock assignment survives at `vendor/gpui-component-0.9.1/src/input/syntax_context.rs:114`. Owned native timing uses `std::time::Instant` (`crates/rustui-gpui-component/src/input/syntax_context.rs:114–138`). This is its own group, shared only with path 57. | `test_changed_source_matches_fresh_provider` is the owned provider test at `syntax_context.rs:271`. Deferred syntax evidence remains owed. | macOS/Linux/Windows shared native syntax clock | no | 16, 17, 139, 179, 279 |
| 54 | `patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch` | `64654d688c12d7842d7d25e245ae161c2ea3ddf5d91a577c4f1d38cfbbd7e4c3` | **OUTSTANDING** | Owned hit testing uses shared layout clusters plus backend shaping output. The patch’s original auxiliary target wiring remains unverified (`crates/rustui-gpui-base/src/input/base/tab_stops.rs:131–203`, `crates/rustui-gpui-fast/src/text_system/line_layout.rs:326`). | `mixed_direction_single_line_hits_follow_visual_clusters` and `core_text_plain_line_hits_and_caret_follow_visual_rtl_edges` cover native input coordinates. | macOS/Linux/Windows shared input with platform text implementations | no | 15, 18, 126, 145, 146, 186, 209 |
| 55 | `patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch` | `a26c3204a4c83914cbc52e5c977f9428e8699f40bb9e28c2befbf351a7efede9` | **OUTSTANDING** | Shared row fallback and native shaping cover the current runtime (`crates/rustui-gpui-fast/src/platform.rs:1710–1721`, `src/text_system/line_layout.rs:1305–1335`). This has different historical bytes and targets from path 51. | `native_wrapped_rows_use_row_local_caret_geometry` and `native_soft_rows_partition_logical_source_without_splitting_clusters` cover the macOS proof. Full historical mapping remains owed. | macOS/Linux/Windows wrapped row shaping and shared reorder fallback | no | 15, 18, 127, 145, 146, 186, 209 |
| 56 | `patches/approved/kit09/gpui-component-web-syntax-runtime-v1-kit08.patch` | `22ccf3cfd08e213a1308c3a018ed4495eded7a52a968b9789e56c1156ca7d0b7` | **OUTSTANDING** | Byte-identical with path 52. This is the Kit copy at `patches/approved/kit09/kit09-stack.json:729–739`, followed by the reversing layer. | Uses path 52’s native coverage and outstanding provider disposition. | macOS/Linux/Windows shared editor syntax and diff | no | 15, 20, 139, 145, 146, 188, 191, 209 |
| 57 | `patches/approved/kit09/gpui-component-web-syntax-runtime-v3-kit08.patch` | `01e34f34c754c959753e29b3e7a9db967981219abfaec63b1356e7345f374cae` | **VENDOR-ONLY-POSTIMAGE** | Byte-identical with path 53. This separate Kit entry is at `patches/approved/kit09/kit09-stack.json:757–767`. The historical clock survives in the vendor source. | Uses path 53’s evidence and the same owed provider qualification. | macOS/Linux/Windows shared native syntax clock | no | 15, 20, 139, 145, 146, 188, 191, 209 |
| 58 | `patches/approved/kit09/gpui-pre-web-accessible-name-v1.patch` | `0ac05c8261eba61ed14b4301c640cc7bc8c577b22e14c772df0451a99c9ebc00` | **VENDOR-ONLY-POSTIMAGE** | The tagged adapter preserves the accessible-name changes in its two bridge files and the backend hook survives in `vendor/gpui-pre-0.3.12/src/window.rs:1737–1743`. The old adapter is historical. | `crates/rustui/tests/native_release_controls/text_editor.rs:349,877` exercises the owned named editor, leaving historical adapter parity separately owed. | macOS/Linux/Windows share the named-editor API. No active native adapter change from this historical patch. | no | 15, 18, 145, 146, 186, 209 |
| 59 | `patches/approved/v060-fast/gpui-fast-buffered-frame-recorder-v1-fast.patch` | `57ad488326b7885c3d64e735b4a2243164a0897c5307d82316c6e8b27a5f6dec` | **OUTSTANDING** | The old buffered draw/present logger differs from the live journal (`crates/rustui-gpui-fast/src/profiler.rs:1573–1580`, `src/profiler/journal.rs:1053`). | `scripts/tests/test_f0_frame_recorder.py:54–87` verifies the tagged recorder’s bytes and process-exit flush. The live equivalent remains owed. | macOS/Linux/Windows shared Fast profiling and journal | no | 16, 17, 178, 179, 180, 279 |
| 60 | `patches/approved/v060-fast/release-fast-workspace-format.patch` | `a438f132fa203b2fe0e2177ee40771940640190b715e5df1c1838142229c2bcf` | **OUTSTANDING** | The tagged patch relocates two Apple fixtures and adjusts their imports. The owned cfg(test) targets still reference older crate paths (`crates/rustui-gpui-fast-apple/src/fast/layers/tests.rs:30,1011`). | Native rendering parity covers clipping and scrolling using owned runtime code. The relocated Apple unit fixtures still need a self-contained compile proof. | macOS Apple test modules. Shared Fast formatting affects Linux/Windows builds. | no | 16, 17, 178, 179, 180, 279 |
| 61 | `patches/approved/v060-kit/release-kit-workspace-format.patch` | `61945fcdffa858b9f41eeaa62e973122a97b3693c24ffb0544d2283b6f83d860` | **OUTSTANDING** | The formatting patch spans owned and historical Kit and GPUI paths, including old engine targets absent from the current tree (`patches/approved/v060-kit/release-kit-workspace-format.patch:984–1124`). | Current native calendar, Date Picker and Select controls cover behavior. The full historical formatting disposition remains owed. | macOS/Linux/Windows shared Base and Component build and formatting scope | no | 15, 16, 17, 143, 144, 145, 146, 147, 178, 179, 180, 279 |

## PATCH-CLOSURE-5 — serial checkpoint

PC-5 assessed the 25 paths in the frozen PC-4 queue. Paths 17, 40, 41 and 49 have owned replacements verified by locked native probes. The 21 unresolved paths continue in the same order in PC-6. Paths 21, 23, 24, 26, 28, 30, 31 and 33 remain separate R-UNIFY obligations.

PC-5 evidence is under `target/patch-closure-5/`. The established prior-row links in PC-4 are carried forward with their original citations and ambiguity reasons. PATCH-AUDIT-D5 remains **FAIL** with its frozen residual. The four vendor-only findings carry forward. Their individual owned-code results are recorded below.

| Order | Approved path | Canonical SHA-256 | Class | Evidence | Test or owed proof | Platforms | R-UNIFY-AFFECTED | D5 prior rows |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 17 | `patches/approved/fast/gpui-macos-popup-defer-frame-v1-fast.patch` | `88da1a806bfd492bd86dee7ea3f41d21c8c7b38844667201b51ba90602b4c3b5` | **OWNED-REPLACEMENT** | Owned AppKit releases the state lock before scheduling setFrame and checks the native closed flag (`crates/rustui-gpui-fast-macos/src/window.rs:1979–2040,4117–4124`). | The locked fixture forces a resize and shows RETURNED, SETFRAME_BEGIN, native DELEGATE, SETFRAME_END and width 220 in order. Closing a real popup before dispatch shows CLOSED, RETURNED, SKIPPED with no setFrame. `path-17-*.log` and `path-17-fixture.diff`. | macOS AppKit popup lifetime | no | 16, 21, 112, 177, 179, 241, 243 |
| 35 | `patches/approved/fast/gpui-frame-phases-v1-fast.patch` | `6005682c37c45be7b4082d4c0b756d9b2d2f2ead897cd9ee3fa921bd4b889845` | **OUTSTANDING** | Owned `LayoutStats` measures build, prepaint and paint (`crates/rustui-gpui-fast/src/fast/stats.rs:95–144`). The old setup and layout event identities and recorder compatibility remain unverified. | The historical phase test feeds the extracted recorder (`scripts/tests/test_f0_frame_recorder.py:13–49`). An owned event-by-event observer proof remains owed. | macOS/Linux/Windows shared frame observer and hot path | no | 16, 17, 21, 112, 177, 178, 179, 180, 241, 243, 279 |
| 36 | `patches/approved/fast/gpui-frame-recorder-v1-fast.patch` | `16c8cc141f7d7cc03312a55a0530fd7471589b4e65d4a98db40aa46a258ea0bd` | **OUTSTANDING** | Owned Metal logging is a distinct capture path (`crates/rustui-gpui-fast-apple/src/fast/damage/log.rs:23–34`). The relative runner still distinguishes recorder records and loss markers (`scripts/perf/run_relative.py:112–123`). | The historical `test_disabled_is_silent_and_enabled_records_draws_and_present_gaps` exercises the historical recorder. A live opt-in draw/present-gap proof remains owed. | macOS/Linux/Windows shared window recorder. Replacement evidence currently Metal-only. | no | 16, 17, 21, 112, 177, 178, 179, 180, 241, 243, 279 |
| 38 | `patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch` | `254d9f0cfde35db01cfd61384674013ddbe83973cfcddd7e239fa59d2dcc3b41` | **OUTSTANDING** | The owned ring has its own loss marker `RUSTUI_G_R2_LOG_LOST` (`crates/rustui-gpui-fast-apple/src/fast/damage/ring.rs:23–36`). The separate historical frame recorder loss contract remains open. | `owned_metal_ring_reports_loss` compiled the owned ring and verified one lost record. See `path-38-ring.log`. Existing editor oracle covers the pixel cases separately (`scripts/test_g_r2e_editor_oracle.py:52–62`). | macOS/Linux/Windows shared scene provenance. Metal observer runs on macOS. | no | 16, 17, 21, 178, 179, 180, 218, 237, 241, 279 |
| 39 | `patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch` | `87215f10a0d0d3c5218dbef1287e68808f105de60ce4171b800c74f4d1ecb26a` | **OUTSTANDING** | The owned Metal callback consumes current synchronized-layer state (`crates/rustui-gpui-fast-apple/src/fast/present_order.rs:102–110`). The historical fullscreen and transition override still has no verified owned implementation. | Existing scheduling switches do not test that override. Live fullscreen and transition evidence and paired qualification for any changed policy remain owed. | macOS display sync. Shared scheduling flags compile on Linux/Windows. | no | 16, 17, 21, 178, 179, 180, 237, 241, 279 |
| 40 | `patches/approved/v060-fast/gpui-fast-input-scoped-demand-v1-fast.patch` | `96da401fe2eb435b19ada8ac6a4786cfb66fa13b646a65653b6377b4b462e7f9` | **OWNED-REPLACEMENT** | The actual AppKit layer callback uses the shared ownership route (`crates/rustui-gpui-fast-macos/src/window.rs:4209–4223`, `crates/rustui-gpui-fast/src/fast/immediate_present.rs:149–165`). | On a real macOS window the locked fixture calls the production routing entry both outside and inside the AppKit input guard. The ordinary route returned false and the input-owned route returned true and logged `link_callback_redirect`. See `path-40-41-scope.log`. | macOS AppKit ownership. Shared Fast admission affects Linux/Windows. | no | 16, 17, 178, 179, 180, 279 |
| 41 | `patches/approved/v060-fast/gpui-fast-p2-refresh-slot-v1-fast.patch` | `6c2f8bb9fd749896143786e4f7228f8af0bb7e8bfece93661957fe3c8b81416c` | **OWNED-REPLACEMENT** | The AppKit adapter selects a native link and registers refresh-slot generation (`crates/rustui-gpui-fast-macos/src/window.rs:1593–1624`). Metal passes real `presentedTime` through the generation-checked acceptor (`crates/rustui-gpui-fast-apple/src/fast/present_order.rs:102–110`, `crates/rustui-gpui-fast/src/fast/change_present.rs:161–184`). | Both native link modes ran under the existing opt-in. Each produced 10 Metal completions and 9 accepted timestamps. The existing `refresh_slots_consume_the_latest_input_once_across_boundaries` also passed. See `path-40-41-{view,legacy}.log and path-41-42-admission.log`. | macOS native timestamp production. Shared slot state compiles on Linux/Windows. | no | 16, 17, 178, 179, 180, 279 |
| 42 | `patches/approved/v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch` | `8b0794f2f03dbc7e447fe5cb147d33b99f10f02d25baabc03a3c236c430ff0ec` | **OUTSTANDING** | The owned macOS composition path combines renderer readiness and shared Fast checks it before work (`crates/rustui-gpui-fast-macos/src/fast/composition.rs:733–739`, `crates/rustui-gpui-fast/src/fast/change_present.rs:233–244`). The historical frame-cause and build-deferred telemetry remain unmapped. | `prebuild_admission_preserves_independent_overlay_and_pending_dirty` and `test_cpu_admission_precedes_all_runtime_scene_builds` passed (`path-41-42-admission.log`). The live diagnostic contract remains owed. | macOS prebuild composition. Shared admission affects Linux/Windows. | no | 16, 17, 178, 179, 180, 279 |
| 44 | `patches/approved/v060-fast/gpui-kit-draw-first-oracles-v1-kit09.patch` | `3975c2802fbf17e3a91f102fdd4eaa9667f024b5b1ee24747a976ca0d3d3ec44` | **OUTSTANDING** | The owned list paint path still renders rows (`crates/rustui-gpui-fast/src/elements/uniform_list.rs:589–624`). The relative frame tool lacks a live observer for the historical list-paint offset marker. | The parser assertion injects the marker (`scripts/tests/test_p23_metal.py:12–41`). A live draw-first frame-accounting test remains owed. | macOS/Linux/Windows shared list paint. Native frame accounting is Metal-only. | no | 16, 17, 178, 179, 180, 279 |
| 45 | `patches/approved/v060-fast/release-fast-observer-separation.patch` | `c7baa20a6f6643060b03531f5089c87933ce5986c4b033ead236cdef542cb919` | **OUTSTANDING** | The active Fast, Metal and macOS observer families still need a production/diagnostic boundary proof. Release observer overhead remains independently owed (`docs/stage-r/latest/RENDERING.md:160`). | Complete observer separation and paired overhead qualification remain owed after the scoped rendering and scheduling proofs. | macOS Metal and native links. Shared Fast observer code can affect Linux/Windows. | no | 16, 17, 178, 179, 180, 279 |
| 47 | `patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch` | `f468ff79aface410b9bd5516d556031eb2a54b2ea56a11fe65135a996315e117` | **OUTSTANDING** | Owned Base has the prepaint and trim switches (`crates/rustui-gpui-base/src/input/base/prepaint_reuse.rs:9–15`, `crates/rustui-gpui-base/src/input/mod.rs:149–155`). The owned Component scopes injection ranges (`crates/rustui-gpui-component/src/highlighter/rust_injection_ranges.rs:125–146`). | Existing `rust_empty_tests.rs:86,108,196,225` covers scoped negative reuse. An owned Component trim and shortcut mapping and corresponding counter assertions remain owed. | macOS/Linux/Windows shared editor and highlighter | no | 15, 16, 17, 143, 144, 145, 146, 147, 178, 179, 180, 279 |
| 48 | `patches/approved/v060-kit/gpui-fast-input-scoped-demand-v1-fast.patch` | `f05e5f3743660e334f6f091b4917271fd385266dad69b03d1742b48245606800` | **VENDOR-ONLY-POSTIMAGE** | The PC-4 vendor-only finding stands. The owned blink notification uses a generic invalidation route (`crates/rustui-gpui-base/src/input/base/state.rs:1027–1028`, `crates/rustui-gpui-fast/src/window.rs:174–196`). | The real macOS editor showed four blink visibility transitions, each with generic wake cause 5. That shared cause does not preserve distinct cursor attribution. `path-48-49-blink.log`. **Still owed: distinct owned cursor attribution or a verified equivalent.** | macOS native wake tracing. Shared Base input compiles on Linux/Windows. | no | 15, 16, 17, 143, 144, 145, 146, 147, 178, 179, 180, 279 |
| 49 | `patches/approved/v060-kit/gpui-fast-native-scheduler-v1-fast.patch` | `026cb3f9c3723860a365d7153719edd7eecf3ba1e86e3810653828477e5cb4ad` | **OWNED-REPLACEMENT** | The owned worker wraps publication with wake cause 4 (`crates/rustui-gpui-component/src/highlighter/input_adapter.rs:192–218`). | A real macOS editor published 1,000 fold candidates. During that publication the owned invalidator and scheduler reported wake cause 4. See `path-48-49-folds.log`. | macOS native wake tracing. Shared Component highlighter compiles on Linux/Windows. | no | 15, 16, 17, 143, 144, 145, 146, 147, 178, 179, 180, 279 |
| 50 | `patches/approved/v060-kit/release-kit-observer-separation.patch` | `ac2e69b4292fc3bd757db29f71b6337ec1c61c3beb59f6a5b34c53e279dcde8f` | **OUTSTANDING** | The current Base/Component editor contains the owned publication attribution, but the whole observer split and its overhead remain unverified (`crates/rustui-gpui-component/src/highlighter/input_adapter.rs:213–218`). | Path 49 proves the retained cause 4. The unrelated trace and output-boundary coverage still needs its own proof. | macOS/Linux/Windows shared input and editor. Native wake attribution is macOS-specific. | no | 15, 16, 17, 143, 144, 145, 146, 147, 178, 179, 180, 279 |
| 51 | `patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch` | `735cecf4196f2349d06fbcf4c6e51161a5a000b22bb449fb42e6a879c047a804` | **OUTSTANDING** | Owned Fast selects backend or common row geometry (`crates/rustui-gpui-fast/src/text_system/line_layout.rs:1305–1335`). Historical auxiliary backend hunks still lack complete owned-path and test mappings. | Backend row-local hit/caret, native wrap geometry and source coverage passed (`path-51-56-native-controls.log`). Cross-backend equivalence remains owed. | macOS CoreText, Linux Cosmic and Windows DirectWrite with shared layout | no | 16, 17, 21, 112, 127, 177, 179, 241, 243, 279 |
| 52 | `patches/approved/fast/gpui-component-web-syntax-runtime-v1-kit08.patch` | `22ccf3cfd08e213a1308c3a018ed4495eded7a52a968b9789e56c1156ca7d0b7` | **OUTSTANDING** | Owned Component retains registry and generation-controlled diff providers (`crates/rustui-gpui-component/src/highlighter/registry.rs:547–584`, `crates/rustui-gpui-component/src/diff/state.rs:1618–1645`). | `native_rust_and_json_highlighters_parse_source` and `code_editor_renders_native_rust_and_json_with_registered_syntax_styles` passed (`crates/rustui/src/components/advanced/code_editor.rs:699,733`). Full provider and deferred syntax equivalence remain owed. | macOS/Linux/Windows shared editor syntax and diff | no | 16, 17, 139, 179, 279 |
| 53 | `patches/approved/fast/gpui-component-web-syntax-runtime-v3-kit08.patch` | `01e34f34c754c959753e29b3e7a9db967981219abfaec63b1356e7345f374cae` | **VENDOR-ONLY-POSTIMAGE** | The PC-4 vendor-only finding stands. The owned provider uses a monotonic parse budget and caches by text (`crates/rustui-gpui-component/src/input/syntax_context.rs:102–140`). | `native_syntax_context_reuses_unchanged_text_and_reparses_edits` proves two same-text queries use one parse, and changed text reparses and changes the answer. See `path-53-57-syntax-context.log`. **Native owned proof passed. Deferred syntax equivalence remains owed.** | macOS/Linux/Windows shared native syntax clock | no | 16, 17, 139, 179, 279 |
| 54 | `patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch` | `64654d688c12d7842d7d25e245ae161c2ea3ddf5d91a577c4f1d38cfbbd7e4c3` | **OUTSTANDING** | Owned Base preserves tab-expanded clusters and owned Fast uses shared hit geometry (`crates/rustui-gpui-base/src/input/base/tab_stops.rs:131–203`, `crates/rustui-gpui-fast/src/text_system/line_layout.rs:326`). Historical auxiliary backend wiring remains unverified. | Mixed-direction, row-local caret and CoreText hit tests passed (`path-51-56-native-controls.log`). Other backend mappings remain open. | macOS/Linux/Windows shared input with platform text implementations | no | 15, 18, 126, 145, 146, 186, 209 |
| 55 | `patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch` | `a26c3204a4c83914cbc52e5c977f9428e8699f40bb9e28c2befbf351a7efede9` | **OUTSTANDING** | The current trait and wrapped layout expose row-local fallback geometry (`crates/rustui-gpui-fast/src/platform.rs:1710–1721`, `crates/rustui-gpui-fast/src/text_system/line_layout.rs:1305–1335`). This group differs from path 51. | Native row-local caret and logical source partition tests passed. The distinct historical backend/API hunks remain owed. | macOS/Linux/Windows wrapped row shaping and shared reorder fallback | no | 15, 18, 127, 145, 146, 186, 209 |
| 56 | `patches/approved/kit09/gpui-component-web-syntax-runtime-v1-kit08.patch` | `22ccf3cfd08e213a1308c3a018ed4495eded7a52a968b9789e56c1156ca7d0b7` | **OUTSTANDING** | Same canonical SHA-256 group as path 52. The retained Kit history points at a separate stack entry (`patches/approved/kit09/kit09-stack.json:729–739`). | Use path 52’s two owned native editor proofs. Full provider and deferred syntax equivalence remain owed. | macOS/Linux/Windows shared editor syntax and diff | no | 15, 20, 139, 145, 146, 188, 191, 209 |
| 57 | `patches/approved/kit09/gpui-component-web-syntax-runtime-v3-kit08.patch` | `01e34f34c754c959753e29b3e7a9db967981219abfaec63b1356e7345f374cae` | **VENDOR-ONLY-POSTIMAGE** | The PC-4 vendor-only finding stands for this copy of the path 53 group. No second vendor comparison or test implementation. | The same owned syntax-context test passed for this canonical group. See `path-53-57-syntax-context.log`. **Native owned proof passed. Deferred syntax equivalence remains owed.** | macOS/Linux/Windows shared native syntax clock | no | 15, 20, 139, 145, 146, 188, 191, 209 |
| 58 | `patches/approved/kit09/gpui-pre-web-accessible-name-v1.patch` | `0ac05c8261eba61ed14b4301c640cc7bc8c577b22e14c772df0451a99c9ebc00` | **VENDOR-ONLY-POSTIMAGE** | The PC-4 vendor-only finding stands. The shipped editor sets its accessible label via the owned Kit API (`crates/rustui-gpui-component/src/input/editor.rs:111–114`), and the native accessor uses the Fast AppKit bridge (`crates/rustui-gpui-fast-macos/src/window.rs:109–114`). | The locked AX probe saw the named owned editor as `AXTextArea` in both a macOS window and panel. See `path-58-owned-editor.log`. **Native naming proof passed. Owned equivalence for the historical adapter contract remains owed.** | macOS/Linux/Windows share the named-editor API. No active native adapter change from this historical patch. | no | 15, 18, 145, 146, 186, 209 |
| 59 | `patches/approved/v060-fast/gpui-fast-buffered-frame-recorder-v1-fast.patch` | `57ad488326b7885c3d64e735b4a2243164a0897c5307d82316c6e8b27a5f6dec` | **OUTSTANDING** | The shipped profiler journal and Metal ring are separate from the original buffered draw/present recorder (`crates/rustui-gpui-fast/src/profiler.rs:1573–1580`, `crates/rustui-gpui-fast-apple/src/fast/damage/ring.rs:30–36`). | The old byte format and process-exit flush test covers historical code (`scripts/tests/test_f0_frame_recorder.py:54–87`). Live compatibility remains owed. | macOS/Linux/Windows shared Fast profiling and journal | no | 16, 17, 178, 179, 180, 279 |
| 60 | `patches/approved/v060-fast/release-fast-workspace-format.patch` | `a438f132fa203b2fe0e2177ee40771940640190b715e5df1c1838142229c2bcf` | **OUTSTANDING** | Two Apple fixtures remain absent and the active standalone test module still points to older paths (`crates/rustui-gpui-fast-apple/src/fast/layers/tests.rs:30,1011`). See `paths-60-61-format-targets.csv`. | The pinned standalone fixture failed dependency resolution before any test ran. Its lock requires anyhow 1.0.105 and the vendored source provides 1.0.104 (`path-60-apple-locked.log`). | macOS Apple test modules. Shared Fast formatting affects Linux/Windows builds. | no | 16, 17, 178, 179, 180, 279 |
| 61 | `patches/approved/v060-kit/release-kit-workspace-format.patch` | `61945fcdffa858b9f41eeaa62e973122a97b3693c24ffb0544d2283b6f83d860` | **OUTSTANDING** | The format target list distinguishes 15 present owned files and five absent historical engine paths (`paths-60-61-format-targets.csv`). Historical-only portions and source-equivalence evidence are still open. | Native widget controls cover working behavior. Historical formatting equivalence remains owed. | macOS/Linux/Windows shared Base and Component build and formatting scope | no | 15, 16, 17, 143, 144, 145, 146, 147, 178, 179, 180, 279 |

## PATCH-CLOSURE-6 — serial checkpoint

PC-6 assessed the 21 paths in the frozen PC-5 queue. Path 48 is integrated. Paths 53, 57 and 58 keep their vendor-only dispositions and move to the existing deferred phase. The 17 OUTSTANDING paths remain in frozen order for PC-7. The scoped PC-4 prior-row evidence and the frozen PATCH-AUDIT-D5 failure remain in force.

PC-6 evidence is under `target/patch-closure-6/`. The eight separate [R-UNIFY obligations](../IMPLEMENTATION-PLAN.md#patch-closure-4-serial-checkpoint) and the [phase-close dependency decision](../IMPLEMENTATION-PLAN.md#dependency-decisions-for-adil-at-phase-close) remain open.

| Order | Approved path | Canonical SHA-256 | Class | Evidence | Test or owed proof | Platforms | R-UNIFY-AFFECTED | Queue |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 35 | `patches/approved/fast/gpui-frame-phases-v1-fast.patch` | `6005682c37c45be7b4082d4c0b756d9b2d2f2ead897cd9ee3fa921bd4b889845` | **OUTSTANDING** | The owned observer measures build, prepaint and paint through LayoutStats (`crates/rustui-gpui-fast/src/fast/stats.rs:95–144`). The current live editor capture records damage CPU and encoding. | Captures with profiling enabled emitted `damage_cpu` and `encode`. An owned setup/build/prepaint/paint/layout record proof remains owed. See `owned-frame-telemetry.json`. | macOS/Linux/Windows shared frame observer and hot path | no | PC-7 |
| 36 | `patches/approved/fast/gpui-frame-recorder-v1-fast.patch` | `16c8cc141f7d7cc03312a55a0530fd7471589b4e65d4a98db40aa46a258ea0bd` | **OUTSTANDING** | The shipped Metal transport supports direct and buffered records (`crates/rustui-gpui-fast-apple/src/fast/damage/log.rs:23–34`). The historical draw/present-gap schema remains open. | The live editor was silent with logging off. Both enabled transports produced 6 `damage_cpu` and 6 `encode` records. Live draw/present-gap compatibility remains owed. See `owned-frame-telemetry.json`. | macOS/Linux/Windows shared window recorder. Replacement evidence currently Metal-only. | no | PC-7 |
| 38 | `patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch` | `254d9f0cfde35db01cfd61384674013ddbe83973cfcddd7e239fa59d2dcc3b41` | **OUTSTANDING** | The distinct live loss marker still belongs to the Metal ring (`crates/rustui-gpui-fast-apple/src/fast/damage/ring.rs:23–36`). The separate frame recorder loss contract remains open. | The live buffered capture flushed with `RUSTUI_G_R2_LOG_LOST 0`. Retain the prior Metal loss and editor pixel proofs. An owned counterpart to the separate frame recorder loss check remains owed. | macOS/Linux/Windows shared scene provenance. Metal observer runs on macOS. | no | PC-7 |
| 39 | `patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch` | `87215f10a0d0d3c5218dbef1287e68808f105de60ce4171b800c74f4d1ecb26a` | **OUTSTANDING** | The existing synchronized drawable check is in `crates/rustui-gpui-fast-apple/src/fast/present_order.rs:102–110`. The opt-out policy needs a fullscreen and transition equivalence decision. | Live windowed, fullscreen and transition policy proof remains owed. Any per-frame policy port requires paired measurements. | macOS display sync. Shared scheduling flags compile on Linux/Windows. | no | PC-7 |
| 42 | `patches/approved/v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch` | `8b0794f2f03dbc7e447fe5cb147d33b99f10f02d25baabc03a3c236c430ff0ec` | **OUTSTANDING** | Owned admission checks renderer readiness before build (`crates/rustui-gpui-fast/src/fast/change_present.rs:233–244`). The old frame-cause and build-deferred telemetry stay open. | PC-5 readiness and overlay assertions carry forward. The native visibility/color and diagnostic mapping still need direct coverage. | macOS prebuild composition. Shared admission affects Linux/Windows. | no | PC-7 |
| 44 | `patches/approved/v060-fast/gpui-kit-draw-first-oracles-v1-kit09.patch` | `3975c2802fbf17e3a91f102fdd4eaa9667f024b5b1ee24747a976ca0d3d3ec44` | **OUTSTANDING** | The owned UniformList paints through `crates/rustui-gpui-fast/src/elements/uniform_list.rs:589–624`. The historical draw-first offset record remains unmatched. | A live frame-accounting assertion at the draw-first list boundary remains owed. PC-5 cites the parser fixture. | macOS/Linux/Windows shared list paint. Native frame accounting is Metal-only. | no | PC-7 |
| 45 | `patches/approved/v060-fast/release-fast-observer-separation.patch` | `c7baa20a6f6643060b03531f5089c87933ce5986c4b033ead236cdef542cb919` | **OUTSTANDING** | The observer boundary crosses Fast, Metal and AppKit. The scoped recorder evidence covers the Metal transport. | Live isolation per observer family and paired overhead qualification remain owed (`docs/stage-r/latest/RENDERING.md:160`). | macOS Metal and native links. Shared Fast observer code can affect Linux/Windows. | no | PC-7 |
| 47 | `patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch` | `f468ff79aface410b9bd5516d556031eb2a54b2ea56a11fe65135a996315e117` | **OUTSTANDING** | The owned profile enables prepaint reuse, Base trim and scoped injection indexing (`crates/rustui-gpui-base/src/input/base/prepaint_reuse.rs:9–15`, `crates/rustui-gpui-base/src/input/mod.rs:149–155`, `crates/rustui-gpui-component/src/highlighter/rust_injection_ranges.rs:125–146`). | Six profile and override cases passed in `path-47-owned-switches.log`. The old Component trim and Rust-empty shortcut still need owned mapping and counter proof. | macOS/Linux/Windows shared editor and highlighter | no | PC-7 |
| 48 | `patches/approved/v060-kit/gpui-fast-input-scoped-demand-v1-fast.patch` | `f05e5f3743660e334f6f091b4917271fd385266dad69b03d1742b48245606800` | **INTEGRATED** | The owned Base blink timer scopes its visibility notification to wake cause 9 (`crates/rustui-gpui-base/src/input/base/blink_cursor.rs:184–196`). Focus and input handlers keep their existing source. | The native editor toggled four times per mode under the shipping profile, profile disabled, and forced input scope. Every timer wake was cause 5 on the checkpoint and cause 9 after integration. See `path-48-native-trace.py` and `path-48-*.json`. | macOS native wake tracing. Shared Base input compiles on Linux/Windows. | no | VERIFIED |
| 50 | `patches/approved/v060-kit/release-kit-observer-separation.patch` | `ac2e69b4292fc3bd757db29f71b6337ec1c61c3beb59f6a5b34c53e279dcde8f` | **OUTSTANDING** | The owned highlighter preserves publication attribution. The full Base/Component observer separation remains open. | PC-5 proves cause 4. The rest of the production/diagnostic boundaries and overhead still require an independent proof. | macOS/Linux/Windows shared input and editor. Native wake attribution is macOS-specific. | no | PC-7 |
| 51 | `patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch` | `735cecf4196f2349d06fbcf4c6e51161a5a000b22bb449fb42e6a879c047a804` | **OUTSTANDING** | Owned Fast has row-local backend geometry and common fallback (`crates/rustui-gpui-fast/src/text_system/line_layout.rs:1305–1335`). | The native row and caret proofs from PC-5 carry forward. Map and verify remaining historical backend hunks. | macOS CoreText, Linux Cosmic and Windows DirectWrite with shared layout | no | PC-7 |
| 52 | `patches/approved/fast/gpui-component-web-syntax-runtime-v1-kit08.patch` | `22ccf3cfd08e213a1308c3a018ed4495eded7a52a968b9789e56c1156ca7d0b7` | **OUTSTANDING** | The shipped syntax registry and diff provider keep their PC-5 evidence. | Native editor tests carry forward. Full provider scheduling and deferred syntax equivalence for this group remain owed. | macOS/Linux/Windows shared editor syntax and diff | no | PC-7 |
| 53 | `patches/approved/fast/gpui-component-web-syntax-runtime-v3-kit08.patch` | `01e34f34c754c959753e29b3e7a9db967981219abfaec63b1356e7345f374cae` | **VENDOR-ONLY-POSTIMAGE** | The prior vendor-only finding and the PC-5 native syntax-context proof carry forward. | Moved to the [single deferred syntax obligation](../IMPLEMENTATION-PLAN.md#deferred-phase-obligations), shared with path 57. | macOS/Linux/Windows shared native syntax clock | no | DEFERRED |
| 54 | `patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch` | `64654d688c12d7842d7d25e245ae161c2ea3ddf5d91a577c4f1d38cfbbd7e4c3` | **OUTSTANDING** | Owned Base tab expansion and Fast caret geometry keep their PC-5 evidence. | Native mixed-direction and CoreText proofs carry forward. Remaining historical target wiring is owed. | macOS/Linux/Windows shared input with platform text implementations | no | PC-7 |
| 55 | `patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch` | `a26c3204a4c83914cbc52e5c977f9428e8699f40bb9e28c2befbf351a7efede9` | **OUTSTANDING** | The owned trait and row-local fallback keep their PC-5 evidence. | Native row-local geometry and logical source partition proofs carry forward. Historical backend/API equivalence remains owed. | macOS/Linux/Windows wrapped row shaping and shared reorder fallback | no | PC-7 |
| 56 | `patches/approved/kit09/gpui-component-web-syntax-runtime-v1-kit08.patch` | `22ccf3cfd08e213a1308c3a018ed4495eded7a52a968b9789e56c1156ca7d0b7` | **OUTSTANDING** | Same canonical group as path 52 with a distinct Kit history entry. | Use path 52’s test and outstanding provider/deferred syntax disposition. | macOS/Linux/Windows shared editor syntax and diff | no | PC-7 |
| 57 | `patches/approved/kit09/gpui-component-web-syntax-runtime-v3-kit08.patch` | `01e34f34c754c959753e29b3e7a9db967981219abfaec63b1356e7345f374cae` | **VENDOR-ONLY-POSTIMAGE** | The prior vendor-only finding and the single shared PC-5 native proof carry forward. | Moved to path 53’s [single deferred syntax obligation](../IMPLEMENTATION-PLAN.md#deferred-phase-obligations). | macOS/Linux/Windows shared native syntax clock | no | DEFERRED |
| 58 | `patches/approved/kit09/gpui-pre-web-accessible-name-v1.patch` | `0ac05c8261eba61ed14b4301c640cc7bc8c577b22e14c772df0451a99c9ebc00` | **VENDOR-ONLY-POSTIMAGE** | The prior vendor-only finding and PC-5 native AX proof carry forward. | Moved to the [deferred IME-mirror naming obligation](../IMPLEMENTATION-PLAN.md#deferred-phase-obligations). | macOS/Linux/Windows share the named-editor API. No active native adapter change from this historical patch. | no | DEFERRED |
| 59 | `patches/approved/v060-fast/gpui-fast-buffered-frame-recorder-v1-fast.patch` | `57ad488326b7885c3d64e735b4a2243164a0897c5307d82316c6e8b27a5f6dec` | **OUTSTANDING** | The owned Metal ring transports encoding and damage CPU records. The historical buffered draw/present byte contract remains open. | Live buffered mode flushed current records on exit. The original draw/present format and switch compatibility still need owned proof. See `owned-frame-telemetry.json`. | macOS/Linux/Windows shared Fast profiling and journal | no | PC-7 |
| 60 | `patches/approved/v060-fast/release-fast-workspace-format.patch` | `a438f132fa203b2fe0e2177ee40771940640190b715e5df1c1838142229c2bcf` | **OUTSTANDING** | Locked fixture needs anyhow 1.0.105, vendor has 1.0.104. | The preserved PC-5 log records the resolver failure before compilation. See [Dependency decisions for Adil at phase close](../IMPLEMENTATION-PLAN.md#dependency-decisions-for-adil-at-phase-close). | macOS Apple test modules. Shared Fast formatting affects Linux/Windows builds. | no | PC-7 |
| 61 | `patches/approved/v060-kit/release-kit-workspace-format.patch` | `61945fcdffa858b9f41eeaa62e973122a97b3693c24ffb0544d2283b6f83d860` | **OUTSTANDING** | Exact fragment comparison found eight owned postimage hunks, three remaining preimage hunks, 24 moved or changed hunks, and ten hunks on absent historical targets. | See `path-61-owned-format-fragments.csv` for the current anchors. Complete hunk equivalence remains owed. | macOS/Linux/Windows shared Base and Component build and formatting scope | no | PC-7 |

## PATCH-CLOSURE-7 — serial checkpoint

PC-7 assessed the 16 actionable paths in the frozen queue. Path 50 has a verified owned replacement and 15 actionable paths carry into PC-8. Path 60 remains OUTSTANDING on the phase-close dependency list. It was skipped under Adil’s direction.

The Path 60 status in this checkpoint is superseded by the [PR #38 foundation receipt](#path-60-owned-workspace-test-target).

Evidence is under `target/patch-closure-7/`. The source map is limited to the frozen paths and labels candidate hunk matches separately from verified behavior. The locked hot-path preflight measured 36.54% background load against the 30% ceiling. The preflight stopped paired measurement before it began. Production frame paths stayed unchanged.

| Order | Approved path | Canonical SHA-256 | Class | Evidence | Test or owed proof | Platforms | R-UNIFY-AFFECTED | Queue |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 35 | `patches/approved/fast/gpui-frame-phases-v1-fast.patch` | `6005682c37c45be7b4082d4c0b756d9b2d2f2ead897cd9ee3fa921bd4b889845` | **OUTSTANDING** | Owned LayoutStats covers build, prepaint and paint (`crates/rustui-gpui-fast/src/fast/stats.rs:95–144`). The original phased recorder also covered setup and individual layout work. | The current live Metal capture exposes a different schema. The old event boundaries and compatibility remain owed. Host preflight blocked a per-frame port. | macOS/Linux/Windows shared frame observer and hot path | no | PC-8 |
| 36 | `patches/approved/fast/gpui-frame-recorder-v1-fast.patch` | `16c8cc141f7d7cc03312a55a0530fd7471589b4e65d4a98db40aa46a258ea0bd` | **OUTSTANDING** | The existing profiler records draw and present for its own consumers (`crates/rustui-gpui-fast/src/profiler.rs:1570–1580`). The active relative parser expects the legacy `draw` and `present` records (`scripts/perf/run_relative.py:112–125`). | PC-6 transport evidence carries forward. An owned recorder proof with the historical opt-in window ID and present gaps remains owed. | macOS/Linux/Windows shared window recorder. Replacement evidence currently Metal-only. | no | PC-8 |
| 38 | `patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch` | `254d9f0cfde35db01cfd61384674013ddbe83973cfcddd7e239fa59d2dcc3b41` | **OUTSTANDING** | Scoped editor damage and the Metal ring remain owned. The scoped historical map identifies the absent shared frame recorder (`queued-source-hunks.csv`). | `declared_editor_row_invalidates_on_style_only_changes` and `stage_g_verification_disables_a_window_on_first_bad_pixel` passed. The separate shared frame-loss marker remains owed. | macOS/Linux/Windows shared scene provenance. Metal observer runs on macOS. | no | PC-8 |
| 39 | `patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch` | `87215f10a0d0d3c5218dbef1287e68808f105de60ce4171b800c74f4d1ecb26a` | **OUTSTANDING** | The current Metal completion callback reads layer synchronization (`crates/rustui-gpui-fast-apple/src/fast/present_order.rs:102–110`). The historical AppKit opt-out policy has no owned module in this checkout. | The frozen group still needs live windowed, fullscreen and transition policy proof. Host preflight blocked paired policy measurement. | macOS display sync. Shared scheduling flags compile on Linux/Windows. | no | PC-8 |
| 42 | `patches/approved/v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch` | `8b0794f2f03dbc7e447fe5cb147d33b99f10f02d25baabc03a3c236c430ff0ec` | **OUTSTANDING** | Owned admission uses the AppKit backend’s combined base and overlay readiness before building (`crates/rustui-gpui-fast-macos/src/fast/composition.rs:733–739`, `crates/rustui-gpui-fast/src/fast/change_present.rs:233–244`). | Current admission and hold controls passed. The historical frame-cause and build-deferred markers still have live parser consumers and remain owed. | macOS prebuild composition. Shared admission affects Linux/Windows. | no | PC-8 |
| 44 | `patches/approved/v060-fast/gpui-kit-draw-first-oracles-v1-kit09.patch` | `3975c2802fbf17e3a91f102fdd4eaa9667f024b5b1ee24747a976ca0d3d3ec44` | **OUTSTANDING** | The owned UniformList paint path matches the preimage fragment at the old offset observer site. `scripts/perf/p23_metal.py:33` still consumes that offset marker. | Native list scroll matched independent redraw, and the presented-position parser passed with injected records. A live draw-first offset assertion remains owed. | macOS/Linux/Windows shared list paint. Native frame accounting is Metal-only. | no | PC-8 |
| 45 | `patches/approved/v060-fast/release-fast-observer-separation.patch` | `c7baa20a6f6643060b03531f5089c87933ce5986c4b033ead236cdef542cb919` | **OUTSTANDING** | Mapped all 35 historical source targets to their candidate owned files and recorded the relationship of each hunk in `queued-source-hunks.csv`. | The scope map identifies exact fragments and unmatched sites. Full live observer separation and paired overhead remain owed at `docs/stage-r/latest/RENDERING.md:160`. | macOS Metal and native links. Shared Fast observer code can affect Linux/Windows. | no | PC-8 |
| 47 | `patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch` | `f468ff79aface410b9bd5516d556031eb2a54b2ea56a11fe65135a996315e117` | **OUTSTANDING** | The owned G5 controls retain Base prepaint reuse, Base trim and scoped Component injection indexing. The old Component trim and Rust-empty paths are incomplete in the hunk map. | The six PC-6 switch cases carry forward. Owned equivalence for the two historical shortcuts remains owed. | macOS/Linux/Windows shared editor and highlighter | no | PC-8 |
| 50 | `patches/approved/v060-kit/release-kit-observer-separation.patch` | `ac2e69b4292fc3bd757db29f71b6337ec1c61c3beb59f6a5b34c53e279dcde8f` | **OWNED-REPLACEMENT** | Owned Base/Component omits all 18 legacy observer markers, the old edit-span module and its frame-cause shim. Highlighter dispatch, draw-first scheduling and wake cause 4 remain in the owned paths. | The scoped isolation assertion checked 72 owned editor source files. Draw-first ordering and three focused editor controls passed with tracing off and on. PC-5’s native fold attribution proof still applies. Whole-renderer overhead remains under path 45. | macOS/Linux/Windows shared input and editor. Native wake attribution is macOS-specific. | no | VERIFIED |
| 51 | `patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch` | `735cecf4196f2349d06fbcf4c6e51161a5a000b22bb449fb42e6a879c047a804` | **OUTSTANDING** | Mapped common rows to owned Fast layout and the Linux row producer to `crates/rustui-gpui-fast-wgpu/src/cosmic_text_system.rs:822`. Historical auxiliary backend hunks remain explicit in the map. | Current native wrapped-row and hit assertions passed. Remaining historical backend equivalence is owed. | macOS CoreText, Linux Cosmic and Windows DirectWrite with shared layout | no | PC-8 |
| 52 | `patches/approved/fast/gpui-component-web-syntax-runtime-v1-kit08.patch` | `22ccf3cfd08e213a1308c3a018ed4495eded7a52a968b9789e56c1156ca7d0b7` | **OUTSTANDING** | The current Component registry and highlighter retain the native Rust/JSON path. `DiffState` uses a guarded background runner (`crates/rustui-gpui-component/src/diff/state.rs:1598–1645`). | `native_diff_prepares_each_hunk_side_on_the_background_executor` passed. Both native syntax controls passed. Complete group disposition remains open pending the outstanding deferred equivalence. | macOS/Linux/Windows shared editor syntax and diff | no | PC-8 |
| 54 | `patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch` | `64654d688c12d7842d7d25e245ae161c2ea3ddf5d91a577c4f1d38cfbbd7e4c3` | **OUTSTANDING** | Mapped shared hit/caret and tab-expansion targets, plus owned CoreText, Cosmic and DirectWrite candidates. The historical auxiliary adapter hunk remains explicit in the map. | All three native input-hit tests passed. Full historical backend coverage remains owed. | macOS/Linux/Windows shared input with platform text implementations | no | PC-8 |
| 55 | `patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch` | `a26c3204a4c83914cbc52e5c977f9428e8699f40bb9e28c2befbf351a7efede9` | **OUTSTANDING** | The common owned wrapped-row fallback and Cosmic backend candidates are listed in the scoped map. This group remains distinct from path 51. | Both native row-local caret and logical source partition tests passed. The remaining historical backend and API hunks are owed. | macOS/Linux/Windows wrapped row shaping and shared reorder fallback | no | PC-8 |
| 56 | `patches/approved/kit09/gpui-component-web-syntax-runtime-v1-kit08.patch` | `22ccf3cfd08e213a1308c3a018ed4495eded7a52a968b9789e56c1156ca7d0b7` | **OUTSTANDING** | Digest matches path 52. This historical stack copy is referenced by `patches/approved/kit09/kit09-stack.json:729`, the legacy stack tools and the vendor catalog. | Shares the native background-diff and Rust/JSON proofs with path 52. Complete group disposition remains open pending the outstanding deferred equivalence. | macOS/Linux/Windows shared editor syntax and diff | no | PC-8 |
| 59 | `patches/approved/v060-fast/gpui-fast-buffered-frame-recorder-v1-fast.patch` | `57ad488326b7885c3d64e735b4a2243164a0897c5307d82316c6e8b27a5f6dec` | **OUTSTANDING** | The original buffered Fast frame recorder has no matching owned source module. The Metal ring is the current owner of a distinct capture stream. | Preserved PC-6 live exit-flush evidence applies to the Metal records. Legacy draw/present byte-format and overflow compatibility remain owed. | macOS/Linux/Windows shared Fast profiling and journal | no | PC-8 |
| 60 | `patches/approved/v060-fast/release-fast-workspace-format.patch` | `a438f132fa203b2fe0e2177ee40771940640190b715e5df1c1838142229c2bcf` | **OUTSTANDING** | Owner-directed skip. The two fixture sources are available at v0.6.0 and the locked resolver mismatch remains open. | See the two separate [dependency decisions](../IMPLEMENTATION-PLAN.md#dependency-decisions-for-adil-at-phase-close) for the recovery paths and the version constraint. | macOS Apple test modules. Shared Fast formatting affects Linux/Windows builds. | no | DEPENDENCY DECISION |
| 61 | `patches/approved/v060-kit/release-kit-workspace-format.patch` | `61945fcdffa858b9f41eeaa62e973122a97b3693c24ffb0544d2283b6f83d860` | **OUTSTANDING** | Scoped mapping records exact postimage fragments, three retained owned preimage fragments from PC-6, and historical targets without an active owner. | Full formatting equivalence remains owed for the changed, moved and absent hunks. See `queued-source-hunks.csv` for the current candidates. | macOS/Linux/Windows shared Base and Component build and formatting scope | no | PC-8 |

## PATCH-CLOSURE-8 — serial checkpoint

PC-8 completed the five eligible proof actions in the 15-path queue. Paths 52 and 56 share one deferred obligation and leave the active queue. Eight paths await timing approval and five carry the listed scope or compatibility decisions into PC-9. Path 60 remains OUTSTANDING on the separate dependency decision list.

The Path 60 status in this checkpoint is superseded by the [PR #38 foundation receipt](#path-60-owned-workspace-test-target).

PC-8 evidence is under `target/patch-closure-8/`. The source for the three Bidi controls was unchanged from the pinned foundation, so the named Linux and Windows passes in the existing foundation run are recorded alongside the focused PC-8 macOS passes. The existing qualification gates remain open.

| Order | Approved path | Canonical SHA-256 | Action | Class | Evidence | Test or owed proof | Platforms | R-UNIFY-AFFECTED | Queue |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 35 | `patches/approved/fast/gpui-frame-phases-v1-fast.patch` | `6005682c37c45be7b4082d4c0b756d9b2d2f2ead897cd9ee3fa921bd4b889845` | HOT-PATH | **OUTSTANDING** | The historical setup, build, prepaint, paint and layout events require recorder changes on the draw path. Owned LayoutStats remains available. | PC-7 observer evidence carries forward. Five matched pairs and timing authorization remain pending. | macOS/Linux/Windows shared frame observer and hot path | no | MEASUREMENT-PENDING |
| 36 | `patches/approved/fast/gpui-frame-recorder-v1-fast.patch` | `16c8cc141f7d7cc03312a55a0530fd7471589b4e65d4a98db40aa46a258ea0bd` | HOT-PATH | **OUTSTANDING** | The historical draw/present record and gap calculation would touch the shared render hooks. | PC-7 captured the current transport. The historical live schema and its per-frame cost remain owed. | macOS/Linux/Windows shared window recorder. Replacement evidence currently Metal-only. | no | MEASUREMENT-PENDING |
| 38 | `patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch` | `254d9f0cfde35db01cfd61384674013ddbe83973cfcddd7e239fa59d2dcc3b41` | HOT-PATH | **OUTSTANDING** | The scoped damage pixel proof carries forward. The remaining shared recorder loss signal belongs to the per-frame capture path. | Preserve the owned Metal ring proof separately. Any shared loss marker port requires paired qualification. | macOS/Linux/Windows shared scene provenance. Metal observer runs on macOS. | no | MEASUREMENT-PENDING |
| 39 | `patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch` | `87215f10a0d0d3c5218dbef1287e68808f105de60ce4171b800c74f4d1ecb26a` | HOT-PATH | **OUTSTANDING** | The missing opt-in synchronization policy affects windowed, fullscreen and transition frame scheduling. | Keep the existing native layer evidence. Timing and five paired captures remain pending. | macOS display sync. Shared scheduling flags compile on Linux/Windows. | no | MEASUREMENT-PENDING |
| 42 | `patches/approved/v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch` | `8b0794f2f03dbc7e447fe5cb147d33b99f10f02d25baabc03a3c236c430ff0ec` | HOT-PATH | **OUTSTANDING** | Owned renderer readiness and overlay admission passed in PC-7. The historical frame attribution and deferral markers affect per-frame prebuild. | Any instrumentation change requires five matched pairs and the timing decision. | macOS prebuild composition. Shared admission affects Linux/Windows. | no | MEASUREMENT-PENDING |
| 44 | `patches/approved/v060-fast/gpui-kit-draw-first-oracles-v1-kit09.patch` | `3975c2802fbf17e3a91f102fdd4eaa9667f024b5b1ee24747a976ca0d3d3ec44` | HOT-PATH | **OUTSTANDING** | The missing offset accounting is in UniformList paint. The existing native redraw and parser proofs cover separate pieces. | Live draw-first offset accounting and five matched pairs remain pending. | macOS/Linux/Windows shared list paint. Native frame accounting is Metal-only. | no | MEASUREMENT-PENDING |
| 45 | `patches/approved/v060-fast/release-fast-observer-separation.patch` | `c7baa20a6f6643060b03531f5089c87933ce5986c4b033ead236cdef542cb919` | HOT-PATH | **OUTSTANDING** | The frozen 35-target scope map stays in PC-7. Production/observer isolation spans Fast, Metal and AppKit hot paths. | Whole-renderer overhead qualification remains owed (`docs/stage-r/latest/RENDERING.md:160`). | macOS Metal and native links. Shared Fast observer code can affect Linux/Windows. | no | MEASUREMENT-PENDING |
| 47 | `patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch` | `f468ff79aface410b9bd5516d556031eb2a54b2ea56a11fe65135a996315e117` | TEST | **OUTSTANDING** | The native shared highlighter now has a focused proof for adding and removing a nested macro with the scoped-index switch disabled and enabled. | Both modes matched fresh styles on all three revisions (`crates/rustui/tests/native_release_controls.rs:268`). The historical Component trim and Rust-empty switches still need an owned compatibility decision. | macOS/Linux/Windows shared editor and highlighter | no | PC-9 |
| 51 | `patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch` | `735cecf4196f2349d06fbcf4c6e51161a5a000b22bb449fb42e6a879c047a804` | TEST | **OUTSTANDING** | Verified the macOS line clamp. Existing Linux and Windows foundation jobs passed named wrapped-row controls on unchanged relevant source. | `path-51-focused-macos.log` and `bidi-foundation-test-lines.json`. The unmapped historical auxiliary hunks still need approved scope disposition. | macOS CoreText, Linux Cosmic and Windows DirectWrite with shared layout | no | PC-9 |
| 52 | `patches/approved/fast/gpui-component-web-syntax-runtime-v1-kit08.patch` | `22ccf3cfd08e213a1308c3a018ed4495eded7a52a968b9789e56c1156ca7d0b7` | BLOCKED | **OUTSTANDING** | Kit stack v2 restores the registry preimage of v1 (`patches/approved/kit09/kit09-stack.json:729–752`). The native background-executor proof remains valid for its scope. | Shares one [deferred obligation](../IMPLEMENTATION-PLAN.md#deferred-phase-obligations) with path 56 for syntax query behavior, timing and diff preparation. | macOS/Linux/Windows shared editor syntax and diff | no | DEFERRED |
| 54 | `patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch` | `64654d688c12d7842d7d25e245ae161c2ea3ddf5d91a577c4f1d38cfbbd7e4c3` | TEST | **OUTSTANDING** | The macOS native cluster affinity round trips passed. Recorded Linux and Windows jobs passed the named native cluster and row controls on unchanged relevant source. | See `path-54-focused-macos.log` and `bidi-foundation-test-lines.json`. Historical auxiliary hit-test wiring remains open. | macOS/Linux/Windows shared input with platform text implementations | no | PC-9 |
| 55 | `patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch` | `a26c3204a4c83914cbc52e5c977f9428e8699f40bb9e28c2befbf351a7efede9` | TEST | **OUTSTANDING** | The macOS fallback retained paragraph direction and both wrap carets. Foundation Linux and Windows passed logical source partition and row-local controls. | See `path-55-focused-macos.log` and `bidi-foundation-test-lines.json`. This distinct group retains its unmatched backend/API hunks. | macOS/Linux/Windows wrapped row shaping and shared reorder fallback | no | PC-9 |
| 56 | `patches/approved/kit09/gpui-component-web-syntax-runtime-v1-kit08.patch` | `22ccf3cfd08e213a1308c3a018ed4495eded7a52a968b9789e56c1156ca7d0b7` | BLOCKED | **OUTSTANDING** | Same SHA-256 group as path 52. Kit stack v2 reverses the v1 registry change. The PC-7 native executor proof carries forward. | Use path 52’s [single deferred obligation](../IMPLEMENTATION-PLAN.md#deferred-phase-obligations). | macOS/Linux/Windows shared editor syntax and diff | no | DEFERRED |
| 59 | `patches/approved/v060-fast/gpui-fast-buffered-frame-recorder-v1-fast.patch` | `57ad488326b7885c3d64e735b4a2243164a0897c5307d82316c6e8b27a5f6dec` | HOT-PATH | **OUTSTANDING** | The older shared draw/present byte format and buffering depend on the per-frame recorder. The existing Metal ring has its own transport. | Preserve live Metal exit-flush evidence. Historical compatibility and five matched pairs remain pending. | macOS/Linux/Windows shared Fast profiling and journal | no | MEASUREMENT-PENDING |
| 61 | `patches/approved/v060-kit/release-kit-workspace-format.patch` | `61945fcdffa858b9f41eeaa62e973122a97b3693c24ffb0544d2283b6f83d860` | TEST | **OUTSTANDING** | Pinned rustfmt normalized the before and after source identically for all 39 tagged targets. The proof covers 20 unique files and 19 duplicate renditions. | Ten of the 15 live owned targets match current canonical formatting, five have formatting drift, and five older owned paths are absent. Scope for formatting-only cleanup remains an owner decision (`path-61-current-owned-format.csv`). | macOS/Linux/Windows shared Base and Component build and formatting scope | no | PC-9 |

## PATCH-CLOSURE-9 — serial checkpoint

PC-9 preserves the frozen PC-8 queue and implements its eight hot-path candidates. On 13 Dec 2026 Adil accepted the shipping-binary proof in place of five matched pairs for paths 35, 36, 38, 42, 44, 45 and 59 at PATCH-CLOSURE phase close. On 14 Dec 2026 Adil accepted [path 39](../IMPLEMENTATION-PLAN.md#path-39-phase-close-exception) for PATCH-CLOSURE phase close only. The shipping override was absent and all three AppKit checks passed on the tested macOS arm64 builds. Five matched off/on timing pairs on a real display remain **MEASUREMENT-OWED** and mandatory for release qualification. The native bidi portions have their own evidence. The eight R-UNIFY obligations, [deferred obligations](../IMPLEMENTATION-PLAN.md#deferred-phase-obligations), and [dependency decisions](../IMPLEMENTATION-PLAN.md#dependency-decisions-for-adil-at-phase-close) remain separate.

Local evidence, frozen binaries and the paired measurement script are in `target/patch-closure-9/`. The Linux and Windows bidi proof uses the exact named test lines from foundation run 48846560042, jobs 150200452671 and 150200453454. No per-ticket hosted CI was scheduled.

The [decision and executable hashes](../IMPLEMENTATION-PLAN.md#pc-9-shipping-binary-evidence) apply to each of the seven **PROVEN ABSENT** rows. The [method](../../../target/patch-closure-9/shipping-binary-proof/METHOD.md) and [per-path findings](../../../target/patch-closure-9/shipping-binary-proof/FINDINGS.md) compare baseline `51221220433ecfd722074479531ded92b8f1ae5a` (executable SHA-256 `7e79f4ea…`) with candidate `c724783a9634b4617f209053a772263582d1ea61` (`d8a7c358…`). The proof covers only the tested macOS arm64 Playground release build. It establishes neither whole-binary equivalence nor Linux or Windows verification. The platform column describes potential impact.

| Order | Approved path | Canonical SHA-256 | Class | Evidence | Test or owed proof | Platforms | R-UNIFY-AFFECTED |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 35 | `patches/approved/fast/gpui-frame-phases-v1-fast.patch` | `6005682c37c45be7b4082d4c0b756d9b2d2f2ead897cd9ee3fa921bd4b889845` | **INTEGRATED** | Owned Fast records setup, build, layout, prepaint and paint at the current draw and layout boundaries in `crates/rustui-gpui-fast/src/window.rs:4100–4146, :4414–4497, :6193–6197`. | `phase_names_match_the_existing_log_readers` and the native buffered Lab phase probe. **PROVEN ABSENT**. Phase-close evidence **ACCEPTED** ([shipping-binary proof, Adil, 13 Dec 2026](../IMPLEMENTATION-PLAN.md#pc-9-shipping-binary-evidence)). Enabled-observer timing **OWED**, non-blocking for phase close and required before performance use. | macOS/Linux/Windows, shared draw and layout | no |
| 36 | `patches/approved/fast/gpui-frame-recorder-v1-fast.patch` | `16c8cc141f7d7cc03312a55a0530fd7471589b4e65d4a98db40aa46a258ea0bd` | **INTEGRATED** | Owned Fast records draw and present at `window.rs:4277, :4305–4326`. The per-window gap and field order live in `fast/frame_observation.rs:89–146`. | `draw_and_present_use_the_existing_wire_format_and_per_window_gap` and the frame-mode Lab capture. **PROVEN ABSENT**. Phase-close evidence **ACCEPTED** ([shipping-binary proof, Adil, 13 Dec 2026](../IMPLEMENTATION-PLAN.md#pc-9-shipping-binary-evidence)). Enabled-observer timing **OWED**, non-blocking for phase close and required before performance use. | macOS/Linux/Windows, shared draw and present | no |
| 38 | `patches/approved/v060-fast/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch` | `254d9f0cfde35db01cfd61384674013ddbe83973cfcddd7e239fa59d2dcc3b41` | **INTEGRATED** | The [PC-7 scoped editor damage proof](#patch-closure-7--serial-checkpoint) covers pixels. `fast/frame_observation.rs:10, :141–158, :167–191` adds the separate bounded shared queue and its exact loss count. | `recorder_reports_overflow_and_resets_only_the_flushed_records`. The Metal loss counter retains its own proof. **PROVEN ABSENT**. Phase-close evidence **ACCEPTED** ([shipping-binary proof, Adil, 13 Dec 2026](../IMPLEMENTATION-PLAN.md#pc-9-shipping-binary-evidence)). Enabled-observer timing **OWED**, non-blocking for phase close and required before performance use. | macOS/Linux/Windows, shared recorder loss. Metal damage remains macOS-only | no |
| 39 | `patches/approved/v060-fast/gpui-fast-g5-closeout-v1-fast.patch` | `87215f10a0d0d3c5218dbef1287e68808f105de60ce4171b800c74f4d1ecb26a` | **INTEGRATED** | The explicit `GPUI_FAST_NO_DISPLAY_SYNC=1` Lab experiment keeps fullscreen and transitions synchronized. AppKit lifecycle and simple fullscreen call `crates/rustui-gpui-fast-macos/src/window.rs:955–963, :1704–1705, :2598–2602, :3884–3945`. Existing and new overlay layers follow the base policy at `fast/composition.rs:1092–1097, :1204–1214`. | [PROVEN ABSENT in the tested Playground release and PASS in the windowed, fullscreen and transition checks](#path-39-functional-evidence). Adil accepted the macOS arm64 evidence for PATCH-CLOSURE phase close only on 14 Dec 2026. Release requires five matched real-display pairs, **MEASUREMENT-OWED**. | macOS only, AppKit and CAMetalLayer | no |
| 42 | `patches/approved/v060-fast/gpui-fast-prebuild-visible-colours-v1-fast.patch` | `8b0794f2f03dbc7e447fe5cb147d33b99f10f02d25baabc03a3c236c430ff0ec` | **INTEGRATED** | The owned immediate-input hook records cause 1 at `fast/immediate_present.rs:290–293`. Draw consumes it at `window.rs:4104`. Only the existing negative admission path emits `g53_cpu_build_deferred` at `fast/change_present.rs:237–251`. | `immediate_cause_combines_per_window_and_is_consumed_by_draw`, 43 live cause records, five live readiness deferrals and the existing PC-7 admission proof. **PROVEN ABSENT**. Phase-close evidence **ACCEPTED** ([shipping-binary proof, Adil, 13 Dec 2026](../IMPLEMENTATION-PLAN.md#pc-9-shipping-binary-evidence)). Enabled-observer timing **OWED**, non-blocking for phase close and required before performance use. | macOS/Linux/Windows, shared diagnostics. Native readiness exercised on macOS | no |
| 44 | `patches/approved/v060-fast/gpui-kit-draw-first-oracles-v1-kit09.patch` | `3975c2802fbf17e3a91f102fdd4eaa9667f024b5b1ee24747a976ca0d3d3ec44` | **INTEGRATED** | The UniformList paint hook reads the real scroll handle and emits the signed X/Y values at `crates/rustui-gpui-fast/src/elements/uniform_list.rs:599–616` when enabled. | `list_offset_config_retains_signed_pixel_coordinates` and 31 distinct live offsets while the Lab appends to its UniformList. **PROVEN ABSENT**. Phase-close evidence **ACCEPTED** ([shipping-binary proof, Adil, 13 Dec 2026](../IMPLEMENTATION-PLAN.md#pc-9-shipping-binary-evidence)). Enabled-observer timing **OWED**, non-blocking for phase close and required before performance use. | macOS/Linux/Windows, shared list paint | no |
| 45 | `patches/approved/v060-fast/release-fast-observer-separation.patch` | `c7baa20a6f6643060b03531f5089c87933ce5986c4b033ead236cdef542cb919` | **INTEGRATED** | The PC-7 35-target map stays frozen. The new shared and AppKit observers are compiled only when the Lab opts into `frame-observation` at `apps/rustui-lab/Cargo.toml:17`. Existing Metal diagnostics retain their independent controls. | All six new marker literals are absent from the default binary and present in the diagnostic binary. Both versions are silent with opt-ins unset. **PROVEN ABSENT**. Phase-close evidence **ACCEPTED** ([shipping-binary proof, Adil, 13 Dec 2026](../IMPLEMENTATION-PLAN.md#pc-9-shipping-binary-evidence)). Enabled-observer timing **OWED**, non-blocking for phase close and required before performance use. | macOS/Linux/Windows, feature propagation and shared production draw. AppKit portion macOS only | no |
| 47 | `patches/approved/v060-kit/gpui-fast-g5-closeout-v1-fast.patch` | `f468ff79aface410b9bd5516d556031eb2a54b2ea56a11fe65135a996315e117` | **INTEGRATED** | The G5 scripts select the profile and highlighter shortcut at `scripts/g5_owner_session.sh:117`, `scripts/run_g5_budget.py:138` and `scripts/run_g5_rustui.py:21`. Lab typing mounts the Rust CodeEditor at `apps/rustui-lab/src/g0.rs:135–139`, where folding is enabled by `crates/rustui-gpui-base/src/input/base/mode.rs:80–90`. The existing fold-search default is preserved. The profile and Component trim switch select the bounded fold seek in `crates/rustui-gpui-component/src/highlighter/input_adapter.rs:318–438`. The highlighter flag selects the pinned Rust injection index at `crates/rustui-gpui-component/src/highlighter/rust_injection_ranges.rs:126–166`. | `seeking_fold_children_preserves_ranges_and_edit_boundaries` and `native_rust_highlighting_clears_removed_macro_styles` with the legacy opt-in off/on. Standalone Component jiff lock remains a separate owner decision. | macOS/Linux/Windows, shared editor folding and syntax. The historical G5 workload is macOS | no |
| 51 | `patches/approved/fast/gpui-bidi-wrapped-rows-v1-fast.patch` | `735cecf4196f2349d06fbcf4c6e51161a5a000b22bb449fb42e6a879c047a804` | **OWNED-REPLACEMENT** | Owned `WindowTextSystem` returns native wrapped rows. Tests assert both caret affinity and direct click stay on the painted row at `crates/rustui/tests/gpui_bidi_cluster_controls.rs:223–269` and Linux links follow those rows at `:274–362`. | `native_wrapped_rows_use_row_local_caret_geometry` and the PC-3 foundation Linux/Windows job excerpts. Shared deferred bidi proof OWED. | macOS/Linux/Windows, CoreText/Cosmic/DirectWrite | no |
| 54 | `patches/approved/kit09/gpui-bidi-input-hit-v1-kit08-kit09.patch` | `64654d688c12d7842d7d25e245ae161c2ea3ddf5d91a577c4f1d38cfbbd7e4c3` | **OWNED-REPLACEMENT** | Owned native mixed-text hit testing is checked at two interior samples of each cluster at `crates/rustui/tests/gpui_bidi_cluster_controls.rs:29–74`. Three mixed strings are retested after calling the production tab expansion at `:198–219`. | `directional_period_cache_coalescing_and_tabs`, including the archived Linux/Windows exact test lines. Deferred fallback proof OWED. | macOS/Linux/Windows, shared geometry and native shaping | no |
| 55 | `patches/approved/kit09/gpui-bidi-wrapped-rows-v1-kit08-kit09.patch` | `a26c3204a4c83914cbc52e5c977f9428e8699f40bb9e28c2befbf351a7efede9` | **OWNED-REPLACEMENT** | Owned native rows partition source byte ranges and map clicks to painted clusters at `crates/rustui/tests/gpui_bidi_cluster_controls.rs:425–454`. Caret placement remains row-local at `:223–269`. | `native_soft_rows_partition_logical_source_without_splitting_clusters` and `native_wrapped_rows_use_row_local_caret_geometry`. Shared deferred bidi proof OWED. | macOS/Linux/Windows, CoreText/Cosmic/DirectWrite | no |
| 59 | `patches/approved/v060-fast/gpui-fast-buffered-frame-recorder-v1-fast.patch` | `57ad488326b7885c3d64e735b4a2243164a0897c5307d82316c6e8b27a5f6dec` | **INTEGRATED** | Shared frame records retain their byte schema and use a C exit callback for buffered mode at `crates/rustui-gpui-fast/src/fast/frame_observation.rs:31–49, :195–210`, including GPUI's process-exit path. | `test_owned_frame_observer_and_display_sync_policy` checks legacy modes and exit flushing. The live buffered Lab emits all shared records after the end marker. **PROVEN ABSENT**. Phase-close evidence **ACCEPTED** ([shipping-binary proof, Adil, 13 Dec 2026](../IMPLEMENTATION-PLAN.md#pc-9-shipping-binary-evidence)). Enabled-observer timing **OWED**, non-blocking for phase close and required before performance use. | macOS/Linux/Windows, shared native recorder and process exit | no |
| 60 | `patches/approved/v060-fast/release-fast-workspace-format.patch` | `a438f132fa203b2fe0e2177ee40771940640190b715e5df1c1838142229c2bcf` | **OWNED-REPLACEMENT** | Restored the original two Apple fixtures from v0.6.0 byte-for-byte. Both [fixture references](#path-60-fixture-module-references) resolve and parse. The [approved trial](#path-60-apple-test-compilation) resolved offline. The test target failed to compile on missing fonts, CoreVideo imports and incompatible fixture APIs. | 0/17 executed in the private Apple target. The [owned workspace target](#path-60-owned-workspace-test-target) passed 18/18 with Metal readbacks. Adil accepted on 2026-12-14 at `e7617111225c62557d252da2fb27c1ecf5d47643`. Resolved on foundation. See the [PR #38 receipt](#path-60-owned-workspace-test-target) and the outstanding real-Metal release rerun. | macOS only, owned workspace test target | no |
| 61 | `patches/approved/v060-kit/release-kit-workspace-format.patch` | `61945fcdffa858b9f41eeaa62e973122a97b3693c24ffb0544d2283b6f83d860` | **INTEGRATED** | Pinned rustfmt reformats the five drifted live files only. All five formerly owned Zed-engine files moved byte-for-byte into `archive/pre-fast/crates/rustui-gpui/` in `58a92d5ebef9bd1d5861802d5431048554b8e9c7` under the [owner-approved Fast-only migration](../IMPLEMENTATION-PLAN.md#phase-1--r-latest-migration-owner-decision-latest-first). See R-LATEST-7 and L-0240. | Before/after pinned rustfmt outputs are identical by file. The five historical files are ARCH-REMOVAL evidence within this single INTEGRATED path. | macOS/Linux/Windows, formatting-only in shared Base and Component | no |

#### Path 39 functional evidence

The earlier release Lab smoke (`frame-observation`, arm64, Rust 1.100.1, executable `01234850…`) counted 360 hover events without inspecting layers. See `target/patch-closure-9/builds/manifest.json:3–10`, `check-observers.py:28–41,98–99` and `observer-correctness-final.log:55–57` under the same evidence root. The policy test in `crates/rustui-gpui-fast-macos/src/fast/display_sync.rs:27–38` ran via standalone pinned `rustc --edition 2024 --test` on macOS arm64 with a stub setter (`scripts/tests/test_f0_frame_recorder.py:89–107,130–134`). The override is opt-in and cached once. Without it the adapter leaves the layers alone (`display_sync.rs:5–20`, `window.rs:955–963,1704–1705`).

The [14 Dec decision](../IMPLEMENTATION-PLAN.md#path-39-phase-close-exception) uses the saved Playground binaries above and a separate [AppKit fixture](../../../apps/rustui-lab/tests/path39/layers.m) linked against Lab’s observer libraries. Under `target/patch-closure-9/path39-phase-close/`, `hosts.log:1–12,25–39` and `replay/normalized.tsv` cover the shipping check. `split.log:426–446` and `split/path39.off`, `split/path39.on` show the release features, native fullscreen bit and actual base and two overlay flags. The off control failed the experiment’s windowed and transition expectations and passed fullscreen. Enabling the override passed all three.

Run from the phase checkout with a fresh output directory on a Mac with a display.

```sh
CARGO_TARGET_DIR="$HOME/.cache/rustui-target" python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain python3 apps/rustui-lab/tests/path39/run.py target/path39-appkit
```

## Path 60 trial and quiet-Mac session

**Path 60 remains OUTSTANDING.** The approved trial repointed both recovered Apple fixture modules and temporarily selected vendored anyhow 1.0.104 in the Apple standalone lock. The pinned locked offline test command selected 17 exact fixture names from `rounded_clip_tests` and `x11_occluder_tests::tests`. Cargo stopped before compiling or running any of them. The Apple lock requires smallvec 1.16.6 for `smallvec = "^1.6"`, and vendor offers 1.16.5 and 1.16.3. Both trial edits were reverted. The previously recovered v0.6.0 fixtures remain in place.

The Path 60 status in this checkpoint is superseded by the [PR #38 foundation receipt](#path-60-owned-workspace-test-target).

The exact selectors, applied trial diff and unfiltered Cargo error are under `target/patch-closure-9/path-60-trial/`.

The frozen quiet-Mac session stopped at the first identical-build control's pre-warmup sample. The 10.008s sample showed **53.44%** background load on a single-core basis against the **30%** ceiling. The session verdict is **INCONCLUSIVE**. The script exited 1 before launching the Lab, so no control or off/on pair ran. The sample and stop record are under `target/patch-closure-9/quiet-session-1/`.

| Path | Matched pairs | Identical-build control | CPU and wall deltas | Status |
| --- | --- | --- | --- | --- |
| 35 | 0/5 | Not run | Unavailable | MEASUREMENT-OWED |
| 36 | 0/5 | Not run | Unavailable | MEASUREMENT-OWED |
| 38 | 0/5 | Not run | Unavailable | MEASUREMENT-OWED |
| 39 | 0/5 | Not run | Unavailable | MEASUREMENT-OWED |
| 42 | 0/5 | Not run | Unavailable | MEASUREMENT-OWED |
| 44 | 0/5 | Not run | Unavailable | MEASUREMENT-OWED |
| 45 | 0/5 | Not run | Unavailable | MEASUREMENT-OWED |
| 59 | 0/5 | Not run | Unavailable | MEASUREMENT-OWED |

#### Path 60 offline lock regeneration

**OUTSTANDING.** Offline regeneration stopped at the optional hdrhistogram 7 dependency in `crates/rustui-gpui-fast/Cargo.toml:164`. Vendor has no matching package. Cargo produced no regenerated lock and the full lock diff is empty (zero changed packages). The single locked test invocation selected all 17 exact names from `path-60-trial/expected-tests.txt` and stopped on the original anyhow pin before test execution. Neither fixture include edit was applied to the phase branch. The workspace lock and the complete vendor file-tree hashes matched before and after. Raw Cargo diagnostics, the lock diff and hashes are in `target/patch-closure-9/path-60-regen/`.

#### Second quiet-Mac session

The binaries, script, 37 repository inputs and comparison matrix verified. The five-minute background samples were 73.62%, 21.25%, 26.44% and 22.54%. The last three admitted the run at 21:40:49 UTC on 11 December. The first identical-build control warmup started at 20.52% background load. Its postflight reached 59.70% against the 30% ceiling. The script stopped **INCONCLUSIVE** before the first scored arm. The largest counted processes in that sample were bird (14.70%), WidgetRenderer_Activities (8.14%) and fileproviderd (6.16%). The raw samples and stop record are in `target/patch-closure-9/quiet-session-2/`.

| Paths | Matched pairs per path | Median CPU / wall delta | Identical-build control | Disposition |
| --- | --- | --- | --- | --- |
| 35, 36, 38, 39, 42, 44, 45, 59 | 0/5 | Unavailable | Zero completed | MEASUREMENT-OWED |

#### Path 60 fixture module references

The two macOS Apple layer test module attributes at `crates/rustui-gpui-fast-apple/src/fast/layers/tests.rs:30` and `:1011` now point to the restored local fixtures, which match v0.6.0 byte for byte. The same focused check first reported both legacy paths missing, then resolved and parsed both fixtures with pinned rustfmt. The whole test module also passed pinned `rustfmt --check`. Path 60 remains **OUTSTANDING**. The 17 private fixture tests still require compilation and execution. Evidence is under `target/patch-closure-9/path-60-fixture-references/`.

The Path 60 status in this checkpoint is superseded by the [PR #38 foundation receipt](#path-60-owned-workspace-test-target).

#### Path 60 owned disposable harness

**OUTSTANDING — harness setup.** Apple’s `test-support` forwards to Fast for the fixture’s `gpui::TestAppContext` (`crates/rustui-gpui-fast-apple/Cargo.toml:44–51,58–62` and `src/fast/layers/fixtures/rounded_clip.rs:10–11` in that crate). The single [locked offline attempt](../IMPLEMENTATION-PLAN.md#dependency-decisions-for-adil-at-phase-close) failed before compilation. Cargo could not resolve `gpui-fast` 0.1.20’s optional `hdrhistogram` 7 dependency (`crates/rustui-gpui-fast/Cargo.toml:72,164–167`). No version appears in the main lock or the 999 vendor package manifests. The original 17 names match the saved selector file, but no runner list exists to reconcile them against. No assertion ran and none of the 13 pixel tests produced Metal evidence.

The untracked evidence in `target/patch-closure-9/path-60-harness/` includes `pinned-vs-copy.tsv`, `copies.sha256`, `manifests.tsv`, `manifest.diff`, `resolution.log:19–22`, `blocker.txt` and the before/after isolation hashes. All 3,403 unchanged copies reverified, including the main lock. The harness left both SHA-256 values unchanged (`protected-before.txt` and `protected-after.txt`).

- Shared `Cargo.lock` — `8e51cbccce9ed9b1a5a651e4b42bd8f2fa96db3be0e86e4ec7b165d1d7fa3d39`
- Vendor tree (52,925 entries) — `99ce2a3f1f7abb4046009a2e48ba80669ac98637e4bd0289e5dec7e83b7ba7b0`

**Merge exception only (Adil, option A, 14 Dec 2026).** Path 60 remains **OUTSTANDING** after the PATCH-CLOSURE foundation merge and blocks R-LATEST-V and release. The resolver chain is `gpui-fast-apple` 0.1.20 → `gpui-fast` 0.1.20 → optional `hdrhistogram` 7. Updating the shared lock and adding the missing vendor package and any further dependencies require a separate owner decision. All 17 tests must still run and pass, with Metal evidence for the 13 pixel tests.

The Path 60 status in this checkpoint is superseded by the [PR #38 foundation receipt](#path-60-owned-workspace-test-target).

#### Path 60 offline vendor trial

**OUTSTANDING — dependency decision, 14 Dec 2026.** The isolated workspace at `target/path-60-trial/workspace/` used the foundation lock, an independent vendor copy and the owned Fast sources. Only the copied root manifest moved Apple from exclusions to members. The cached `hdrhistogram` 7.6.0 archive matched the Apple and Base pins (`crates/rustui-gpui-fast-apple/Cargo.lock:1631–1638` and `crates/rustui-gpui-base/Cargo.lock:3249–3256`). Fast disables its default features. The lock already contains vendored byteorder 1.5.0, num-traits 0.2.19, autocfg 1.5.1 and libm 0.2.16.

The Path 60 status in this checkpoint is superseded by the [PR #38 foundation receipt](#path-60-owned-workspace-test-target).

Pinned Cargo 1.100.1 resolved `cargo tree --offline -p gpui-fast-apple --features test-support,font-kit,runtime_shaders --edges normal,build,dev` under the native lock. The copied lock added one package and retained all 854 existing versions and checksums. It added two dependencies to `gpui-fast` 0.1.20, `hdrhistogram` and `criterion`. Criterion 0.8.2 is already locked and vendored. Fast declares it separately under `bench-support` (`crates/rustui-gpui-fast/Cargo.toml:51–55,72,123–126,164–167`). Neither optional package appears in the selected tree.

Stopped at the additional Criterion dependency before compiling or running any test. No Metal evidence or shipping graph comparison. The shared lock and vendor hashes still match the [original harness](#path-60-owned-disposable-harness). See `target/path-60-trial/` for `provenance.log`, `manifest.diff`, `resolve-tree.txt`, `trial-lock.diff` and `isolated.txt`.

#### Path 60 Apple test compilation

**OUTSTANDING — test setup, 14 Dec 2026.** Adil approved the Fast → Criterion 0.8.2 dependency in the disposable lock. With that lock unchanged, pinned Cargo 1.100.1 ran `cargo test --offline --locked -p gpui-fast-apple --lib --features test-support,font-kit,runtime_shaders --no-run --message-format=json-render-diagnostics` under the native lock. Resolution succeeded. Compilation exited 101 with 14 errors before any assertion ran.

The Path 60 status in this checkpoint is superseded by the [PR #38 foundation receipt](#path-60-owned-workspace-test-target).

The following locations are relative to `crates/rustui-gpui-fast-apple/src/`. Diagnostics are in `target/path-60-trial/continuation/trial-build.log`.

- Lines 529–560 — five missing font includes. The first is `fast/color_bitmap_fonts.rs:51` (`SbixTest.ttf`). The others are `fast/font_fallbacks.rs:95,97` and `text_system.rs:1001–1003,1122` (Lilex and IBM Plex Sans). The three files are absent from the referenced locations in both the checkout and the copy.
- Lines 562–580 — `metal_renderer.rs:2008–2009` imports the CoreVideo pixel-buffer lock flags and lock/unlock functions. The resolved `objc2-core-video` 0.3.2 features in `trial-build.jsonl` omit `CVBase`, required by `vendor/objc2-core-video-0.3.2/src/generated/CVPixelBuffer.rs:221–224,742–748,762–768`.
- Lines 591–650 — `fast/layers/fixtures/rounded_clip.rs:485,518,542` calls the unavailable `gpui::Path::new`. In `fast/layers/fixtures/occluders.rs:31,167–169`, painted path bounds are private, the content mask is a method, and the shadow fields and inset type differ.

No runner was available for name reconciliation. **0/17 ran**, with no Metal evidence for the 13 pixel tests. No product assertion failed. The trial stopped before testing the lock without Criterion or comparing shipping graphs. The shared lock and vendor tree still match the [original hashes](#path-60-owned-disposable-harness) (`continuation/isolated-after.txt`).

#### Path 60 owned workspace test target

**OWNED-REPLACEMENT.** Adil accepted the replacement evidence on 2026-12-14 at `e7617111225c62557d252da2fb27c1ecf5d47643`. [PR #38](https://github.com/abouzoubaa/rustui2/pull/38) merged into foundation at `1b1f86d24c9d95100cc6c52a640b6512cfb50798` with parents `74962b2a` and `d1f07a24`. [Post-merge CI 49335933404](https://github.com/abouzoubaa/rustui2/actions/runs/49335933404) passed on hosted macOS Source, Linux and Windows, with $0 NoMac spend. Path 60 is resolved on foundation. The 18/18 real-Metal `path_60_coverage` rerun remains required before release. The [PATH-60-B mapping](../../../target/patch-closure-9/path-60-coverage/MAPPING.md) identifies 16 equivalent cases and the palette footer gap. The macOS-only [`path_60_coverage`](../../../crates/rustui/tests/path_60_coverage.rs) target reuses the 13 tracked Fast pixel tests unchanged. Its [four occluder tests](../../../crates/rustui/tests/path_60_coverage/occluders.rs) mirror the mapped Linux fixture’s geometry calculation, inputs and expectations in test code. The added historical palette test preserves the original scene and corner checks and checks `(32,63)` for `[0,128,0,255]`.

Run `python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test -p rustui --test path_60_coverage --locked --offline -- --test-threads=1 --nocapture`. All 18 passed locally with zero ignored and zero filtered. The Apple M1 Max produced 15 readbacks across 14 tests. Source CI checks and lints all targets. Its test commands select other integration targets. Build and run logs are in `target/patch-closure-9/path-60-owned-target/`.

The Apple standalone lock is out of sync with the vendor tree (known example: anyhow 1.0.105 locked vs 1.0.104 vendored). Full resolution was not checked. Before release, the command above must pass 18/18 on real Metal with zero ignored and zero filtered. R-LATEST-V remains open.

## R-LATEST-V API and consumer receipt

The 14 Dec 2026 checks used macOS arm64 and the exact `1b1f86d24c9d95100cc6c52a640b6512cfb50798` code, from the docs-only checkout `2397a6e1b00f0e2e54d7f661b29bb03df2a8e64a`. Raw logs, command files and exit statuses are in `target/api-consumer-check/`. All Cargo checks used locked, offline inputs.

- **Public API PASS.** Under the native lock, `scripts/public-api-snapshot.sh --gate` exited 0 with an empty diff against the committed RustUI baseline. The script selected `cargo-public-api` 0.52.0 and `nightly-2026-09-01`. See `api-gate-pinned.log`.
- **Internal report generated.** Under the native lock, `scripts/public-api-snapshot.sh --report "$PWD/target/api-consumer-check/api-report.txt"` exited 0. The exact item diff is in `api-report.txt`. Four internal snapshots differ. Kit Assets had no entries in the report. The public RustUI baseline is checked in gate mode. No baseline was changed. The [part 1 explanations](public-api/EXPLANATIONS.md) cite the causes of all 82 changed pairs and index 7,033 additions and 1,041 removals by snapshot and public module. [Part 2](public-api/EXPLANATIONS.md#part-2--kit) assigns each Kit addition and removal to a verified cause or lists it as UNEXPLAINED, with reachable items flagged for review. The [Kit consumer review](public-api/EXPLANATIONS.md#kit-consumer-review) lists 44 removals and 49 changed signatures and groups 2,141 additions through `rustui::gpui_component`, retained through U-2. The [pristine comparison](public-api/EXPLANATIONS.md#kit-upstream-origin-check) produced both 0.9.1 listings. Offline resolution of 0.12.0 lacked locked `wry` 0.57.3. Kit attribution remains at 742 explained and 3,350 UNEXPLAINED additions and removals. The [Fast consumer review](public-api/EXPLANATIONS.md#fast-consumer-review) lists 868 removal and 20 changed-pair occurrences across both snapshots, plus 3,114 additions. Of 16 extra test-support occurrences, 15 are absent from default and one repeats an existing impl. The [offline inventory](public-api/EXPLANATIONS.md#fast-upstream-origin-and-kit-retry) confirms that both Fast tags lack the pinned `async-process` revision locally and the Kit retry still lacks `wry 0.57.3`. No new listings were built. All 3,982 Fast additions and removals remain UNEXPLAINED. The API review stays open. See [PR #40 owner decisions](#pr-40-owner-decisions) for the later usage dispositions.

| Snapshot | Changed pairs | Added | Removed |
|---|---:|---:|---:|
| `gpui-base-fast` | 45 | 2920 | 155 |
| `gpui-component-fast-rust` | 17 | 999 | 18 |
| `gpui-fast-default` | 10 | 1550 | 433 |
| `gpui-fast-test-support` | 10 | 1564 | 435 |

| Consumer check | Result | Evidence |
|---|---|---|
| Default features, release compile check | **PASSED** | `python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo check --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline` using Rust 1.100.1. See `consumer-release-check.log`. |
| Fresh external workspace, default features | **FAILED → PASSED** | Both runs used a new directory from `create-local.py` and the documented `scripts/cargo-headstart build --profile headstart --locked --offline` on macOS arm64. The original receipt failed on the Kit 0.9 postimage for `completion_menu.rs`; the before reproduction reported `text/style.rs` in the same catalog check. After the [launcher dispatch fix](../../../scripts/cargo-headstart#L127), locked Cargo metadata selected the owned Kit 0.12.0 source, its existing provenance verifier passed, and Headstart built the consumer (exit 0). See `target/api-consumer-check/consumer-fresh-build.log` and `target/headstart-dispatch-fix/{before,after}.log`. |
| Tracked composition example, build evidence | **PASSED** | `python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo check -p rustui --example view_composition --profile headstart --locked --offline`. The two stack macros compiled. External composition assertions did not run. See `view-composition-example.log`. |
| Comprehensive LEDGER-3 external assertions at `1b1f86d2` | **OPEN** | The [137-case inventory](public-api/CONSUMER-CASES.md) describes a future consumer test crate. One typed use (PATH-003) passed in the tracked release compile check. The other 136 cases lack a runnable external assertion for their full requirement. The Kit initializer assignment and component macro compiled in the tracked example. The invocation, dispatch and explicit test-support assertions remain unverified. See `CONSUMER-RESULTS.md` for each case. |
| LEDGER-3 pilot, 15 Dec 2026 | **LOCAL PASS for 3 cases · OPEN overall** | [Cases and exact commands](public-api/CONSUMER-CASES.md#external-consumer-pilot). On macOS arm64, PATH-007 preserved bounds, MACRO-001 mounted a text label and MACRO-002 dispatched the generated counter action. The tracked and freshly generated consumers both passed with the existing lock. PATH-003 remains a compile control. Runtime coverage of the other 136 went from 0 to 3, leaving 133 unverified. CI does not select these tests. |
| LEDGER-3 batch 1, 15 Dec 2026 | **LOCAL PASS for 10 new cases · OPEN overall** | [Planning for 133 cases](public-api/CONSUMER-CASES.md#batch-1-planning) and [commands, assertions and limits](public-api/CONSUMER-CASES.md#batch-1-results). On macOS arm64, PATH-017, 018, 055, 065–069, 072 and 073 passed. PATH-072 passed individually after correcting the test borrow. PATH-003 and the three pilot cases passed again. Local runtime coverage rose from 3/136 to 13/136, leaving 123 unverified. |
| LEDGER-3 batch 2, 15 Dec 2026 | **LOCAL PASS for 10 new cases · OPEN overall** | [Commands, cases and limits](public-api/CONSUMER-CASES.md#batch-2-results). PATH-004, PATH-027–030, PATH-037, PATH-039, PATH-079 and PATH-083–084 passed on macOS arm64. From `ddcf1b7b` to batch 2, default went from 8/8 to 15/15 and test-support from 5/5 to 8/8. Both full runs had zero ignored or filtered. PATH-003 passed separately both times. Coverage rose from 13/136 to 23/136, leaving 113 unverified. |
| LEDGER-3 batch 3, 15 Dec 2026 | **LOCAL PASS for 10 new cases · OPEN overall** | [Commands, assertions and limits](public-api/CONSUMER-CASES.md#batch-3-results). PATH-024, 033, 057, 059, 061, 062, 070, 076, 081 and 082 passed on macOS arm64. The default suite grew from 15/15 to 21/21 and test support from 8/8 to 12/12. Both full runs had zero ignored or filtered. PATH-003 passed separately both times. Coverage rose from 23/136 to 33/136, leaving 103 unverified. |
| LEDGER-3 batch 4, 15 Dec 2026 | **LOCAL PASS for 10 new cases · OPEN overall** | [Commands, assertions and limits](public-api/CONSUMER-CASES.md#batch-4-results). PATH-060, TYPE-001/002/004/008/040/041/049 and MACRO-003/004 passed on macOS arm64. Default grew from 21/21 to 22/22 and test support from 12/12 to 21/21. Both full runs had zero ignored or filtered. PATH-003 passed both times. Coverage rose from 33/136 to 43/136, leaving 93 unverified. PATH-061 covered the macOS branch only. Its Linux and Windows disabled defaults remain unverified. |
| LEDGER-3 batch 5, 15 Dec 2026 | **LOCAL PASS for five inventory entries · OPEN overall** | [Commands and shared startup test](public-api/CONSUMER-CASES.md#batch-5-results). TYPE-005/006/007/009/010 share one passing assertion. Default remained 22/22 and test support rose from 21/21 to 22/22. Both full runs had zero ignored or filtered and PATH-003 passed separately. The [runtime set](public-api/CONSUMER-CASES.md#runtime-set-summary) covers 48/136 entries and 39 distinct behaviors locally on macOS arm64, with 88 open. No CI job compiles or runs the consumer test targets. |

The PR #39 correction preserves Cargo's stdout and routes `--offline` and `--frozen` builds to local-only verification of the pinned Git imports and mirrors. Missing local proof fails the build. The documented fresh consumer build passed under `sandbox-exec` with `(deny network*)`, an empty Cargo home and an empty registry proof cache. The network control failed with EPERM. All 641 stdout lines of the separate JSON build parsed, and Cargo reported success. Logs and the sandbox profile are in `target/headstart-pr-fix/`.

The full archive verifier remains the default for [Source release verification](../../../scripts/verify-release.sh#L28) and for [native release preflight](../../../scripts/check_native_release.py#L16), which [Source CI invokes](../../../.github/workflows/ci.yml#L169). The full path still authenticates the registry archive SHA-256 and compares the archived file contents and modes to the pinned vendor parent.

**R-LATEST-V remains open.** The receipt covers macOS arm64. The 35 historical Base cases remain [open and unverified](KNOWN-FAILURES.md#base-dependency-work-parked).

## PR #39 foundation receipt

[PR #39](https://github.com/abouzoubaa/rustui2/pull/39) merged into `r-latest-foundation` at `556d7f253d2ebfb9ee4ef51b65051c6c85a077bc` with parents `1b1f86d2` and `b84f38fe`. On [push run 49383936991](https://github.com/abouzoubaa/rustui2/actions/runs/49383936991), [attempt 1 Source](https://github.com/abouzoubaa/rustui2/actions/runs/49383936991/job/151989866215) was cancelled before GitHub assigned a hosted `macos-15` runner and ran 0 steps. [Attempt 2 Source](https://github.com/abouzoubaa/rustui2/actions/runs/49383936991/job/152006107987) passed on NoMac with the owner-approved exact foundation ref and merge SHA. The authorization variables were cleared on assignment. Linux and Windows passed. **NoMac charge UNVERIFIED.** Check the balance before any further paid run.

## Block2 active callback coverage

| Row B callback | Status | Evidence |
|---|---|---|
| AppKit sheet response | **PROVEN-LOCAL** | [The selected integration test](../../../crates/rustui/tests/rendering_parity.rs) opens a real sheet via the default `Window::prompt` route and uses AppKit `endSheet:returnCode:`. The [shipping callback](../../../crates/rustui-gpui-fast-macos/src/window.rs#L2362) delivered `1001` through the caller's one-shot receiver. The sheet and response share a five-second deadline, with a 15-second child-process watchdog. A temporary test-only change sent `1000` and failed against the `1001` expectation. The restored [check.sh selection](../../../scripts/check.sh#L35) passed locally on macOS arm64 with 26 rendering tests and 3 bidi hit tests, zero ignored or filtered. Raw logs are in `target/block2-appkit-test/`. Hosted execution has no receipt. |
| Metal buffer return | **ACTIVE-UNPROVEN** | [Metal pixel tests](../../../crates/rustui/tests/rendering_parity.rs#L425) exercise the [shipping completion callback](../../../crates/rustui-gpui-fast-apple/src/metal_renderer.rs#L748) indirectly. They have no direct assertion that the captured buffer returns to the pool. Adil parked the probe on 2026-12-14. |

**Row B remains OPEN.** The frozen D5 residual, the XCB export question, the historical Block replay release check and R-LATEST-V remain open.

## macOS release OSO strip attempt

- **Baseline `56515aa1`, local run `20261215T001747Z`.** R-AX-FOCUS, R-FMT-WORKSPACE and R-APPLE-CLIP-FIXTURE each passed locally. Full native release exited 1 at the executable checkout-path gate. Five path occurrences matched `N_OSO` entries for `alloc`, `core`, `hashbrown`, `panic_unwind` and `std` link objects. Evidence is in `target/release-macos-local/20261215T001747Z/`.
- **Local rerun `20261215T004544Z`, FAIL.** Adil approved adding `CARGO_PROFILE_RELEASE_STRIP=debuginfo` only to the macOS release build on 2026-12-15. The path check and other platform commands stayed unchanged. Cargo marked the release executable fresh. Its SHA-256 matched the preserved baseline (`83d26b650244e19aabb5c28dac530eed6df612d6cade78fff7f4084352c91e5e`), with five checkout-path matches, 13 OSO entries, and identical `__TEXT,__text` bytes and named text symbols. This was artifact reuse, so a newly linked binary with stripping remains unverified. The script stopped at the same checkout-path gate before packaging. Evidence is in `target/release-oso-fix/20261215T004544Z/`.
- Retained function names support name-level backtraces. Neither run produced a dSYM or proved source-line crash symbolication. Both runs selected zero doctests, which provide zero coverage. Full native release and R-LATEST-V remain open.
- Commit `839d7dea` reformatted 17 import-derived files. Their changes in that commit are confined to rustfmt output covering whitespace, punctuation and declaration order.

## macOS release with a stripped copy

- **PASS-LOCAL**, one `verify-release.sh macos` run on 2026-12-15, exit 0. Linker `N_OSO` entries survived the default Cargo strip. The owner-approved macOS recipe reverts `16b525bd`'s explicit profile override and uses [a private strip and verification step](../../../scripts/verify-release.sh#L179). The existing path check and the packager use the same stripped file. The gate, Linux and Windows release commands, and Cargo's own binary stayed unchanged.
- Cargo's artifact SHA-256 was `83d26b650244e19aabb5c28dac530eed6df612d6cade78fff7f4084352c91e5e` before and after. The staged and packaged executable SHA-256 values both equal `b594cd9c891bf3c395009dfcc8781b40afc19dd1757e064ebb8631b7676a881c`. Both have zero checkout-path matches and zero OSO entries. The 40,272 named text symbols and all 25,142,760 bytes of `__TEXT,__text` match the preserved reference. The stripped copy was 46,630,608 bytes and passed strict ad hoc signature verification before packaging.
- The staged executable retains name-level backtraces. There is no dSYM. Distribution signing follows stripping and is outside this receipt. A separate strict verification of the executable inside the app reported `code has no resources but signature indicates they must be present`. The packaged executable is byte-identical to the verified copy. The existing release recipe does not sign the whole app.
- Native focus and formatting passed. Both window classes reported the named `AXTextField`. Rustfmt reported no missing Apple fixture. The doctest command exited 0 with zero tests and provides zero doctest coverage. Historic Block replay remains separate. This local pass leaves integration-head validation and R-LATEST-V open.
- Logs, step durations and comparison proof are in `target/release-oso-strip/20261215T010152Z/`. Packaging created only the fresh `RustUI Playground.app` in that directory. Existing bundle snapshots matched before and after.

## macOS packaged app signing receipt

**NOT signing-qualified.** Both results are local to the macOS release run `20261215T010152Z` recorded above.

| Verification | Result | Local evidence |
|---|---|---|
| Strict ad hoc verification of the staged stripped executable | **PASS-LOCAL**. `codesign --verify --strict` returned 0. | `target/release-oso-strip/20261215T010152Z/stripped.codesign.log` |
| Strict verification in the packaged app's bundle context | **FAIL**. The diagnostic was `code has no resources but signature indicates they must be present`. | `target/release-oso-strip/20261215T010152Z/packaged.codesign.log` |

The staged and packaged executables have the same SHA-256, `b594cd9c891bf3c395009dfcc8781b40afc19dd1757e064ebb8631b7676a881c`. This signing status leaves the local release-script result as recorded and leaves final validation open. Owning gate: not yet determined.

## PR 40 owner decisions

**Corrected option A · Adil, 2026-12-15 · PR #40 only · Fast 0.1.20 / Kit 0.12.0.** This supersedes the API-B-6 dispositions below for the saved comparison through `rustui::gpui` and `rustui::gpui_component`.

- **D1-GUIDED** keeps 381 tested source incompatibilities with [migration actions](public-api/PR40-MIGRATION.md). One replacement is compile-verified (EVIDENCED) and 380 suggestions are UNTESTED. Count each IntoElement conflict once. No shims.
- **CARRIED** includes the other 88 D1 tested failures and all 51 D2 failures (derived, not tested, default PathId/PathVertex). These [139 usages](public-api/PR40-MIGRATION.md#migration-guidance-owed-carried-open-for-r-latest-v) retain their IDs and failure evidence. Migration guidance is owed for each. Together with 109 originally OPEN usages they make **248 carried usages**.
- **D3** keeps [three separate silent-switch notes](public-api/PR40-MIGRATION.md#silent-switches) for `text_scale_factor`, `as_bool` and `row_count`. The three untested actions are separate from D1. Compiler resolution changed. API-B-5 found zero affected RustUI callers. No renames or runtime-equivalence claim.

The [742 usages](public-api/PR40-MAPPING.md#api-b-7-corrected-option-a) also include 110 other passes with no decision. Count the 78 report-row proofs separately. The [248 usages and 267 addition groups](KNOWN-FAILURES.md#pr-40-unverified-api-blockers) remain OPEN, UNVERIFIED and **block closing R-LATEST-V**. There is no standing waiver. New or unmatched final-head differences stay OPEN under [IP line 126](../IMPLEMENTATION-PLAN.md?plain=1#L126). Chorus is out of scope. PR #40 is on hold. No merge is approved.

### Historical API-B-6 decisions (superseded by corrected option A)

```text
Owner decisions (Adil, 2026-12-15, PR #40 ONLY, Fast 0.1.20 / Kit 0.12.0 upgrade):
D1 — the 469 tested failing usage probes are accepted as source-incompatible changes of rustui::gpui /
     rustui::gpui_component, each with a documented migration action. IntoElement conflicts count once. No shims.
D2 — the 51 derived failures (E0425 on PathId/PathVertex, default configuration) are accepted on the same
     terms, labelled "derived, not tested", recorded separately from D1.
D3 — the 3 silent switches (text_scale_factor, as_bool, row_count) are each documented individually. No
     renames. Compiler-proven switch; 0 affected RustUI callers (API-B-5); runtime impact not proven.
D4 — exception for this PR only: the 109 OPEN usages and the 267 addition groups with no conflict found
     are carried forward as named items, UNVERIFIED, and still block closing R-LATEST-V.
Scope limits: not a general rule; no later PRs; doesn't cover any new or unmatched difference in the
final-head report (those stay OPEN under IP:126). Chorus out of scope. No merge approved; PR #40 on hold.
```
