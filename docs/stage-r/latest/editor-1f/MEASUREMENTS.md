# Cold editor rows on the first painted revision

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
