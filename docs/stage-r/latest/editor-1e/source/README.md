# Source rows on the first painted edit

On middle Enter, Kit’s earlier caret reveal brings two additional source strings into view preparation. Neither string was in the previous row set, the two frame caches, or either generation of the bounded recent-shape cache. The tagged editor shaped the empty edited row. Kit also shaped the two new source rows. The implementation reduces the cost of checking old rows for reuse. It retains the same row range, caret reveal, candidate order and exact comparisons.

## Measured work

Values are v0.6.0 / pre-ticket / source fix. Each row counts 37 buffer lines in each of two prepaints from dispatch through the first painted revision. The files also report the final prepaint alone. The CPU brackets cover the source-row iteration, including its direct calls into CoreText. They exclude the gutter, paint, parser settlement and other editor work.

| Measure | Middle Enter | Block close | String close |
| --- | ---: | ---: | ---: |
| Foreground thread CPU (µs) | 101.08 / 190.63 / 180.88 | 98.71 / 160.96 / 156.09 | 114.79 / 188.96 / 193.75 |
| All requested Rust allocation calls | 109 / 258 / 66 | 88 / 122 / 53 | 97 / 154 / 85 |
| Total requested Rust allocation bytes | 23040 / 66078 / 41502 | 21168 / 45222 / 36390 | 22838 / 54084 / 45252 |
| Current revision’s single prepaint (µs) | 60.08 / 146.59 / 140.33 | 57.84 / 116.34 / 111.88 | 72.63 / 143.17 / 151.13 |
| Exact previous-row hits | 73 / 71 / 71 | 73 / 71 / 71 | 73 / 71 / 71 |
| Candidate row comparisons | 182 / 290 / 290 | 74 / 72 / 72 | 74 / 72 / 72 |
| Search allocations | 104 / 194 / 2 | 73 / 71 / 2 | 73 / 71 / 2 |
| Bytes requested during search | 13312 / 24832 / 256 | 9344 / 9088 / 256 | 9344 / 9088 / 256 |
| Text bytes copied from the rope on misses | 0 / 52 / 52 | 17 / 69 / 69 | 29 / 81 / 81 |
| Bytes copied into wrap substrings | 0 / 52 / 52 | 17 / 69 / 69 | 29 / 81 / 81 |
| Styled runs cloned on misses | 0 / 10 / 10 | 1 / 3 / 3 | 3 / 13 / 13 |
| Glyphs written from platform results | 0 / 52 / 52 | 17 / 69 / 69 | 29 / 81 / 81 |
| Glyphs copied into the recent cache | 0 / 52 / 52 | 17 / 69 / 69 | 29 / 81 / 81 |

### Exclusive CPU per edit in microseconds

| Measured scope | Middle Enter | Block close | String close |
| --- | ---: | ---: | ---: |
| row bookkeeping | 21.91 / 20.91 / 21.08 | 21.59 / 21.17 / 21.58 | 21.87 / 21.17 / 21.08 |
| prior-row exact search | 27.21 / 39.70 / 27.79 | 22.54 / 24.00 / 20.54 | 23.87 / 23.84 / 19.29 |
| miss text and run materialization | 0.29 / 1.54 / 1.46 | 0.38 / 1.21 / 1.17 | 0.50 / 1.67 / 1.58 |
| wrap geometry and run slicing | 2.42 / 5.42 / 5.25 | 2.25 / 5.96 / 5.92 | 2.79 / 5.46 / 5.71 |
| style and decoration assembly | 0.46 / 1.75 / 1.79 | 0.46 / 1.79 / 1.71 | 0.50 / 1.79 / 1.75 |
| font-run resolution | 0.33 / 0.67 / 0.71 | 0.38 / 0.58 / 0.62 | 0.46 / 0.75 / 0.75 |
| exact frame cache | 1.00 / 2.04 / 2.00 | 0.88 / 2.04 / 1.96 | 0.96 / 2.08 / 2.08 |
| recent cache and dispatch | 0.83 / 2.79 / 2.67 | 0.83 / 3.00 / 2.88 | 1.00 / 2.87 / 2.96 |
| deep copy into recent cache | 0.17 / 0.67 / 0.67 | 0.25 / 0.96 / 0.96 | 0.29 / 1.00 / 0.92 |
| platform setup and line metrics | 2.21 / 12.12 / 11.08 | 1.92 / 7.17 / 7.17 | 3.46 / 11.54 / 11.66 |
| native attributes other | 0.33 / 17.13 / 16.38 | 1.21 / 9.88 / 9.58 | 2.29 / 20.34 / 21.42 |
| CTLine creation | 1.88 / 21.13 / 22.79 | 3.67 / 19.96 / 17.08 | 6.88 / 22.96 / 24.42 |
| output font resolution | 0.00 / 4.21 / 4.09 | 0.54 / 2.46 / 2.33 | 1.21 / 5.33 / 5.42 |
| glyph conversion | 0.00 / 3.63 / 3.54 | 0.50 / 1.75 / 2.13 | 1.67 / 4.87 / 4.83 |
| per-row rope and display map | 40.21 / 47.05 / 46.75 | 39.30 / 47.67 / 47.92 | 40.00 / 47.24 / 47.09 |
| CF string creation/insertion | 0.62 / 4.08 / 4.13 | 1.54 / 5.75 / 7.33 | 3.00 / 5.88 / 6.83 |
| sized native font lookup | 0.00 / 1.67 / 1.67 | 0.21 / 0.67 / 0.62 | 0.58 / 2.17 / 2.21 |
| CF apply font attribute | 0.00 / 5.08 / 5.21 | 0.42 / 1.25 / 1.58 | 2.54 / 6.46 / 7.37 |

Each phase switch charges elapsed foreground thread CPU to precisely one scope. The sum of the per-edit phases equals the independently delimited end-minus-start over its row brackets. The check is exact in nanoseconds on every retained sample. Component-wise medians in this table can have a different sum from the median bracket. The older R-PERF-1d inclusive row/shape scopes used different boundaries.

The outer rope/display-map scope includes extracting the buffer slice, reading its wrap entry and display range, and advancing the style cursor. Row bookkeeping includes retaining the matching row handle or installing a miss. Native attributes other includes synthetic-italic range selection, ascent/descent calculations and the UTF-8/UTF-16 run walk. Platform setup and line metrics includes the native run enumeration and retrieving the typographic bounds. The word “copy” in the data denotes the specific UTF-8, TextRun or glyph writes counted at their sites. The Rust thread allocator counts allocation, zeroed allocation and reallocation requests, with the full requested size. Apple’s private heap traffic inside CoreText is opaque. CF string creation and attribute updates have separate operation counters.

### Additive middle Enter attribution

These are arithmetic mean µs per edit across the eleven retained dispatch-to-first-paint samples. Every timer is exclusive and the full-precision group means add to the independently delimited bracket on every arm. The historical +66 µs estimate used inclusive prepaint scopes. The repeat below uses the same disjoint row scopes on all three builds.

| Scope | v0.6.0 | Pre-ticket | Source fix | Pre-ticket − tag | Fix − pre-ticket |
| --- | ---: | ---: | ---: | ---: | ---: |
| row bookkeeping | 21.85 | 20.92 | 21.49 | -0.93 | +0.58 |
| prior-row exact search | 27.88 | 42.46 | 29.18 | +14.58 | -13.28 |
| miss text and run materialization | 0.30 | 1.85 | 1.53 | +1.55 | -0.32 |
| wrap geometry and run slicing | 2.46 | 5.69 | 5.53 | +3.23 | -0.16 |
| style and decoration assembly | 0.47 | 1.78 | 1.83 | +1.31 | +0.05 |
| font-run resolution | 0.36 | 0.70 | 0.72 | +0.34 | +0.02 |
| exact frame cache | 1.03 | 2.10 | 2.06 | +1.06 | -0.04 |
| recent cache and dispatch | 0.83 | 2.90 | 2.71 | +2.07 | -0.18 |
| deep copy into recent cache | 0.19 | 0.69 | 0.69 | +0.51 | -0.00 |
| platform setup and line metrics | 2.46 | 11.91 | 11.49 | +9.45 | -0.42 |
| native attributes other | 0.32 | 16.95 | 17.20 | +16.64 | +0.24 |
| CTLine creation | 2.13 | 22.77 | 22.80 | +20.64 | +0.03 |
| output font resolution | 0.00 | 4.27 | 4.24 | +4.27 | -0.03 |
| glyph conversion | 0.00 | 3.79 | 3.70 | +3.79 | -0.09 |
| per-row rope and display map | 40.11 | 48.20 | 47.67 | +8.09 | -0.52 |
| CF string creation/insertion | 0.95 | 4.59 | 4.72 | +3.64 | +0.13 |
| sized native font lookup | 0.00 | 1.72 | 1.69 | +1.72 | -0.03 |
| CF apply font attribute | 0.00 | 9.81 | 5.54 | +9.81 | -4.28 |
| All row work | 101.33 | 203.10 | 184.80 | +101.77 | -18.30 |

## Source change

In the vendored Ropey 2.0.0-beta.1 implementation, `RopeSlice == &str` checks length and then walks a chunk iterator whose tree cursor holds a `Vec`. The old candidate predicate created that cursor repeatedly, even for single-leaf rows. `as_str()` returns an exact slice for a single leaf or a string-backed rope slice and returns `None` on an interior node. The fix checks the candidate with the same full UTF-8 byte equality directly on a borrowed leaf. It sends interior nodes to the original chunk traversal. Single-leaf candidate comparison was the largest added CPU scope for which these traces establish unnecessary work: middle Enter search rose by 12.49 µs over the tag. CTLine creation rose by 19.25 µs, but the new incoming rows genuinely missed every layout cache. The change leaves their shaping in the first paint. [Ropey equality](../../../../../vendor/ropey-2.0.0-beta.1/src/shared_impl.rs#L1150) · [Contiguous borrow](../../../../../vendor/ropey-2.0.0-beta.1/src/shared_impl.rs#L850) · [Chunk cursor](../../../../../vendor/ropey-2.0.0-beta.1/src/chunk_cursor.rs#L63)

## Exact cache decisions

Middle Enter on the tag missed only buffer row 5001, the new empty line. On the branch it also missed buffer rows 5005 and 5006, containing `value_5004` and `value_5005`. For block and string close, row 5002 changed text in both versions. The branch additionally missed rows 5005 and 5006 containing `value_5005` and `value_5006`. Each native miss from a source row had zero matching text candidates in the current and previous frame maps and in both recent generations. The trace captured the exact font-ID and byte-length run arrays; syntax decorations can split runs even when they select the same face.

The row cache checks the window, alignment, scale, font descriptor and size, content width, wrap width, wrapping indent, tab size and whitespace color. For each candidate it checks the shaped wrap interval, per-row wrap byte ranges, indent, text length, clipped style runs and full UTF-8 bytes. Run equality includes the font, foreground, background, underline and strike. The syntax revision itself is not a key; the current clipped runs are compared directly. Buffer line numbers select candidates and cannot authorize a hit. Multiline fallback still compares the full key before reuse. The source change borrows a contiguous UTF-8 leaf and compares it against the same cached bytes. For a multi-leaf row it compares each rope chunk in order, including the tail.

The shaped-line frame cache invalidates on the per-text-system font registration epoch. Its keys include text, font-size, font-ID run lengths and force/wrap width. The bounded recent cache checks its own font epoch before matching the bytes, size and font runs. Both epochs read zero and remained unchanged in these fixtures. The outer Kit row-cache settings carry a font descriptor but no explicit font-registration epoch. This trace establishes stable-font behavior only; a font installation between otherwise identical editor frames remains unverified. The fix uses the existing row eligibility and cannot add hits.

[Row cache](../../../../../crates/rustui-gpui-base/src/input/base/prepaint_reuse.rs) · [Source-row loop](../../../../../crates/rustui-gpui-base/src/input/base/element.rs#L3489) · [Exact frame key](../../../../../crates/rustui-gpui-fast/src/text_system/line_layout.rs#L822) · [Recent cache](../../../../../crates/rustui-gpui-fast/src/fast/text.rs#L884) · [CoreText scopes](../../../../../crates/rustui-gpui-fast-apple/src/text_system.rs#L563)

## Diagnostic evidence

The probes used the repository’s pinned rustc 1.100.1, the `aarch64-apple-darwin` host, and the real headless Lab release bench and lockfile in disposable workspaces. The case selector ran before timing. Each diagnostic used `RUSTUI_G5_PROFILE=1 GPUI_FAST_NO_DISPLAY_SYNC=0 RUSTUI_DAMAGE=0` and 12 independently prepared edits per case. The first was dropped. A separate untimed cache audit inspected stored candidates and captured their actual keys. The source-fix diagnostic also contains the separate gutter observer gated by RP_GUTTER. It was disabled throughout the source samples; checking the observer flag can still add overhead. Shipping timings used the uninstrumented release artifacts in the ticket ledger.

The diagnostic timers and counting allocator add overhead. An empty-bracket calibration gave 166 ns median; alternating otherwise empty brackets with 32 nested scopes gave 8,959 ns, or about 137 ns per transition on this host. The tables report the observed diagnostic costs with no subtraction. The first tagged diagnostic mixed an older 16-slot observer with newer phase numbers. That diagnostic aborted and all of its output was discarded. Rebuilding the complete tagged observer fixed the setup; all tagged samples here come from the corrected binary.

| Source revision | Diagnostic binary SHA-256 | Eleven raw per-edit records per case and scope | Per-row medians | Cache-miss observations |
| --- | --- | --- | --- | --- |
| [b9a7a5040](https://github.com/abouzoubaa/rustui2/commit/b9a7a5040188eb7ff44677c3e7476fdb8022e594) | `1b22ada5b87844a5d21363843237b0b1b2f7f55bc3e64e7ccb886e62a78c4b8c` | [tag samples](tag-samples.csv) | [tag rows](tag-rows.csv) | [tag misses](tag-misses.csv) |
| [09cfef33f](https://github.com/abouzoubaa/rustui2/commit/09cfef33f8dc45932660ff689c7cf422cba514af) | `cb0d9ec8abcacd1007ba2dac02b9e1433037adf9a35aa046a0da4af1ebf964d2` | [before samples](before-samples.csv) | [before rows](before-rows.csv) | [before misses](before-misses.csv) |
| [d857ac633](https://github.com/abouzoubaa/rustui2/commit/d857ac633393c88b45bfdf3ff10bb6f16e6f9492) | `0de61a1630f1af8fc0b9437b1efad1710d418a56feb796e9f8cc62ed9dbb728c` | [after samples](after-samples.csv) | [after rows](after-rows.csv) | [after misses](after-misses.csv) |

## Native cache guard

From the repository root on macOS, the existing editor-oracle fixture runs the private cache guard against the owned GPUI Fast and Kit crates. The fixture copies the entire visible-row-cache module with its tests unchanged. It stages the supported offline dev dependencies and the selected upstream editor test modules.

```sh
fixture="$(mktemp -d)"
python3 scripts/stage_editor_oracles.py "$fixture"
RUSTUI_G5_L9_SCOPED=1 CARGO_TARGET_DIR="$HOME/.cache/rustui-target" \
  scripts/with-pinned-toolchain cargo test --manifest-path "$fixture/base/Cargo.toml" \
  --lib --no-default-features --features gpui-fast,test-support --offline \
  visible_row_reuse -- --test-threads=1
```

The contiguous/segmented guard verifies exact hits, equal-length text changes at the last byte, changed underline on identical text, and zero segmented cursor comparisons for a contiguous hit. The existing wrap guard verifies that a changed shaped wrap interval cannot reuse a stale layout. The ordinary native Lab suite exercises real selection, scrolling, ligatures, syntax, tabs, wrapping, bidi and IME behavior alongside these internal cache tests.

A separate scratch compile that kept every unrelated upstream Base dev-test module enabled exited 101 before running any tests. Its fixture lacked README.md and the indoc dev dependency omitted from the workspace lockfile; existing calendar dev tests expected jiff Date in place of CalendarDay, and a separate element test referenced Window::rendered_scene. The supported editor-oracle command above passed both selected tests (0 failed or ignored, 38 filtered). The package-wide dev suite is unverified.

The [disposable source observer](diagnostic/reproduce.py) can regenerate raw row and cache-reason traces on macOS. Run `python3 docs/stage-r/latest/editor-1e/source/diagnostic/reproduce.py after /tmp/rustui-row-profile` from a clone with the recorded commits and tag. Use separate new output directories for `tag`, `before` and `after`. The observer writes its scopes only to a temporary fixture and uses the corresponding revision's lockfile.
