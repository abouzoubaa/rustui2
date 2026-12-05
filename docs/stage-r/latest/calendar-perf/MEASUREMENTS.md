# Calendar navigation on GPUI Fast 0.1.20 and Kit 0.12.0

The release fixture cycles through Page Down, Right, Page Up and Left on an open RustUI date picker. It starts on January 15 in 2026 or 10000, warms 32 keystrokes, and draws after each key. It asserts that the binding changes only on confirmation. The final binding check succeeds even if both page keys were ignored.

The v0.6.0 picker handles the four arrow keys and returns for the other keys. On that release, Page Down and Page Up leave the month at January. Kit 0.12.0 also handles the page keys, so the same inputs alternate between February and January. The tagged picker draws once on each page key and twice on each horizontal arrow. The foundation draws twice on all four keys. The original two workload gates still apply. [Tagged picker](https://github.com/abouzoubaa/rustui2/blob/b9a7a5040188eb7ff44677c3e7476fdb8022e594/crates/rustui-gpui-component/src/time/date_picker.rs#L470) · [Foundation picker](https://github.com/abouzoubaa/rustui2/blob/9898328247c3143eff53c47fcacb983b7e0760c0/crates/rustui-gpui-component/src/time/date_picker.rs#L536)

The diagnostic control starts on January 31 and alternates Right and Left. It observes the month during the actual calendar render and checks that both releases reach February and return to January. This control isolates month-changing navigation shared by both releases. It supplements the original fixtures.

## Method

A scratch build on each source tree used the macOS foreground thread CPU clock. Entering a timed phase stopped the preceding phase, and leaving it restored that phase. The outer interval covered the dispatch, automatic drawing, explicit draw and arena clear. Separate buckets cover window bookkeeping, layout requests, Taffy solving, prepaint, paint, calendar construction, cell styling, date-grid arithmetic, the line-layout cache and native CoreText line creation. Walking the tree to count dirty nodes has its own observer bucket and is excluded from the reported total. Counts are per key. A dirty node is counted at each solve where its dirty flag is set. A layout request is counted at the retained layout engine's node claim. Shape hits and misses refer to the frame line cache; retained text can bypass it entirely.

Each diagnostic workload sampled 1,000 operations. The controls in the paired comparison use uninstrumented release binaries with the shipping G5 profile, damage disabled and display sync enabled. Each arm warms 32 navigation keys in the fixture. A separate warm-up run precedes the identical-binary A/A controls. The scored arms use 2,000 keys in batches of 100, process CPU per key and wall p10. Both metrics must qualify within ±3% on both arms before five alternating pairs are scored. The tag uses its own lockfile and the common RustUI calendar workload added to the benchmark harness.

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
