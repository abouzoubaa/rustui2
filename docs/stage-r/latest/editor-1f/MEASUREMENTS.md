# Cold editor rows on the first painted revision

**Final result.** Middle Enter reached 0.8266 ms CPU/key on the original P3b gate, below the 0.831 target. Its p10 wall time was 0.7798 ms against a 0.7718545 ms ceiling. Thirteen of fourteen ceilings passed. Relative middle Enter remains pending after its independent A/A missed the limit. Both delimiter comparisons remain inconclusive. [Final editor gates](#final-editor-gates)

Middle Enter reveals two previously unseen 26-byte source rows. Each has five syntax spans at 13 px with the same input face. Block close supplies one span on each extra row. String close supplies five. The stored R-PERF-1e profile identifies them by full text and run lengths and shows the misses in the row, frame and recent-shape caches. [Source-row identities](../editor-1e/source/after-misses.csv) · [Exclusive phase definitions and original measurements](../editor-1e/source/README.md)

## Native fallback style

In `AppleTextSystemState::layout_line`, the preceding code checked native font traits on every non-digit input span, even after it had resolved the same metrics and fallback style for that face. The fix stores the immutable fallback decision with the existing per-face metrics. The face ID distinguishes font features, cascade and synthetic italic. App-font registration clears these inputs under the text system's write lock before the first font can be installed. Changing text, run boundaries or the point size still produces a new attributed string and CoreText line. Glyphs, resolved output runs and viewport rows retain their existing lifetimes.

The guard `cold_source_rows_share_native_style_until_font_registration` exercised two different rows with ten total spans. On the preceding implementation the native style was queried ten times. On the candidate it was queried once, giving nine hits from a cold face. An italic face incurred its own lookup. Registering the bundled Lilex font caused a fresh lookup of the original face. Its glyph IDs, byte indices, positions and width remained identical.

Eleven full 2400 × 1600 RGBA surfaces matched the pre-ticket revision byte-for-byte. They include first and settled frames for all three edits, Arabic and Japanese preedit with wrapping and ligatures, and selection scrolled away and back. The fixture also checks the text, selected range and caret visibility. The independent Component regression `stale_worker_cannot_publish_syntax_or_folds` passed on this checkout with the G5 profile enabled. [Frame hashes](frames.json) · [Existing native fixture](../editor-1e/verify-frames.py) · [Frozen release binaries](builds.json)

## Equal-action calendar fixture

Both versions start on January 31, warm 32 alternating Right and Left keys, then measure 2,000 keys in 100-key batches. Right crosses into February and Left returns to January. After the scored cycle the fixture confirms each crossing through the public date binding. It runs the same sequence in years 2026 and 10000. Time spent opening, confirming and checking the binding is outside the samples. The earlier Page Down/Right/Page Up/Left workload and its raw readings remain available. [Original classifications and additional acceptance](../calendar-perf/MEASUREMENTS.md#r-perf-1f-acceptance-of-the-existing-calendar-pairs)

To reproduce, run `python3 docs/stage-r/latest/editor-1f/calendar-fixture.py <revision> <new-worktree-path>` separately for the full tagged and pre-ticket SHAs in [builds.json](builds.json). In each disposable checkout, build the locked offline release Lab headless bench with the pinned compiler and the `headless-bench` feature. Select `calendar-equal 2000` and `calendar-wide-equal 2000`. The shared fixture source SHA-256 is `7a32c2d5689dce38460585b59ac826df72964b0564a84120e2b3ca81b2a0b4d0`.


## Native CPU boundaries

The frozen tag profile observed only the changed line on the first painted revision. For the empty middle-Enter line the sum of the exclusive native phase medians was 5.04 µs. The edited block closer took 10.00 µs and the edited string closer 21.62 µs. Neither extra source row entered the native shaper in that tagged frame. Assigning a tagged per-call duration to either extra row would misrepresent the earlier reveal. [Tagged per-row records](../editor-1e/source/tag-rows.csv)

The fresh per-row probe observes the unmodified native `PlatformTextSystem::layout_line` entry through a test adapter. It measures foreground thread CPU around that one call, before copying text into the probe. All setup, instrumentation output, view layout outside the call and work after the first painted revision are excluded. The plain binaries used for acceptance omit the observer. The Apple backend is the same in a libtest worker and the ordinary platform. The worker creates it directly because AppKit platform initialization requires the process main thread.

## Consecutive syntax spans

The retained R-PERF-1e trace shows five adjacent spans with the same face on each cold middle-Enter and string-close row. Their intentionally alternating point sizes keep ligatures from crossing syntax boundaries. The second change resolves the exact and nudged native fonts once per contiguous face group. It reapplies the original attributes on every original span, including empty spans, and preserves the alternating order across face groups. Its two temporary handles expire after the group. Application-font registration also clears the underlying sized-font map.

The focused guard `adjacent_syntax_spans_reuse_both_exact_native_font_sizes` saw ten lookups on the preceding implementation and four on the new one for two different five-span rows. All twelve Apple text tests passed, including fallback, joining characters, ligature boundaries and font registration. The three first-paint, preedit and selection fixtures again produced eleven identical complete RGBA readbacks. [Grouped-span image hashes](group-frames.json)

## Reproducing the timed comparisons

The ordinary benchmark binaries contain the production editor. Each scored rare-edit arm dispatches 100 independently prepared keys, and warm typing uses ten 200-key batches. CPU is the median batch process CPU per key. Wall is the nearest-rank p10. The first code change used the original unfiltered newline fixture. Before the matrix controls, the remaining delimiter comparisons selected only their named cases with the existing R-PERF-1e predicate outside the timers. The tag uses its previously frozen case-selected executable. The other builds have exactly the recorded source differences for their respective revisions and the same fixture predicate. The warm-typing and absolute P3b runs use the unfiltered binaries. [Build identities](builds.json)

Each comparison requires both binaries to qualify independently on CPU and wall. For the remaining comparisons, each qualified binary runs once per matched block, in forward order on odd blocks and reversed on even blocks. The common tag and controls are shared within a workload. Each product is compared with its own immediate predecessor and with v0.6.0. A failed control leaves the row pending even if another row in the same block qualified. The new style lookup and grouped-span changes have separate controls and verdicts. [Prior selection fixture](../editor-1e/source-identity.json)

The original tag and pre-ticket release executables were frozen before product edits. The SHA at the grouped-span parent also contains the new test adapter. In a benchmark process on the main thread the adapter calls the ordinary platform, as before. Only a libtest worker obtains CoreText directly. The unchanged 14 absolute CPU and wall ceilings are checked separately by the original P3b gate.

For the per-row observer, run the following on a separate pass after the binary builds. Its output gives the full row text, font-span count and foreground CPU in ns. The comparison fixture for the pre-ticket source copies the worker-capable test support and first-paint test from `f06634418` while keeping the pre-ticket native shaper.

```sh
RUSTUI_G5_PROFILE=1 RUSTUI_DAMAGE=0 GPUI_FAST_NO_DISPLAY_SYNC=0 \
RUSTUI_EDITOR_NATIVE_ROW_PROFILE=1 scripts/with-pinned-toolchain cargo test \
  --release --locked --offline -p rustui-lab --lib --features headless-bench \
  cold_visible_source_rows_reach_the_native_shaper_before_first_paint \
  -- --test-threads=1 --nocapture
```

## Results from the frozen builds

### Foreground native CPU per cold row

Times are medians in µs from 11 independent release-test runs after one warmup per binary. Each call ends before the next row starts. The tag column gives its first-paint call count for the same text. The tagged and uninstrumented release measurements use separate fixtures. [All timed calls and binary hashes](native-rows.json)

| Edit | Cold source identifier | Font spans | Tag calls | Pre-ticket µs | Cached style µs | Grouped spans µs |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| block-close | `value_5005` | 1 | 0 | 6.88 | 6.04 | 5.54 |
| block-close | `value_5006` | 1 | 0 | 6.17 | 5.17 | 4.92 |
| newline-middle | `value_5004` | 5 | 0 | 35.92 | 19.58 | 21.29 |
| newline-middle | `value_5005` | 5 | 0 | 17.58 | 11.12 | 11.75 |
| string-close | `value_5005` | 5 | 0 | 16.58 | 11.92 | 11.96 |
| string-close | `value_5006` | 5 | 0 | 16.04 | 11.25 | 11.17 |

### Equal-action calendar comparisons

Raw A/A arms, five matched arms where qualified, and the machine and binary identities are in the [pair data](equal-pairs.json). The [shared blocks](shared-pairs.json) contain each arm and its control for the selected edit cases. Deltas below are the median of the five individual percentages.

| Reference | Workload | Candidate CPU ms/op | CPU Δ | Wall p10 Δ | Original verdict | Additional acceptance |
| --- | --- | ---: | ---: | ---: | --- | --- |
| v0.6.0 | calendar-equal | 0.2936 | -35.96% | -36.25% | GAIN | NEUTRAL-OR-BETTER |
| v0.6.0 | calendar-wide-equal | 0.3360 | -37.55% | -36.57% | GAIN | NEUTRAL-OR-BETTER |

### Immutable fallback style comparisons

Raw A/A arms, five matched arms where qualified, and the machine and binary identities are in the [pair data](style-pairs.json). The [shared blocks](shared-pairs.json) contain each arm and its control for the selected edit cases. Deltas below are the median of the five individual percentages.

| Reference | Workload | Candidate CPU ms/op | CPU Δ | Wall p10 Δ | Original verdict | Additional acceptance |
| --- | --- | ---: | ---: | ---: | --- | --- |
| v0.6.0 | newline-start.immediate | 0.6960 | -4.75% | -4.82% | INCONCLUSIVE | NEUTRAL-OR-BETTER |
| v0.6.0 | newline-start.total | 2.4409 | -20.55% | -19.60% | GAIN | NEUTRAL-OR-BETTER |
| v0.6.0 | newline-middle.immediate | — | — | — | PENDING (A/A) | — |
| v0.6.0 | newline-middle.total | 3.6800 | -8.15% | -7.93% | GAIN | NEUTRAL-OR-BETTER |
| v0.6.0 | newline-end.immediate | 0.7383 | -1.75% | -2.67% | INCONCLUSIVE | NEUTRAL-OR-BETTER |
| v0.6.0 | newline-end.total | 3.3039 | +1.61% | +0.83% | NEUTRAL | NEUTRAL-OR-BETTER |
| Previous | newline-start.immediate | 0.6960 | -0.23% | +0.19% | NEUTRAL | NEUTRAL-OR-BETTER |
| Previous | newline-start.total | 2.4409 | +0.43% | +0.74% | NEUTRAL | NEUTRAL-OR-BETTER |
| Previous | newline-middle.immediate | — | — | — | PENDING (A/A) | — |
| Previous | newline-middle.total | 3.6800 | +0.19% | -0.33% | INCONCLUSIVE | NEUTRAL-OR-BETTER |
| Previous | newline-end.immediate | 0.7383 | -1.51% | -0.07% | INCONCLUSIVE | NEUTRAL-OR-BETTER |
| Previous | newline-end.total | 3.3039 | -0.62% | +0.23% | NEUTRAL | NEUTRAL-OR-BETTER |
| v0.6.0 | block-close.immediate | 0.8047 | +2.07% | +1.08% | NEUTRAL | NEUTRAL-OR-BETTER |
| v0.6.0 | block-close.total | 14.8534 | +1.13% | +0.72% | NEUTRAL | NEUTRAL-OR-BETTER |
| v0.6.0 | string-close.immediate | 0.8335 | +3.04% | +2.98% | INCONCLUSIVE | — |
| v0.6.0 | string-close.total | 11.7164 | +0.24% | +0.24% | NEUTRAL | NEUTRAL-OR-BETTER |
| Previous | block-close.immediate | 0.8047 | +0.97% | -0.43% | NEUTRAL | NEUTRAL-OR-BETTER |
| Previous | block-close.total | 14.8534 | -0.60% | -1.26% | NEUTRAL | NEUTRAL-OR-BETTER |
| Previous | string-close.immediate | 0.8335 | -2.49% | -1.60% | INCONCLUSIVE | NEUTRAL-OR-BETTER |
| Previous | string-close.total | 11.7164 | -0.63% | -0.03% | NEUTRAL | NEUTRAL-OR-BETTER |
| v0.6.0 | typing.immediate | 0.3134 | -7.11% | -6.77% | GAIN | NEUTRAL-OR-BETTER |
| v0.6.0 | typing.total | 1.5885 | -1.99% | -0.72% | INCONCLUSIVE | NEUTRAL-OR-BETTER |
| Previous | typing.immediate | 0.3134 | -0.10% | -0.38% | NEUTRAL | NEUTRAL-OR-BETTER |
| Previous | typing.total | 1.5885 | +0.67% | +1.47% | NEUTRAL | NEUTRAL-OR-BETTER |

### Grouped native font setup comparisons

Raw A/A arms, five matched arms where qualified, and the machine and binary identities are in the [pair data](run-input-pairs.json). The [shared blocks](shared-pairs.json) contain each arm and its control for the selected edit cases. Deltas below are the median of the five individual percentages.

| Reference | Workload | Candidate CPU ms/op | CPU Δ | Wall p10 Δ | Original verdict | Additional acceptance |
| --- | --- | ---: | ---: | ---: | --- | --- |
| v0.6.0 | newline-middle.immediate | — | — | — | PENDING (A/A) | — |
| v0.6.0 | newline-middle.total | — | — | — | PENDING (A/A) | — |
| Previous | newline-middle.immediate | — | — | — | PENDING (A/A) | — |
| Previous | newline-middle.total | — | — | — | PENDING (A/A) | — |
| v0.6.0 | block-close.immediate | 0.7913 | +1.18% | +1.33% | INCONCLUSIVE | — |
| v0.6.0 | block-close.total | 14.8882 | +1.02% | +0.76% | INCONCLUSIVE | — |
| v0.6.0 | string-close.immediate | 0.8333 | +3.48% | +2.93% | INCONCLUSIVE | — |
| v0.6.0 | string-close.total | 11.7188 | -0.15% | +0.24% | INCONCLUSIVE | — |
| Previous | block-close.immediate | 0.7913 | -3.18% | -0.02% | INCONCLUSIVE | — |
| Previous | block-close.total | 14.8882 | +0.96% | -0.07% | INCONCLUSIVE | — |
| Previous | string-close.immediate | 0.8333 | +1.86% | +0.39% | INCONCLUSIVE | — |
| Previous | string-close.total | 11.7188 | +0.22% | +0.21% | NEUTRAL | NEUTRAL-OR-BETTER |
| v0.6.0 | typing.immediate | 0.3118 | -7.15% | -6.98% | GAIN | NEUTRAL-OR-BETTER |
| v0.6.0 | typing.total | 1.5903 | -1.82% | -1.35% | INCONCLUSIVE | NEUTRAL-OR-BETTER |
| Previous | typing.immediate | 0.3118 | +0.33% | -0.05% | INCONCLUSIVE | NEUTRAL-OR-BETTER |
| Previous | typing.total | 1.5903 | +0.99% | +1.36% | NEUTRAL | NEUTRAL-OR-BETTER |

### Immutable fallback style · original P3b ceilings

11 of 14 passed. The original gate exited 1. [Every row, limit, and A/A result](p3b.json)

- REGRESSION · newline-middle.immediate, string-close.immediate
- PENDING · block-close.immediate

### Grouped native font setup · original P3b ceilings

13 of 14 passed. The original gate exited 1. [Every row, limit, and A/A result](group-p3b.json)

- REGRESSION · newline-middle.immediate

## Final editor gates

| Edit | Immediate vs v0.6.0 | Total vs v0.6.0 | Immediate vs previous | Total vs previous |
| --- | --- | --- | --- | --- |
| newline-middle | PENDING (A/A) | PENDING (A/A) | PENDING (A/A) | PENDING (A/A) |
| block-close | INCONCLUSIVE | INCONCLUSIVE | INCONCLUSIVE | INCONCLUSIVE |
| string-close | INCONCLUSIVE | INCONCLUSIVE | INCONCLUSIVE | NEUTRAL |
| typing | GAIN | INCONCLUSIVE · NEUTRAL-OR-BETTER | INCONCLUSIVE · NEUTRAL-OR-BETTER | NEUTRAL |

The grouped-span P3b run measured middle Enter at 0.8266 ms CPU/key and 0.7798 ms wall p10. Its first A/A CPU change was +3.53%. The original gate repeated that unstable row once. It qualified at +0.07% CPU and −0.21% wall, then exceeded the original 0.7718545 ms wall ceiling. Its absolute verdict is REGRESSION. The independent five-pair candidate control missed on both Immediate (+4.63% CPU) and Total (+3.33% CPU), so neither relative result qualified.

The complete local check on the grouped-span commit finished with 1,934 passed, 2 failed and 7 ignored. Its first failure is the deterministic expectation at `scripts/check_work_budgets.py:39`. Typing renders 451 views against 452. Both typing modes also measured 4,045 layout nodes against 4,048 and 6,760 prepaints against 6,764. All nine injected-work controls rejected extra work. The public API gate and reference report both exited 0. The report was byte-identical to the parent report. All four locked graphs contained zero Zed engines. [Full check totals](checks.json)

L-0202 remains pending for the owner’s visual decision. Log append, the outstanding relative editor rows, every original ceiling and the live text-plus-caret presentation gate remain prerequisites for main. Neither source change defers a visible row or the caret. No performance exception was applied.

The [complete Fast/Kit API report](../calendar-perf/fast-kit-api.txt.gz) decompresses to the same 703,427 bytes as this run. The API tool emitted its usual nightly-alias warning while reading the pinned rustdoc JSON.

In pair 2 on the grouped-span build, block-close Immediate was +10.68% CPU and +6.20% wall against the tag. String close was +9.83% CPU and +4.61% wall in that pair. The tables give medians and the pair data retain all five readings. These readings prevent NEUTRAL-OR-BETTER on either Immediate row.

The existing cache trace shows that neither extra source row had an exact retained shape. The two native-input changes leave CoreText to construct a line and resolve its glyphs when a row becomes visible. The aggregate probe measures the whole native call. It does not establish how much residual time belongs to CTLine construction versus output-run processing. Viewport retention would require a demonstrated hit within a bounded lifetime. No retention experiment ran.

The focused Apple tests use the existing [GPUI Fast 0.1.20 native-test fixture](../editor-1e/gutter/verify-gutter.py). It supplies the upstream test fonts and historical test-module paths from the verified vendor tree. Inside its staged workspace the Cargo test filter was `text_system::tests`, with the same features and locked offline resolution. The original filter on the historical gutter guard remains in place. On this checkout the filter exercised 12 tests, including both new cache guards.

## Machine and source verification

The qualified timings used the pinned compiler on AC power. The paired data include the identical-binary control and the host state for each workload. [Machine checks](qualification.json)

On product commit `2064cb0de`, Linux and Windows CI passed, and both self-hosted jobs were skipped. The source job failed in the exact work-count test at `scripts/check_work_budgets.py:39`. Its first mismatch was 451 typing views against the required 452. It also rejected the injected operations for all nine scenes. [Source job](https://github.com/abouzoubaa/rustui2/actions/runs/47541511276/job/145740694962)
