# R-LATEST-2 native rendering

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

## Native correctness

The same Rust test renders tagged and latest scenes through their actual Metal implementations at 2×. `metal_clip_overdraw_order_shadow_and_replay` checks the rounded corner, child clipping, the lower and upper quads, shadow falloff and every replayed pixel against a fresh paint. `metal_list_layers_match_independent_full_redraw_on_scroll` compares two independently rendered windows with layers enabled and disabled, checks the four visible row colors and the viewport boundary, and requires actual reuse of row construction on a scroll frame. List layers replay row operations into the frame.

| Area | Candidate | Behavioral evidence | Performance / disposition |
| --- | --- | --- | --- |
| Clipping | Fast 0.1.20 | Rounded-corner and overflow pixels | Unmeasured, open |
| Batching | Fast 0.1.20 | Cross-primitive ordering in the native pixel probe | Unmeasured, open |
| Depth-buffer overdraw and rounded-box split | Fast 0.1.20 | Opaque quad beneath the top rounded quad is visible only outside its coverage | Unmeasured, open |
| Levien shadows | Fast 0.1.20 | Monotone falloff in both themes. Pixel difference below requires owner review. | Unmeasured, open |
| Primitive sort | Fast 0.1.20 | Painter order at the overlap and byte equality after replay | Unmeasured, open |
| List layers | Fast and tagged renderer | Retained versus independent full-redraw row/viewport oracle | Unmeasured, open |
| Scene reuse | Fast and tagged renderer | Full scene replay versus fresh paint. A live Metal BGRA subregion upload changes the retained sprite without rebuilding the scene and matches a fresh draw. | Unmeasured, open |
| Stage G damage / scroll shift | RustUI L-0119–L-0125 | Tagged and latest native Metal proofs and 4,500 scroll frames on each renderer | Unmeasured, open |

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

The CI fixture still runs at v0.6.0. The tagged core and A3-4a family proofs passed. Widget checks stay in their respective batches. The tagged `scripts/run_g3_metal_proofs.sh` passed nine native Metal proofs. Its scroll oracle compared 300 frames in each of 15 traces against independent full redraws, including declared scroll, reverse direction, momentum, fractional offsets, sticky content, nested viewports, disjoint updates and translucent overlays. The allocation proofs ran at all three retained target sizes.

L-0124’s native copy/clear proof also passes on Fast 0.1.20. The fullscreen copy preserves all four channels of every patterned BGRA texel. The scissored clear changes precisely the 11 × 7 rectangle, including transparent alpha. It uses a dedicated color-only pass because the upstream scene encoder clears a depth attachment. The shader proof runs with test support. The frame-mode suite below exercises live selection.

L-0121’s base damage planner also passes its native tests on 0.1.20. It uses the latest upstream tiled-path and shadow keys and falls back to a full draw for native-view holes. The tests exercise integral and fractional scrolls, paint-order inversions, duplicate primitives, dynamic inputs, atlas invalidation and independent observers of the actual Metal atlas. The deferred-layer replay test also preserves the two distinct scroll owners, revision IDs and exact source IDs through stable sorting.

L-0120’s scoped partial draw produces byte-identical output to a fresh full frame for hover, a disappearing caret, a moving rounded card, overlapping translucent content and interleaved tiled paths. Each case primes the target with the preceding scene, computes the dirty rectangle from both scenes, pre-fills it magenta and redraws through the real Metal scene encoder. Only its BGRA attachment is loaded. The Depth32Float attachment still clears to zero before the opaque prepass. The same policy used by a shipping window selects Partial in the native tests. Tiled paths use one depth-tested scene encoder. Multi-rectangle scroll repairs separately require the scissor and magenta prefill on each pass.

`metal_texture_upload_updates_retained_scene_pixels` passes on both versions with a real eight-by-eight Metal texture. Updating its upper-left quadrant produces blue pixels there and preserves red in the untouched quadrant. Every pixel from the retained scene matches a fresh draw.

`core_text_plain_line_hits_and_caret_follow_visual_rtl_edges` exercises the unwrapped Fast API on a CoreText-shaped Hebrew line. Both the tag and latest return byte 4 at its left visual edge. The expected logical end is byte 6. The tagged Kit test passes on its historical backend. L-0102 tracks the plain Fast discrepancy separately from the two passing wrapped-layout fixtures.

L-0128’s FS2 allocator passed at 3456 × 2168, 5120 × 2880 and 6016 × 3384. Each test allocates two real private Metal textures, compares the charged bytes to their actual allocations, holds an in-flight reservation across target retirement and checks that the last release brings the window charge to zero. On both versions the full proof selects Retained, then Partial, at each size.

The L-0123 encoder shifts integral-scroll pixels between two retained textures, then repairs dirty rectangles through the normal depth-tested scene pass on the same command buffer. Six forward/reverse frames with a stationary stripe and footer matched every channel of independent full redraws. The backend rejects aliased textures and invalid rectangles. Both versions passed the full fifteen-trace policy oracle. Each trace compared 300 frames with independent whole draws. Both rejected a lying stable revision at pixel (46, 42), recovered after a resize or lost texture and returned to shifting. The window draw test counts real drawable acquisitions across Retained → Skip → Copy.

The integrated policy uses the current Fast renderer, including its tiled paths, depth attachment and clip compilation. GPU resources stay charged through completion. A native view, animated sprite, external surface or unsupported retained layer requires a whole draw. One ordered Metal command buffer encodes scroll copies and repairs. A separate verification command follows the primary submission. An injected mismatch disables only the affected window. The damage and shift switches keep their v0.6.0 opt-in defaults. L-0119–L-0125 and L-0128 remain open for measured acceptance.

L-0135 and L-0156 carry scoped editor damage into Kit 0.12.0. The actual editor paints 600 partial frames for each of edit, newline, paste, selection and caret movement. All 3,000 frames matched independently redrawn Metal frames on each version with `python3 scripts/test_g_r2e_editor_oracle.py`. The test uses the Kit editor, CoreText and the Metal renderer. Each text row keeps its revision only while the shaped glyphs, decorations, alignment and line height still match. Inline objects and visible whitespace use per-primitive damage. Structural edits declare the exposed tail. The tests establish pixel correctness with declared damage enabled. Paired performance acceptance remains open.
