# Native rendering and frame scheduling

## R-LATEST-3 combined measurement

The scheduling build uses Fast 0.1.20’s NSView CADisplayLink and retains the CVDisplayLink fallback below macOS 14. Both release executables draw the same 1200 × 800-point G0 window at 2× scale through their GPUI Fast Metal renderer. One 120 Hz display was online, with AC power and no competing Lab or measurement session. Both arms requested the shipping G5 profile, Metal display sync, damage off, native input and buffered logging. The [observer](../../../scripts/perf/renderer_present_probe.m) was identical in the two detached builds. It captures drawable callbacks and layer sync independently from display refresh callbacks. Skipped drawables have a callback and zero presented time.

| Build | Submitted / callbacks | Shown | Synced | Unobserved | Observed violations | Maximum offset |
|---|---:|---:|---:|---:|---:|---:|
| v0.6.0 | 1859 / 1859 | 1857 | 1857 | 0 (0%) | 0 | 0.0325 ms |
| Fast 0.1.20 + G5 | 1866 / 1866 | 1864 | 1864 | 0 (0%) | 0 | 0.0326 ms |

The frozen release source was v0.6.0 and `ed18ea883212b0ac3b8fb322c00d5741266ab1bd`. The tag executable’s SHA-256 was `8aae44f31e3d5f48cb590b0470595d280312c1020c36e98cfcfe36bd25a233aa` and the scheduling executable’s was `267553751fabac3beae47066230f376a25ebf3a3a51cc49c94a02620cb1fda5a`. The common instrumentation and build command are described under [round 2 qualification](#round-2-qualification). Six focused tests cover the qualifying boundary, live layer flags, missing callbacks and off-phase presentations both inside and outside independently identified gaps. Raw probes, block counters, executable receipts and host-load readings are retained locally in `.git/r-latest-3/`.

### Identical-binary scroll control

Ten alternating A/A slots used the exact v0.6.0 executable in both arms. The deciding metric was retired instructions per scroll operation. Only slots 4 and 5 met the background ceiling (30% of one core) and balance limit (5 percentage points).

| Slot | Background A / B | Qualified change in instructions per operation |
|---|---:|---|
| 01 | 39.38% / 47.07% | Rejected for background load or imbalance |
| 02 | 26.99% / 126.31% | Rejected for background load or imbalance |
| 03 | 42.00% / 42.83% | Rejected for background load or imbalance |
| 04 | 27.71% / 27.97% | -0.52% |
| 05 | 25.43% / 25.95% | -0.13% |
| 06 | 31.70% / 27.62% | Rejected for background load or imbalance |
| 07 | 70.69% / 32.51% | Rejected for background load or imbalance |
| 08 | 42.53% / 43.46% | Rejected for background load or imbalance |
| 09 | 53.12% / 105.61% | Rejected for background load or imbalance |
| 10 | 33.74% / 41.66% | Rejected for background load or imbalance |

The first scheduled retry stopped in slot 1 arm A. The capture delivered all 1,909 callbacks with both live layer-sync flags enabled. Of the 1,906 shown drawables, **1,901 matched, one was unobserved (0.0525%) and four failed**. The observer recorded 2,700 refresh callbacks and bracketed the block. Drawable 961 fell inside an independently established gap. For drawables 1404–1407 the intervals failed the independent 120 Hz flank condition. Their nearest observed refreshes were 11.2170, 5.4495, 8.3070 and 6.1523 ms away, above the 1 ms tolerance. The probe is retained under `.git/r-latest-3/pairs-scroll-tag/01-2-A/observer.txt` (SHA-256 `ccb2cf85631490d3cd5866df2206b222879cbfd28e66beb813b31d5a74536864`).

**A/A did not qualify.** Two qualifying slots had changes of −0.52% and −0.13%. Eight are required. The retry’s observed violations stopped capture immediately. The branch A/A, five matched pairs and per-scene GPU time, energy, work counts and input-to-display medians remain unmeasured. No whole-app verdict or individual ledger closure follows. The ±3% limits and 14.4 ms typing-to-screen median remain blocking. Levien shadows await the owner’s visual decision.

## Measurement ledger, 3 December 2026

The A/A control is **inconclusive**. Zero pairs qualified. There is no GPU-time, energy or work-count verdict for any rendering area in this batch.

| Control input | Observation |
| --- | --- |
| Source | Detached v0.6.0, b9a7a5040188eb7ff44677c3e7476fdb8022e594, locked offline release Lab with p2-motion-diagnostics |
| Frozen Lab / feeder | SHA-256 2309caec9e73b115f7f8643a0c13ebb47b0ffe010f58f0b1656f717ce50d148f / 8ec0491b62bd7d692187aa59357016bea197b1ab46732c3bcfe5ce3df575d164 |
| Native helper | SHA-256 a393c3c89b38c7ac03401f0a162c6d0e799c420802504253e208e18dc754b148 |
| Host and scene | No competing Lab, feeder or profiler at start. Internal display 3456 × 2234, 1728 × 1117 points at 120 Hz. Scroll warmup 1200 × 800 points at 2×. |
| Control | Tagged `scripts/perf/run_p2_refresh_slots.py`, `compare_blocks(..., "scroll", True, ...)`, frozen tag binary for both arms. `capture` rejected the first warmup because the required Metal-layer display-sync records were absent. Frame and input logs alone cannot establish continuous display sync. |
| Energy | Process energy counters were available. System power sampling required interactive sudo. Neither yielded a scored paired energy baseline. |

Timing captures stopped at the control. Qualification requires a way to observe continuous display sync on the baseline while preserving the measurement protocol. A warmup, a pixel assertion and an upstream benchmark each answer different questions. None supplies the missing paired comparison under [the measurement rules](../../perf/MEASUREMENT_RULES.md).


## Round 2 qualification

The whole-renderer comparison uses the same G0 scene on v0.6.0 and the foundation. The built-in 3456 × 2234 display reported 1728 × 1117 points at 120 Hz. No other Lab, feeder, Instruments recording or power sampler was running at preflight. Per-area acceptance requires holding the rest of the renderer fixed and varying one area at a time. The native clipping, batching, rounded split, sort, list-layer and scene-reuse fixtures establish behavior. None alone isolates a performance change. Stage G damage and scroll shift have separate switches. An isolated shift comparison must hold retained drawing enabled in both arms.

Metal System Trace could not start the tagged process. Xcode reported `DTServiceHubClient Code=1`; the exported trace had duration zero and contained no processes, tracks or event tables. The fallback uses a single [measurement-only Metal observer](../../../scripts/perf/renderer_present_probe.m) and identical [call sites added to two detached worktrees](../../../scripts/perf/instrument_renderer_worktree.py). The unscored runs used the pinned Rust 1.100.1 release build. Both trees have the same eight added lines at Metal submission and the same three lines at the G0 boundaries. Only the two disposable release binaries link the observer. Both read the drawable’s actual layer at submission and in its presentation callback. The callback supplies Metal’s on-screen `presentedTime`. A display link on the single online screen independently records its current frame `timestamp`. It keeps the system refresh rate. The comparison excludes predicted target times and treats a zero presentation timestamp as a skipped drawable.

The [qualification check](../../../scripts/perf/renderer_sync_evidence.py) requires the correct display, a valid 1200 × 800-point workload at 2×, a callback and enabled synchronization for every submitted drawable in the block, and display samples bracketing the block. Each shown drawable must match an observed display timestamp within 1.0 ms, fixed before capture (one eighth of a 120 Hz interval is 1.04 ms). Synthetic negative controls exercise a disabled layer, missing display coverage and an out-of-phase presentation. Qualified timing also requires the independent A/A controls.

Both 20-second G0 scroll warmups completed. Metal delivered a presentation callback for every submission. The independent display records bracketed both windows. A zero `presentedTime` accounts for each skipped drawable.

| Build | Live sync enabled at submit and callback | Shown | Skipped | Within 1.0 ms of an observed display frame | Largest separation | Proof |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| v0.6.0 | 1,876 / 1,876 | 1,873 | 3 | 1,873 / 1,873 | 0.033 ms | Passed |
| Foundation 96e3c78e | 2,392 / 2,392 | 2,390 | 2 | 2,388 / 2,390 | 8.312 ms | Incomplete |

Two foundation presentations fell within the same 18.632 ms gap between display callbacks. The surrounding Core Animation host timestamps were 898995.175787000 s and 898995.194418792 s. Drawable 12 appeared at 898995.184098792 s (8.312 ms from its nearest sample). Drawable 13 appeared at 898995.192432042 s (1.987 ms from its nearest sample). The on-screen times are 8.333 ms apart, but the independent observer recorded no intervening display timestamp. The evidence leaves synchronization of those two presentations unverified.

Measurement stopped at this prerequisite. Neither version entered A/A. There are zero matched A/B pairs. Whole-renderer results for idle, typing, hover, log, drag and scroll are unscored for GPU time, energy and work counts. The same holds for the composite acceptance scene. Each per-area result remains open: clipping, batching, depth and rounded split, primitive sort, list layers, scene reuse, Stage G damage and scroll shift. All 18 R-LATEST-2 ledger items remain unverified. The shadow images below still require owner review.

To reproduce the sync qualification, use detached worktrees outside the repository for `v0.6.0` and the foundation checkpoint. Use each checkout’s own lockfile and vendor configuration. Both versions run the ordinary G0 driver. The optional motion diagnostic on latest has an open coalescing query in [R-LATEST-3](KNOWN-FAILURES.md#mandatory-r-latest-3-release-source-acceptance). These commands use absolute paths in `repo`, `evidence` and `worktree`. Build the two shared libraries once, then run the second block in each checkout with a separate output directory.

```sh
xcrun clang -O2 -fobjc-arc -DP2_MOTION_DRIVER -dynamiclib "$repo/apps/latency-ref/native_input.m" \
  -framework AppKit -framework QuartzCore -framework CoreGraphics -o "$evidence/libG5Native.dylib"
xcrun clang -O2 -fobjc-arc -Wall -Wextra -Werror -dynamiclib "$repo/scripts/perf/renderer_present_probe.m" \
  -framework AppKit -framework CoreGraphics -framework QuartzCore -framework Metal -o "$evidence/observer.dylib"
```

```sh
python3 "$repo/scripts/perf/instrument_renderer_worktree.py" "$worktree"
cd "$worktree"
export CARGO_TARGET_DIR="$HOME/.cache/rustui-target"
"$repo/scripts/with-pinned-toolchain" cargo rustc --locked --offline --release -p rustui-lab --bin rustui-lab -- \
  -C "link-arg=-Wl,-needed_library,$evidence/libG5Native.dylib" -C "link-arg=-Wl,-needed_library,$evidence/observer.dylib"
cp "$CARGO_TARGET_DIR/release/rustui-lab" "$arm_dir/lab"
```

After both builds, start each frozen binary separately with the same display, no competing measurement or build, and a clean experiment environment. The built-in display ID was 1.

```sh
RUSTUI_G5_PROFILE=1 RUSTUI_DAMAGE=0 GPUI_FAST_NO_DISPLAY_SYNC=0 RUSTUI_L1_NATIVE=1 \
  RUSTUI_FRAME_LOG=buffered RUSTUI_RENDER_PROBE="$arm_dir/observer.txt" \
  "$arm_dir/lab" --g0-scene scroll --duration 20 > "$arm_dir/lab.log" 2>&1
python3 "$repo/scripts/perf/renderer_sync_evidence.py" "$arm_dir/observer.txt" "$arm_dir/lab.log" 1
```

## Native correctness

The same Rust test renders tagged and latest scenes through their actual Metal implementations at 2×. On the detached tag, the added integration fixtures use the existing gpui-fast-apple package as a macOS test dependency. The only lockfile change is the corresponding development edge. The tag’s renderer source and package versions are untouched. `metal_clip_overdraw_order_shadow_and_replay` checks the rounded corner, child clipping, the lower and upper quads, shadow falloff and every replayed pixel against a fresh paint. `metal_list_layers_match_independent_full_redraw_on_scroll` compares two independently rendered windows with layers enabled and disabled, checks the four visible row colors and the viewport boundary, and requires actual reuse of row construction on a scroll frame. List layers replay row operations into the frame.

| Area | Candidate | Behavioral evidence | Performance / disposition |
| --- | --- | --- | --- |
| Clipping | Fast 0.1.20 | Rounded-corner and overflow pixels | Unmeasured, open |
| Batching | Fast 0.1.20 | Cross-primitive ordering in the native pixel probe | Unmeasured, open |
| Depth-buffer overdraw and rounded-box split | Fast 0.1.20 | Opaque quad beneath the top rounded quad is visible only outside its coverage | Unmeasured, open |
| Levien shadows | Fast 0.1.20 | Monotone falloff in both themes. Pixel difference below requires owner review. | Unmeasured, open |
| Primitive sort | Fast 0.1.20 | Public batch order against an independent intersection model for 400 seeds × 5 frames per version, plus native pixel order and replay | Unmeasured, open |
| List layers | Fast and tagged renderer | Retained versus independent full-redraw row/viewport oracle | Unmeasured, open |
| Scene reuse | Fast and tagged renderer | Full scene replay versus fresh paint. A live Metal BGRA subregion upload changes the retained sprite without rebuilding the scene and matches a fresh draw. | Unmeasured, open |
| Stage G damage / scroll shift | RustUI L-0119–L-0125 | Tagged and latest native Metal proofs and 4,500 scroll frames on each renderer | Unmeasured, open |

The upstream `fast/tests/scene_order.rs::scenes_are_ordered_and_drawn_in_painting_order` fixture passed on both versions. It compares batch positions for every overlapping primitive in 2,000 seeded frames per renderer, including glyph sprites, flat layers and clipped quads. Each isolated native test crate re-exported the corresponding checkout’s `gpui` crate, included its unedited `src/fast/tests/scene_order.rs` as a test module, and used the checkout’s rand 0.9 dependency, lockfile and local overrides. Running the entire excluded Fast crate’s unit target separately remains blocked by absent test JPEG/fonts and `util_macros`, plus a missing `backend_rows` initializer in an interactive-text test. Those diagnostics do not come from the order fixture.

The following images come directly from the test. Each contains 65,536 pixels. In each theme 15,418 pixels differ, all inside the shadow region (inclusive device-pixel bounds x=14…225, y=120…255). The other pixels match. Upstream commit 07a7bd9a685ceee81c37ed15a2a66ee763454443 changed the shadow approximation. The owner’s visual decision is pending.

| Theme | v0.6.0 | Fast 0.1.20 |
| --- | --- | --- |
| Light | ![Tagged light](rendering/tag-light.png) | ![Latest light](rendering/latest-light.png) |
| Dark | ![Tagged dark](rendering/tag-dark.png) | ![Latest dark](rendering/latest-dark.png) |

## Historical fixtures and latest coverage

| Tagged check | Latest native check | Scope |
| --- | --- | --- |
| `bidi_single_line_pointer_hits_follow_visual_clusters` and `single_line_pointer_hit_uses_visual_bidi_clusters` | `mixed_direction_single_line_hits_follow_visual_clusters` | Eight positions around four visual clusters, caret edges and hit index on the one-row Fast wrapped layout. The plain CoreText path is tested separately below. |
| `backend_wrapped_rows_use_row_local_bidi_geometry_for_caret_and_hits` | `backend_wrapped_rows_use_row_local_bidi_geometry_for_caret_and_hits` | Both directional rows, caret placement, nearest hits and total height. |

The CI workflow selects the immutable v0.6.0 fixture for historical checks. Those later steps run only after earlier CI steps pass. The tagged core and A3-4a family proofs also passed locally during this ticket. Widget checks stay in their respective batches. The tagged `scripts/run_g3_metal_proofs.sh` passed nine native Metal proofs. Its scroll oracle compared 300 frames in each of 15 traces against independent full redraws, including declared scroll, reverse direction, momentum, fractional offsets, sticky content, nested viewports, disjoint updates and translucent overlays. The allocation proofs ran at all three retained target sizes.

L-0124’s native copy/clear proof also passes on Fast 0.1.20. The fullscreen copy preserves all four channels of every patterned BGRA texel. The scissored clear changes precisely the 11 × 7 rectangle, including transparent alpha. It uses a dedicated color-only pass because the upstream scene encoder clears a depth attachment. The shader proof runs with test support. The frame-mode suite below exercises live selection.

L-0121’s base damage planner also passes its native tests on 0.1.20. It uses the latest upstream tiled-path and shadow keys and falls back to a full draw for native-view holes. The tests exercise integral and fractional scrolls, paint-order inversions, duplicate primitives, dynamic inputs, atlas invalidation and independent observers of the actual Metal atlas. The deferred-layer replay test also preserves the two distinct scroll owners, revision IDs and exact source IDs through stable sorting.

L-0120’s scoped partial draw produces byte-identical output to a fresh full frame for hover, a disappearing caret, a moving rounded card, overlapping translucent content and interleaved tiled paths. Each case primes the target with the preceding scene, computes the dirty rectangle from both scenes, pre-fills it magenta and redraws through the real Metal scene encoder. Only its BGRA attachment is loaded. The Depth32Float attachment still clears to zero before the opaque prepass. The same policy used by a shipping window selects Partial in the native tests. Tiled paths use one depth-tested scene encoder. The scroll fixture separately changes a stripe and footer in two disjoint rectangles. Omitting the footer repair leaves its old pixel. Applying both scissored, magenta-prefilled passes matches the complete reference frame byte for byte.

`metal_texture_upload_updates_retained_scene_pixels` passes on both versions with a real eight-by-eight Metal texture. Updating its upper-left quadrant produces blue pixels there and preserves red in the untouched quadrant. Every pixel from the retained scene matches a fresh draw.

`core_text_plain_line_hits_and_caret_follow_visual_rtl_edges` exercises the unwrapped Fast API on a CoreText-shaped Hebrew line. Both the tag and latest return byte 4 at its left visual edge. The expected logical end is byte 6. The tagged Kit test passes on its historical backend. L-0102 tracks the plain Fast discrepancy separately from the two passing wrapped-layout fixtures.

L-0128’s FS2 allocator passed at 3456 × 2168, 5120 × 2880 and 6016 × 3384. Each test allocates two real private Metal textures, compares the charged bytes to their actual allocations, holds an in-flight reservation across target retirement and checks that the last release brings the window charge to zero. On both versions the full proof selects Retained, then Partial, at each size.

The L-0123 encoder shifts integral-scroll pixels between two retained textures, then repairs dirty rectangles through the normal depth-tested scene pass on the same command buffer. Six forward/reverse frames with a stationary stripe and footer matched every channel of independent full redraws. The backend rejects aliased textures and invalid rectangles. Both versions passed the full fifteen-trace policy oracle. Each trace compared 300 frames with independent whole draws. Both rejected a lying stable revision at pixel (46, 42), recovered after a resize or lost texture and returned to shifting. The window draw test counts real drawable acquisitions across Retained → Skip → Copy.

The integrated policy uses the current Fast renderer, including its tiled paths, depth attachment and clip compilation. GPU resources stay charged through completion. A native view, animated sprite, external surface or unsupported retained layer requires a whole draw. One ordered Metal command buffer encodes scroll copies and repairs. A separate verification command follows the primary submission. An injected mismatch disables only the affected window. The damage and shift switches keep their v0.6.0 opt-in defaults. L-0119–L-0125 and L-0128 remain open for measured acceptance.

L-0135 and L-0156 carry scoped editor damage into Kit 0.12.0. The actual editor paints 600 partial frames for each of edit, newline, paste, selection and caret movement. All 3,000 frames matched independently redrawn Metal frames on each version with `python3 scripts/test_g_r2e_editor_oracle.py`. The test uses the Kit editor, CoreText and the Metal renderer. Each text row keeps its revision only while the shaped glyphs, decorations, alignment and line height still match. Inline objects and visible whitespace use per-primitive damage. Structural edits declare the exposed tail. The tests establish pixel correctness with declared damage enabled. Paired performance acceptance remains open.

The L-0121 gradient fixture distinguishes sRGB and Oklab midpoint pixels on the tagged full renderer. On latest, changing only interpolation initially selected Copy and left stale color. The retained planner and tiled-path painter now reuse Fast’s own field-by-field tile background key. An sRGB-to-Oklab change on a quad and on a tiled path selects Partial and each magenta-prefilled result matches a fresh draw. The editor also rejects row reuse when foreground, background, underline, strikethrough or their byte boundary changes.

## Ledger coverage

| Item | Exercised behavior | Remaining gate |
| --- | --- | --- |
| L-0119–L-0125, L-0128 | Frame selection, partial draws, signatures, declared scrolling, blits, shaders, failure isolation and retained texture budgeting. | Matched timing, energy and work counts. |
| L-0129, L-0131 | The direct-policy, backoff and encoding proofs exercise mode changes. The order planner and 300-frame hover fixture distinguish disjoint and intersecting order inversions. | Matched comparisons. |
| L-0130 | On the tag each element’s flat and rounded paint identifies the same owner. The first 0.1.20 run lost the element of its split rounded quads. The fix keeps the diagnostic scope through batch emission. The test checks distinct owners and a distinct original paint index for every emitted piece. | Matched comparisons. |
| L-0132–L-0134 | `test_damage_cpu_budget` checks rounded-layer replay, fresh repaint at the same position, generational invalidation and signature reuse. | Matched comparisons. |
| L-0135, L-0156 | Real Kit editor declarations preserve editing, selection and caret pixels. | Matched comparisons. |
| L-0140, L-0147 | An identical skippable window frame avoids another drawable acquisition. A required-present frame acquires one. | The live late-drawable scheduler and G5 ordering are due in R-LATEST-3. |
| L-0152 | The Stage G planner tests retain their diagnostic witnesses. | Release scheduler tracing and paired observer-overhead evidence remain open. |

## Public API

The rustui gate passed with an empty diff. The [Fast and Kit report](public-api/reports/R-LATEST-2.txt) has 7,985 signature lines compared with v0.6.0. The [previous report and its ledger mapping](public-api/reports/R-LATEST-1.md) explain every entry except the following changes in this batch.

| Configuration | Change from R-LATEST-1 | Ledger |
| --- | --- | --- |
| Fast default and Fast test support | Restoring declared damage removes three entries from each configuration’s missing-item list: `Window::declare_damage_rect`, `Window::declared_damage_enabled` and `Window::paint_with_declared_damage`. The separate inherent implementation contributes one additional `impl gpui::Window` entry to each configuration. | L-0119, L-0135, L-0156 |
| Fast test support | Restoring `with_fast_present_required` removes one missing item. The window draw test exercises the required-present branch after an otherwise skippable frame. The live G5 scheduling tests remain due in R-LATEST-3. | L-0147 |
| Base, Component and Kit Assets | Their compared declarations are identical to the R-LATEST-1 report. | L-0201 |


The [R-LATEST-3 Fast and Kit report](public-api/reports/R-LATEST-3.txt) contains 7,975 lines. The rustui gate produced an empty diff. Compared with R-LATEST-2, thirteen historical Fast signatures returned in both configurations. Eight PlatformWindow hooks cover view selection, admission, restored demand and drawable availability. Five functions expose immediate scheduling scope, demand, suspension and native-layer deferral. L-0127, L-0138, L-0143 and L-0146 cover these changes. All other reported differences retain their prior ledger explanations.
