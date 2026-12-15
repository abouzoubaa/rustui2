# Calendar navigation on GPUI Fast 0.1.20 and Kit 0.12.0

The release fixture cycles through Page Down, Right, Page Up and Left on an open RustUI date picker. It starts on January 15 in 2026 or 10000, warms 32 keystrokes, and draws after each key. It asserts that the binding changes only on confirmation. The final binding check succeeds even if both page keys were ignored.

The v0.6.0 picker handles the four arrow keys and returns for the other keys. On that release, Page Down and Page Up leave the month at January. Kit 0.12.0 also handles the page keys, so the same inputs alternate between February and January. The tagged picker draws once on each page key and twice on each horizontal arrow. The foundation draws twice on all four keys. The original two workload gates still apply. [Tagged picker](https://github.com/abouzoubaa/rustui2/blob/b9a7a5040188eb7ff44677c3e7476fdb8022e594/crates/rustui-gpui-component/src/time/date_picker.rs#L470) · [Foundation picker](https://github.com/abouzoubaa/rustui2/blob/9898328247c3143eff53c47fcacb983b7e0760c0/crates/rustui-gpui-component/src/time/date_picker.rs#L536)

The diagnostic control starts on January 31 and alternates Right and Left. It observes the month during the actual calendar render and checks that both releases reach February and return to January. This control isolates month-changing navigation shared by both releases. It supplements the original fixtures.

## Method

A scratch build on each source tree used the macOS foreground thread CPU clock. Entering a timed phase stopped the preceding phase, and leaving it restored that phase. The outer interval covered the dispatch, automatic drawing, explicit draw and arena clear. Separate buckets cover window bookkeeping, layout requests, Taffy solving, prepaint, paint, calendar construction, cell styling, date-grid arithmetic, the line-layout cache and native CoreText line creation. Walking the tree to count dirty nodes has its own observer bucket and is excluded from the reported total. Counts are per key. A dirty node is counted at each solve where its dirty flag is set. A layout request is counted at the retained layout engine's node claim. Shape hits and misses refer to the frame line cache; retained text can bypass it entirely.

Each diagnostic workload sampled 1,000 operations. The controls in the paired comparison use uninstrumented release binaries with the shipping G5 profile, damage disabled and display sync enabled. Each arm warms 32 navigation keys in the fixture. A separate warm-up run precedes the identical-binary A/A controls. The scored arms use 2,000 keys in batches of 100, process CPU per key and wall p10. Both metrics must qualify within ±3% on both arms before five alternating pairs are scored. The tag uses its own lockfile and the common RustUI calendar workload added to the benchmark harness.

| Diagnostic phase or counter | Probe location in the scratch build |
| --- | --- |
| Wall samples and outer CPU interval | Lab `headless_calendar::run`, around one dispatch, explicit draw and clear |
| Draw, layout, prepaint and paint | Fast `Window::draw`, at root layout and at root/deferred prepaint and paint |
| Taffy solve and dirty nodes | `compute_layout` in the active Taffy module, `src/taffy.rs` on the tag and `src/fast/taffy.rs` on the branch |
| Layout requests, allocations of new layout nodes and child-list updates | Fast `fast/layout.rs`, at `claim` and the retained engine’s node-created and children-write counters |
| Notifications, renders and prepaints | Fast `App::notify`, entity render after `dependencies::render_next` and element prepaint |
| Calendar work | Base `Calendar::render`, `calendar_slots` and the Kit calendar item styling callback |
| Text shaping | The current/previous frame lookup and miss in `text_system/line_layout.rs`, and Apple `CTLine::new_with_attributed_string` |

## Unchanged month count

Both measured months had the same configured count on every render. On the foundation each key generated one navigation notification and two unchanged-count notifications. On the first draw the grid was built for the navigated state. On the second draw the same grid was built again. The fix reads the effective month count before taking a mutable lease in `Calendar::render`. The public setter also compares the clamped count before it notifies. Actual changes, including changes at a date limit, still reach observers. The focused observer control failed on the preceding code with two notifications where one was expected.

## Exclusive CPU and work per key

Each cell lists v0.6.0, the preceding head and the candidate in that order. CPU values are foreground µs/key. The native clock probes add overhead, so acceptance uses the separate uninstrumented pairs.

| Phase or count | Ordinary | Extended |
| --- | ---: | ---: |
| Dispatch, sample bookkeeping and clear | 14.4 / 17.97 / 11.3 | 15.65 / 19.66 / 12.29 |
| Remaining window draw work | 17.07 / 30.7 / 26.37 | 18.15 / 33.94 / 30.09 |
| Layout requests and view construction | 88.25 / 120.63 / 68.15 | 93.82 / 132.4 / 76.6 |
| Taffy solver | 0.67 / 44.55 / 43.34 | 0.66 / 51.38 / 50.84 |
| Prepaint | 40.56 / 53.12 / 29.37 | 43.04 / 58.64 / 32.68 |
| Paint | 56.84 / 80.93 / 46.11 | 61.3 / 91.83 / 52.94 |
| Calendar construction and labels | 55 / 60.58 / 30 | 63.77 / 75.71 / 38.05 |
| Kit cell styling | 35.86 / 36.27 / 18.43 | 41.71 / 42.45 / 21.18 |
| Date slots | 0.71 / 1.32 / 0.66 | 0.72 / 3.22 / 1.65 |
| Line cache and shaping outside native line creation | 0 / 0.6 / 0.51 | 0 / 0.26 / 0.24 |
| Native CoreText line creation | 0 / 0 / 0 | 0 / 0 / 0 |
| **Exclusive CPU total** | 309.35 / 446.66 / 274.25 | 338.82 / 509.48 / 316.56 |
| Draws | 1.5 / 2 / 2 | 1.5 / 2 / 2 |
| Entity notifications | 2 / 3 / 1 | 2 / 3 / 1 |
| Entity renders | 1.5 / 2 / 1 | 1.5 / 2 / 1 |
| Calendar grid builds | 1.5 / 2 / 1 | 1.5 / 2 / 1 |
| Calendar items styled | 69 / 85 / 42.5 | 79.5 / 99 / 49.5 |
| Layout node claims | 177 / 221 / 110.5 | 199.5 / 251 / 125.5 |
| Dirty nodes at solve | 0 / 40.25 / 40.25 | 0 / 47.75 / 47.75 |
| New layout nodes | 0 / 31.75 / 31.75 | 0 / 38.75 / 38.75 |
| Changed child lists | 0 / 2.5 / 2.5 | 0 / 3 / 3 |
| Element prepaints | 267 / 334 / 168 | 300 / 378 / 190 |
| Current-frame line-cache hits | 0 / 0 / 0 | 0 / 0 / 0 |
| Previous-frame line-cache hits | 0 / 0 / 0 | 0 / 0 / 0 |
| Line-cache misses | 0 / 1.25 / 1.25 | 0 / 0.5 / 0.5 |
| Native CoreText calls | 0 / 0 / 0 | 0 / 0 / 0 |

On the diagnostic January 31 arrow cycle, both versions actually change month on each key. The sums below exclude the observer traversal. The JSON includes the phases, invalidation counts and observed months for each individual key.

| Shared month-crossing control | Tag / before / candidate (µs/key) |
| --- | ---: |
| Ordinary | 501.72 / 499.62 / 327.5 |
| Extended | 576.05 / 575.06 / 379.31 |

## Original workload gates

Percentages are CPU / wall p10. A missing pair means that at least one required A/A control failed for that comparison.

| Workload | Tag A/A | Preceding A/A | Candidate A/A |
| --- | ---: | ---: | ---: |
| calendar | -0.58% / -0.07% | +1.97% / +0.40% | +0.05% / +0.42% |
| calendar-wide | -0.31% / -0.27% | +2.23% / +1.37% | -1.61% / -0.35% |

| Workload and reference | Pair 1 | Pair 2 | Pair 3 | Pair 4 | Pair 5 | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| calendar vs preceding head | -37.75% / -43.40% | -37.92% / -43.48% | -39.50% / -44.02% | -37.36% / -43.00% | -39.58% / -44.16% | GAIN |
| calendar vs v0.6.0 | -9.63% / -0.80% | -9.40% / -0.50% | -8.78% / +0.09% | -10.17% / -0.78% | -6.64% / +0.83% | INCONCLUSIVE |
| calendar-wide vs preceding head | -38.19% / -43.74% | -36.87% / -42.86% | -38.16% / -43.74% | -37.01% / -43.33% | -37.05% / -43.10% | GAIN |
| calendar-wide vs v0.6.0 | -6.39% / +3.07% | -7.97% / +2.53% | -3.66% / +3.96% | -5.63% / +2.83% | -7.34% / +2.98% | INCONCLUSIVE |

[Release build identities](builds.json) · [Exclusive phases and counts per key](exclusive.json) · [Raw A/A arms and paired CPU and wall readings](paired.json) · [Batch CPU, minimum, p10, median and p95 wall times](arm-summaries.json)

The native second-draw guard rendered 42 additional day cells on the preceding source after paging, from 189 to 231. It passed on the corrected source. The count-change guard and the keyboard, date-limit, RTL, French and Arabic controls passed in the same native test target. The original P3b gate reported nine passed rows, two qualified overruns (middle Enter Immediate and log append), and three noisy A/A controls (block-close Immediate and string-close Immediate and Total). [All 14 P3b rows and limits](month-count-p3b.json)

## Reusing immutable day identities

Each day element used the same formatted date twice, once in its element ID and once in its ISO accessibility name. The extra foreground probe around `CalendarDay::fmt` counted 63 conversions on each ordinary key and 77 on each extended key. They took 10.25 and 14.65 µs/key. Building the day element, attaching its visible and accessible labels, and a small existing line-cache scope took a separate 25.49 and 31.39 µs/key. Applying item children and style took 7.61 and 8.81 µs/key in its own scope. These values include observer overhead. [Day-cell phases and calls per key](day-identity-profile.json)

[Month-count fix and observer guard](https://github.com/abouzoubaa/rustui2/commit/4d5362f5e8ca29754e60dc8e6b7571000dac9bf7) · [Day-identity fix and allocation guard](https://github.com/abouzoubaa/rustui2/commit/ee7fe87757966f8af6b5c1f2c254ba19de6ace61)

The second change retains two immutable grids per calendar state, each keyed by year, month, first weekday, civil range and panel offset. The element ID and ISO name are produced once when each grid is built. The label callback still runs for the current locale. Selection, range, disabled days, today, focus, styling and activation are computed from the live state. The work guard keeps the original day ID alive, tracks its backing allocation through selection and adjacent-month navigation, and proves that a third new month evicts the old grid.

The order below is v0.6.0, pre-ticket, unchanged-count fix, day-identity fix. The original page-key difference applies to all rows. Each diagnostic arm used 1,000 keys.

| Exclusive phase (µs/key) or count | Ordinary | Extended |
| --- | ---: | ---: |
| Layout requests and view construction | 88.25 / 120.63 / 68.15 / 67.19 | 93.82 / 132.4 / 76.6 / 75.49 |
| Taffy solver | 0.67 / 44.55 / 43.34 / 43.19 | 0.66 / 51.38 / 50.84 / 50.25 |
| Prepaint | 40.56 / 53.12 / 29.37 / 28.95 | 43.04 / 58.64 / 32.68 / 32.29 |
| Paint | 56.84 / 80.93 / 46.11 / 45.63 | 61.3 / 91.83 / 52.94 / 52.29 |
| Calendar construction | 55 / 60.58 / 30 / 23.09 | 63.77 / 75.71 / 38.05 / 26.31 |
| Kit cell styling | 35.86 / 36.27 / 18.43 / 17.99 | 41.71 / 42.45 / 21.18 / 21.26 |
| Date-grid arithmetic | 0.71 / 1.32 / 0.66 / 0 | 0.72 / 3.22 / 1.65 / 0 |
| Entity renders | 1.5 / 2 / 1 / 1 | 1.5 / 2 / 1 / 1 |
| Layout nodes | 177 / 221 / 110.5 / 110.5 | 199.5 / 251 / 125.5 / 125.5 |
| Element prepaints | 267 / 334 / 168 / 168 | 300 / 378 / 190 / 190 |
| Frame line-cache misses | 0 / 1.25 / 1.25 / 1.25 | 0 / 0.5 / 0.5 / 0.5 |
| Native CoreText calls | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| Total excluding the observer walk | 309.35 / 446.66 / 274.25 / 263.21 | 338.82 / 509.48 / 316.56 / 299.43 |

On adjacent-month arrow navigation where all releases actually change month on every key, exclusive CPU (µs/key) was 501.72 / 499.62 / 327.50 / 314.24 for ordinary years and 576.05 / 575.06 / 379.31 / 364.79 for extended years. [Complete exclusive phases, shape counters and observed months per key](cell-exclusive.json)

| Original workload | Tag A/A | Previous A/A | Candidate A/A |
| --- | ---: | ---: | ---: |
| calendar | -0.45% / +0.31% | +0.64% / +0.40% | +1.60% / +0.79% |
| calendar-wide | -1.42% / -0.61% | +1.69% / +1.02% | +1.62% / -0.78% |

| Workload and reference | Pair 1 | Pair 2 | Pair 3 | Pair 4 | Pair 5 | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| calendar vs unchanged-count fix | -1.89% / -3.52% | -3.59% / -4.36% | +0.08% / -2.62% | -3.73% / -4.78% | -6.51% / -4.92% | INCONCLUSIVE |
| calendar vs v0.6.0 | -9.38% / -2.55% | -11.73% / -3.87% | -10.74% / -4.33% | -12.90% / -5.00% | -12.43% / -4.71% | INCONCLUSIVE |
| calendar-wide vs unchanged-count fix | -7.47% / -6.87% | -5.18% / -6.09% | -3.25% / -5.40% | -6.08% / -7.02% | -5.52% / -6.45% | GAIN |
| calendar-wide vs v0.6.0 | -11.48% / -3.26% | -9.98% / -2.98% | -8.81% / -2.69% | -9.13% / -3.19% | -8.31% / -2.72% | INCONCLUSIVE |

[Build identities](cell-builds.json) · [A/A and alternating matched pairs](cell-paired.json) · [Batch CPU and wall summaries](cell-arms.json)

Across all five tag comparisons, every sample at or below the tag’s wall p10 came from Page Down or Page Up. Every such candidate sample came from Right. Ties at the percentile are included. For ordinary Right the median of the five within-key p10 values was 353.625 µs on the tag and 167.584 µs on the candidate. For extended Right it was 395.000 and 189.333 µs. These are diagnostics. The scored verdict still uses each original complete four-key workload. [Pair-by-pair key distribution](p10-by-key.json)

The original layout and prepaint excess came from rebuilding the grid twice. The second fix eliminated repeated formatting. With both changes, the extended layout solver still sees an average of 88 dirty nodes on Page Down and 103 on Page Up. The tag sees zero on those keys, which leave the month unchanged there. Right also claims 103 ordinary or 118 extended layout nodes per key while its Taffy dirty-node count is zero. These are the keys in the candidate’s fastest decile. A further redesign should isolate the layout requests for stable day content on cursor-only navigation. It must preserve every custom item callback’s dependencies, accessible dates, disabled and selected states, focus and the first changed frame. Measure page transitions separately because they genuinely change the grid. Both calendar timing gates stay open.

## Original P3b ceilings on the final product commit

The scored calendar pairs finished at 14:11:11 UTC on mains power. The macOS power service recorded the switch to battery at 14:17:22.873 UTC, during the separate final P3b run. Its power mode changed from 0 to 1. The unmodified P3b gate exited 2 on its post-run machine check. All 14 ceilings were PENDING on that run. The preceding product commit qualified nine ceilings, exceeded two and left three unqualified. [Final readings, original limits and machine-qualification result](cell-p3b.json)

### Authorized repeat on AC power

Adil authorized one repeat of the power-invalidated P3b run. The gate ran from 14:50:39 to 14:56:13 UTC on the same binary (SHA-256 `00b11722ce2a8487c4195ce094f3b386d773a3e8f3848f876c86c7b6b5a2b225`). Before and after, the Mac matched the reference configuration on AC power in mode 0, with no thermal warning or competing build or profiler. The last two idle samples were 91.21% and 91.30% before, and 91.72% and 94.19% after. The power service recorded no power-source change across the observation window.

The original gate exited 1 after its first A/A. Eleven workloads passed both ceilings. String-close Immediate and log append exceeded both ceilings on qualified controls. Middle Enter Immediate remains PENDING because its CPU A/A was +3.02%. The calendar comparisons and the historical results above stand. [All 14 readings, exact limits, control deltas and environment](cell-p3b-ac.json)

| Workload | CPU ms | Wall p10 ms | CPU A/A | Wall A/A | Verdict |
| --- | ---: | ---: | ---: | ---: | --- |
| typing.immediate | 0.3371 | 0.2749 | +1.15% | +0.32% | PASS |
| typing.total | 1.6264 | 1.0483 | +0.53% | +0.26% | PASS |
| newline-start.immediate | 0.6953 | 0.6373 | -1.78% | -0.40% | PASS |
| newline-start.total | 2.4217 | 2.2682 | -0.26% | +0.10% | PASS |
| newline-middle.immediate | 0.8736 | 0.7956 | +3.02% | +0.09% | PENDING |
| newline-middle.total | 3.6563 | 3.3924 | +2.05% | -0.05% | PASS |
| newline-end.immediate | 0.7376 | 0.6749 | +0.02% | -0.27% | PASS |
| newline-end.total | 3.2460 | 3.0133 | +0.15% | +0.28% | PASS |
| block-close.immediate | 0.8377 | 0.7574 | +2.16% | +1.34% | PASS |
| block-close.total | 15.1013 | 14.5713 | +0.24% | -1.42% | PASS |
| string-close.immediate | 0.8672 | 0.7957 | +1.46% | +1.06% | REGRESSION |
| string-close.total | 11.9693 | 11.4374 | +0.32% | +0.13% | PASS |
| scroll | 0.1467 | 0.1319 | -0.81% | -0.57% | PASS |
| log | 0.5896 | 0.5468 | -0.22% | -0.57% | REGRESSION |

## Calendar controls and release checks

On v0.6.0, 27 date-picker library tests and four native calendar controls passed. On the final product commit, 32 date-picker library tests and eight native controls passed. These cover keyboard selection and cancellation, both chrono extremes, both jiff boundaries, date limits, RTL, French and Arabic. The native unchanged-count, second-draw and day-ID reuse guards each failed on their preceding source and passed with its fix. The day-ID guard also checks live selection and eviction.

The paired results above use uninstrumented release binaries. The native pixel checks use a separate Metal surface. Workspace totals, the nine injected-work controls, API gate and report, full-surface comparison and exact-head CI are tracked together in [PR verification](https://github.com/abouzoubaa/rustui2/pull/13#issuecomment-7439581937).

The full workspace check reported 1,933 passed, two failed and seven ignored. Both failures are the existing L-0202 typing scenes. Each rendered 451 views, claimed 4,045 layout nodes and performed 6,760 prepaints, against the original 452, 4,048 and 6,764. All nine injected-work controls rejected extra work. [Totals, per-scene assertions and all nine negative controls](work-tests.json)

The rustui public API gate exited 0. The Fast/Kit report exited 0. Its sole difference from the preceding migration report is the auto trait `core::marker::Freeze` for `gpui_base::CalendarState`. The two-slot month-grid field is a `RefCell`, so the report removes the positive implementation and adds a negative implementation. This is the Kit reference change for L-0034/L-0049. The script generated the rustdoc JSON with the pinned compiler and rustdoc. The cargo-public-api reader printed its nightly alias fallback when consuming that JSON. [Complete Fast/Kit report, gzip](fast-kit-api.txt.gz) · [Previous migration report](../public-api/reports/R-LATEST-4.txt)

### Reproducing the calendar surface check

The timing fixture keeps its deterministic clock fixed. A separate Metal capture at that same clock matched all 28 pre-ticket and candidate images, but the six open frames for the ordinary light picker only showed the input. The visibility check therefore failed. Kit animates the dropdown opacity from zero over 150 ms. The scored release workload above remains the original fixture.

The [surface fixture](capture-calendar.rs) draws the popup, advances its test clock by 600 ms and captures the settled frame after each key. In disposable pre-ticket and candidate checkouts, place the fixture at `crates/rustui/tests/calendar_pixel_comparison.rs`. For each checkout, create a distinct empty directory, set `CALENDAR_RGBA_OUTPUT` to its absolute path and run `scripts/with-pinned-toolchain cargo test --locked --offline -p rustui --features test-support --test calendar_pixel_comparison`. Compare all 28 full RGBA buffers byte-for-byte across checkouts. Require at least three distinct surfaces in each seven-key sequence for each appearance and year. The bindings must also select the next day on the final Enter. [Frame results and verification](https://github.com/abouzoubaa/rustui2/pull/13#issuecomment-7439581937)

## R-PERF-1f acceptance of the existing calendar pairs

The five-pair acceptance rule applies to the original readings below. The largest change is the worst of the ten unrounded CPU and wall changes. Both arms qualified A/A on every comparison. [Measurement rule](../../../perf/MEASUREMENT_RULES.md#neutral-or-better-acceptance-for-five-matched-pairs)

| Calendar change | Workload | Reference | Original verdict | Largest change | Additional acceptance |
| --- | --- | --- | --- | ---: | --- |
| Month count | calendar | Previous change | GAIN | -37.356% | NEUTRAL-OR-BETTER |
| Month count | calendar | v0.6.0 | INCONCLUSIVE | +0.832% | NEUTRAL-OR-BETTER |
| Month count | calendar-wide | Previous change | GAIN | -36.874% | NEUTRAL-OR-BETTER |
| Month count | calendar-wide | v0.6.0 | INCONCLUSIVE | +3.956% | Does not qualify |
| Day identities | calendar | Previous change | INCONCLUSIVE | +0.083% | NEUTRAL-OR-BETTER |
| Day identities | calendar | v0.6.0 | INCONCLUSIVE | -2.553% | NEUTRAL-OR-BETTER |
| Day identities | calendar-wide | Previous change | GAIN | -3.253% | NEUTRAL-OR-BETTER |
| Day identities | calendar-wide | v0.6.0 | INCONCLUSIVE | -2.690% | NEUTRAL-OR-BETTER |
