# R-PERF-1d editor first paint

The reference is v0.6.0 at `b9a7a504`. The pre-ticket release build is `ac7d36c4`. The implementation at `ea8d92966` defers creation of the wrap pass’s scratch text system and resolves its tab stop on the first measured fragment containing a tab. Each such fragment still uses the original styled or plain shaping path. The scratch value expires at the end of the wrap update. The editor continues to reveal the caret in the same revision.

## What was shaped

The probe brackets input dispatch through the first built frame containing the current edit. It includes the draw that precedes the edit inside this interval. The probe includes both the window shaper and the wrap update’s scratch shaper. The window-only counters used in the previous investigation exclude that shaper. Each diagnostic uses 12 independently prepared edits, drops the first, and reports the median of the remaining 11. These are thread-CPU timings. The uninstrumented release binaries supply the performance verdicts.

| Edit | Build | Cache misses, with exact input |
| --- | --- | --- |
| newline-middle | tag | source `empty row`, wrapper tab metric `SPACE` |
| newline-middle | before | gutter `5005`, gutter `5006`, gutter `5007`, source `empty row`, source `let value_5004 = 5004;`, source `let value_5005 = 5005;`, wrapper tab metric `SPACE` |
| newline-middle | after | gutter `5005`, gutter `5006`, gutter `5007`, source `empty row`, source `let value_5004 = 5004;`, source `let value_5005 = 5005;` |
| block-close | tag | source `/* context */`, wrap width `/* context */`, wrapper tab metric `SPACE` |
| block-close | before | gutter `5006`, gutter `5007`, source `/* context */`, source `let value_5005 = 5005;`, source `let value_5006 = 5006;`, wrapper tab metric `SPACE` |
| block-close | after | gutter `5006`, gutter `5007`, source `/* context */`, source `let value_5005 = 5005;`, source `let value_5006 = 5006;` |
| string-close | tag | source `let value = "unfinished";`, wrap width `let value = "unfinished";`, wrapper tab metric `SPACE` |
| string-close | before | gutter `5006`, gutter `5007`, source `let value = "unfinished";`, source `let value_5005 = 5005;`, source `let value_5006 = 5006;`, wrapper tab metric `SPACE` |
| string-close | after | gutter `5006`, gutter `5007`, source `let value = "unfinished";`, source `let value_5005 = 5005;`, source `let value_5006 = 5006;` |

The separate one-space miss runs through `TextWrapper::update_wrapped_ranges → WindowTextSystem::layout_width → LineShaping::shape_line`. The probe traces it even for tab-free edits whose wrap data never uses the result. The candidate removes this miss on all three edits. v0.6.0 also paid it. The original window-only middle-Enter counts remain one on the tag and six on the candidate. Zero-length text represents a real empty editor row. Digit pairs such as `05`, `06` and `07` are native spacing probes inside the gutter’s numeric shaper.

[Every shaped string, its scope, lookup counts and CPU](first-paint-items.csv) · [Per-edit counters and timings](first-paint-profile.json)

The CSV includes both frame-cache hit paths, recent-shape hits and misses. In native `AppleTextSystemState::layout_line`, `attribute_fonts` includes attributed-string creation, input font lookup and sizing, `ct` measures CTLine construction, `font_id` measures output-run font identification, and `copy` measures conversion of the native glyphs, positions and indices. The `numeric` timer includes any native digit or pair probes. `numeric_less_measured_native` subtracts the separately timed native sections and still includes call overhead. Editor prepaint and paint include their children. The gutter total counts only its outer scope. Zero native calls on a cached label mean that its geometry came from the existing shape cache.

The per-item CSV includes each source row and gutter label that reached a timed routine, even if the layout came from the previous frame. The `row_reuse_inclusive`, `source_row_prepaint` and `styled_shape_inclusive` columns time the existing row lookup and layout. The `glyph_paint` and `glyph_paint_background` columns time painting each string. These samples recorded zero separate background-paint calls and zero recent-shape hits. Native digit-pair samples occur inside a containing label’s numeric assembly. OS font/attributed-string preparation is combined in the input-font scope. Output font identification is timed separately. The figures do not assign window-wide layout solver time to individual strings.

## Visibility and syntax

On middle Enter, the observed buffer range advanced from 4967…5003 to 4970…5006 (inclusive). With 20-point rows, the last row starts at y=743, below the parent clip at y=731. The preceding row starts at y=723 and intersects the clip. A scratch build removing the one-row layout margin still missed six times on middle Enter and five times on each close. It moved the cold boundary by a row. The shipping viewport and reveal policy remain as measured.

The first-paint count test intercepts the platform shaper, exercises its one-space positive control during setup, then asserts zero space calls through both the first painted revision and settlement. The test on the pre-ticket source reported one call before the first block-close paint. Independent native traces confirm the call was a CoreText line on this host. The native first/settled test checks the source binding, cursor byte offset, selection and caret intersecting the visible input. With `RUSTUI_G5_PREPAINT_VERIFY=1`, the existing verifier compared every reused row with full shaping, including its styles, during this test.

The mixed-script test selects a native face with measurably different advances for 1 and 8 and a native ligature in `ffi`. The first fixture’s Georgia face had proportional digits but shaped `ffi` as three glyphs. The corrected fixture uses Hoefler Text or Athelas and verifies both properties before drawing. On this host CoreText measured 1 and 8 at 5.306 and 6.734 points in Hoefler Text at size 14, and shaped `ffi` as one glyph. The test also checks visible tab advance in the document. It exercises tab expansion, wrapping, ligature text, Hebrew mixed direction, and the UTF-16 selection and marked text of Arabic and Japanese preedit. Native readback must match an immediate redraw of that state. The scripted preedit coverage leaves the independent manual IME checks open.

[Work-count and native regression tests](../../../../apps/rustui-lab/src/g0/first_paint_tests.rs) · [Wrap implementation](../../../../crates/rustui-gpui-base/src/input/editor/display_map/text_wrapper.rs) · [Full-shape comparison](../../../../crates/rustui-gpui-base/src/input/base/element.rs)

## Frame comparisons

The native fixture saves the full 2400 × 1600 RGBA surface at startup, on the first current revision after each of 200 scripted keystrokes, and after settlement. Both typing modes run with each appearance. Each frame records the owner text digest, cursor, selection, caret geometry and a second Metal readback made by removing the uniquely identified indent-guide path from that same immutable scene. The second readback distinguishes the guide’s contribution from differences elsewhere. In all four typing-mode/appearance combinations the candidate matches all 401 pre-ticket full frames. Against v0.6.0 the full frames match 0/401, text and caret match 401/401, and the independent readbacks without the guide match 401/401.

[Dark comparison](dark-comparison.png) · [Light comparison](light-comparison.png) · [Frame and geometry results](pixel-comparison.json)

| Full-size startup | v0.6.0 | Pre-ticket | Candidate |
| --- | --- | --- | --- |
| Dark | [Tagged](tag-dark.png) | [Before](before-dark.png) | [After](after-dark.png) |
| Light | [Tagged](tag-light.png) | [Before](before-light.png) | [After](after-light.png) |

Each lossless bundle contains six sequences, one per revision and typing mode. Each sequence has 401 frames. `tag` selects v0.6.0, `before` selects the pre-ticket head, and `after` selects the candidate. Available modes are `borrow` and `copy`. The comparison panels show the native frame followed by a nearest-neighbor enlargement of the guides. The bundles retain native resolution.

[Dark frames](dark-frames.zip) · [Light frames](light-frames.zip) · [Frame extractor](extract-frame.py)

```sh
python3.14 extract-frame.py dark-frames.zip after-borrow first 37 /tmp/editor-first-37.png
python3.14 extract-frame.py light-frames.zip tag-copy settled 200 /tmp/editor-settled-200.png
```

The extractor checks the XOR data and the reconstructed frame against their SHA-256 digests. The manifest also provides the digest of the full-size native RGBA surface. The final image remains the owner’s visual decision.

### Indent-guide paint inputs

At startup the three builds submit the same 64 unique segments, logical origin (39, 41) and 2× scale. The guide is painted at 85% border opacity. Dark uses HSLA (0.6666667, 0.023255812, 0.16862746, 0.85), light uses (0, 0, 0.85098, 0.85). The tag’s left clip starts at 33 logical points. Kit 0.12 starts the text clip at 102.1333. The right edge stays at 1167. The tag composites an intermediate path texture. Fast 0.1.20 computes analytic coverage in its tile fragment shader.

Changing only the tag’s guide clip to Kit’s narrower clip changes 1,180 pixels at device x=204. Both startup images still differ from their latest counterparts on five device columns. Across each full startup frame 5,900 pixels differ within x=204…236 and y=162…1461. The differing R/G/B/A channel counts are 2,360/2,360/5,900/0 in dark and 5,900/5,900/5,900/0 in light. The maximum channel difference is three for both appearances. At dark x=234 the tagged color is RGBA (24, 24, 25, 255) with either clip. The latest color is (22, 22, 22, 255). At x=236 the tagged value is again (24, 24, 25, 255) and the latest is (26, 26, 27, 255). This separates the clip contribution from the remaining rasterization difference. L-0202 awaits the owner’s visual decision.

[RGBA inputs and populations by column](guide-coverage.json) · [Kit text clip and guide paint](../../../../crates/rustui-gpui-base/src/input/base/element.rs#L4916) · [Fast tile fragment](../../../../crates/rustui-gpui-fast-apple/src/shaders.metal#L898) · [Tagged Metal rasterization fragment](https://github.com/abouzoubaa/rustui2/blob/b9a7a5040188eb7ff44677c3e7476fdb8022e594/crates/rustui-gpui-fast-apple/src/shaders.metal#L779)

### Delimiter and preedit captures

All six first/settled delimiter images and both mixed-script preedit images match the pre-ticket build across the full RGBA surface with the same scrollbar animation time. On the native clock, three of six delimiter images differed only at device x=2302…2333, the scrollbar. Both scratch builds therefore advanced the scrollbar’s monotonic clock by 16,666,667 ns per scrollbar prepaint. Its rendering, opacity curve and composition ran normally. The synchronized captures include the scrollbar. Timing runs use the ordinary clock. The caret’s logical x is 102.1333 on middle Enter, 235.18652 on block close and 321.2798 on string close. Its y is 664.5 in all six delimiter frames.

[Full-frame SHA-256 and independent-clock deltas](delimiter-pixels.json)

The native part of `scripts/check.sh` runs all three guards. They can also run directly from the repository root:

```sh
scripts/with-pinned-toolchain cargo test -p rustui-lab --lib --features headless-bench --locked --offline first_paint_tests -- --test-threads=1
RUSTUI_G5_PROFILE=1 RUSTUI_G5_PREPAINT_VERIFY=1 scripts/with-pinned-toolchain cargo test -p rustui-lab --lib --features headless-bench --locked --offline first_and_settled_delimiter_frames -- --test-threads=1
```

## Paired headless CPU and wall results

The three release binaries share the shipping profile and original budget definitions. Each rare-edit arm uses 100 separately prepared edits. Warm typing uses 2,000 scripted keys. A/A measures two runs of each frozen binary. A pair below gives the percentage change in process CPU per key and wall p10 per key. The clock-controlled screenshot and string-tracing binaries do not contribute to these rows.

| Workload and timer | Tag A/A | Pre-ticket A/A | Candidate A/A |
| --- | --- | --- | --- |
| newline-middle.immediate | -0.76 / -0.46 | +1.28 / +0.17 | +3.97 / -0.23 |
| newline-middle.total | -0.16 / +0.18 | +2.12 / +0.22 | +1.52 / +0.97 |
| block-close.immediate | +1.49 / +0.91 | +0.86 / +0.54 | -1.33 / -0.42 |
| block-close.total | +0.73 / +0.46 | -0.15 / +0.32 | +0.26 / +1.11 |
| string-close.immediate | +11.97 / +2.17 | -2.04 / -0.58 | -3.33 / -1.75 |
| string-close.total | +6.21 / +3.69 | -1.36 / -1.52 | -0.47 / +0.70 |
| typing.immediate | -0.86 / -0.34 | +0.74 / +0.25 | -4.26 / -1.50 |
| typing.total | -0.34 / -0.58 | -0.16 / +0.32 | -1.89 / -0.59 |

| Workload and timer | Reference | Verdict | Pair 1 | Pair 2 | Pair 3 | Pair 4 | Pair 5 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| newline-middle.immediate | v0.6.0 | PENDING (A/A) | — | — | — | — | — |
| newline-middle.immediate | Pre-ticket | PENDING (A/A) | — | — | — | — | — |
| newline-middle.total | v0.6.0 | GAIN | -9.12 / -6.87 | -8.75 / -7.68 | -7.85 / -7.44 | -5.06 / -6.37 | -7.55 / -7.75 |
| newline-middle.total | Pre-ticket | INCONCLUSIVE | -1.43 / -1.17 | -3.24 / -0.83 | +0.00 / -0.42 | +1.13 / +0.71 | -0.63 / -0.37 |
| block-close.immediate | v0.6.0 | INCONCLUSIVE | +1.73 / +2.13 | +2.71 / +3.02 | +3.52 / +3.63 | +1.83 / +2.21 | +7.18 / +3.64 |
| block-close.immediate | Pre-ticket | INCONCLUSIVE | -1.38 / -1.33 | -4.28 / -1.01 | -0.96 / +0.19 | -3.23 / -1.91 | +5.33 / +0.64 |
| block-close.total | v0.6.0 | INCONCLUSIVE | +0.62 / +1.05 | +1.73 / +2.19 | +0.99 / +1.64 | +0.88 / +1.39 | +3.51 / +2.69 |
| block-close.total | Pre-ticket | NEUTRAL | -0.19 / -0.55 | -0.02 / +0.19 | -0.55 / -0.31 | -1.78 / -0.96 | +1.52 / +0.31 |
| string-close.immediate | v0.6.0 | PENDING (A/A) | — | — | — | — | — |
| string-close.immediate | Pre-ticket | PENDING (A/A) | — | — | — | — | — |
| string-close.total | v0.6.0 | PENDING (A/A) | — | — | — | — | — |
| string-close.total | Pre-ticket | NEUTRAL | +0.38 / +0.38 | -1.21 / -1.44 | -1.06 / -0.60 | -0.79 / -1.19 | +0.36 / -0.05 |
| typing.immediate | v0.6.0 | PENDING (A/A) | — | — | — | — | — |
| typing.immediate | Pre-ticket | PENDING (A/A) | — | — | — | — | — |
| typing.total | v0.6.0 | PENDING (A/A) | — | — | — | — | — |
| typing.total | Pre-ticket | PENDING (A/A) | — | — | — | — | — |

Dashes mark comparisons whose identical-binary control exceeded ±3%. When two timers shared a fixture, only the timer that qualified could receive a verdict. Warm typing requires both timers to qualify on both binaries. The raw block values include the unscored observations.

[Raw A/A, individual arm values and paired changes](matched.json) · [Binary SHA-256 and compiler](builds.json)

The uninstrumented binaries were built with the pinned toolchain’s `cargo bench --no-run -p rustui-lab --bench headless --features headless-bench --locked --offline --message-format=json-render-diagnostics`. The artifact’s executable field identifies the headless binary. The delimiter-only copies filtered the existing case list to the three named edits before fixture preparation. The full P3b binary ran its original case list. Each frozen executable ran with the environment in [builds.json](builds.json).

```sh
"$binary" typing-newline 100
"$binary" typing-edit-matrix 100
"$binary" typing-warm 2000
scripts/check.sh --perf
```
