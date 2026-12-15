# Foundation known failures

### R-FIX-1c inherited full macOS release blockers

The table preserves the historical failures from the matched comparison that qualified the adapter ownership PR. Final closure of all three waits for the full macOS release check at phase close.

| Proposed ticket | Blocker | First failure |
| --- | --- | --- |
| R-AX-FOCUS | The foreground native window and floating panel both expose the window as the focused accessibility element instead of the named text input. | [Native focus assertion](https://github.com/abouzoubaa/rustui2/blob/cdb2bcf46240d3c7fe050ce0cd7976ca93d056ad/scripts/native-release/focused-element.swift#L47) |
| R-FMT-WORKSPACE | The full pinned workspace formatter reports differences in 21 files. | [First formatting difference](https://github.com/abouzoubaa/rustui2/blob/cdb2bcf46240d3c7fe050ce0cd7976ca93d056ad/crates/rustui-gpui-base/src/alert_dialog.rs#L1) |
| R-APPLE-CLIP-FIXTURE | The Apple layers test module references a rounded-clip fixture that the formatter cannot load. | [Missing module](https://github.com/abouzoubaa/rustui2/blob/cdb2bcf46240d3c7fe050ce0cd7976ca93d056ad/crates/rustui-gpui-fast-apple/src/fast/layers/tests.rs#L31) |


#### Local macOS release blocker receipts

| Proposed ticket | Current local evidence | Closure |
|---|---|---|
| R-AX-FOCUS | **NOT REPRODUCED** on `e5caea5b3ef0adfd8aafdb998deac976fe3d66c4`. The pinned `headstart` focus binary passed the unchanged Swift probe. The normal window and floating panel each reported `AXTextField` titled `RustUI release focus`. | Full `verify-release.sh macos` pending at phase close. |
| R-FMT-WORKSPACE | **FIXED LOCALLY** at `839d7dea1295a754fd9bf479454e3f3a468e50fd`. Pinned rustfmt changed exactly the 21 inherited files and cleared all 54 baseline hunks. Release formatting and `check.sh` exited 0. Before and after each recorded 1,925 passed, zero failed, seven ignored and 33 filtered, with nine work-budget workloads and nine expected rejections. The owned-source verifier and native release preflight passed on both commits. | Full `verify-release.sh macos` pending at phase close. |
| R-APPLE-CLIP-FIXTURE | **NOT REPRODUCED** on `e5caea5b3ef0adfd8aafdb998deac976fe3d66c4`. The release format step reported no missing module after the PC-9 fixture recovery. The post-format release check exited 0. | Full `verify-release.sh macos` pending at phase close. |

Local evidence is in `target/r-ax-focus-repro/` and `target/r-fmt-workspace-fix/`. No full release run was made for these receipts.

#### macOS release executable checkout path

On `56515aa1`, full local run `20261215T001747Z` passed R-AX-FOCUS, R-FMT-WORKSPACE and R-APPLE-CLIP-FIXTURE. The full release exited 1 at the [literal checkout-path check](../../../scripts/verify-release.sh#L192). The five checkout path occurrences were Mach-O `N_OSO` debug-map names for generated link objects. Rust source-path remapping does not rewrite those entries.

Adil approved scoping `CARGO_PROFILE_RELEASE_STRIP=debuginfo` to the macOS release build on 2026-12-15. The single rerun `20261215T004544Z` still exited 1 with `checkout path in executable`. Cargo reported the Playground artifact as fresh and reused the identical executable. The rerun did not produce a newly linked binary to qualify the strip setting. Packaging did not run. The retained function symbols support name-level backtraces. No dSYM was produced, and source-line crash symbolication is unproven. Both runs executed zero doctests and provide zero doctest coverage. Final native validation and R-LATEST-V remain open. See the [release ledger receipt](LEDGER.md#macos-release-oso-strip-attempt).

**Full macOS release PASS-LOCAL on 2026-12-15** in run `20261215T010152Z`. The linker OSO entries survived Cargo's default debug stripping. The owner-approved change reverted the redundant `CARGO_PROFILE_RELEASE_STRIP` override from `16b525bd`. The macOS recipe strips a private copy with `xcrun strip -S`, verifies its ad hoc signature, and uses that copy for the unchanged checkout-path check and for packaging. The executable supports name-level backtraces. No dSYM was produced. The packaged app has no distribution signature, and strict verification of the executable in its bundle context reported a resource-signature error. Integration-head validation and R-LATEST-V remain open. [Local release evidence](LEDGER.md#macos-release-with-a-stripped-copy)

#### macOS packaged app signing

**NOT signing-qualified.** In local release run `20261215T010152Z`, the staged stripped executable passed `codesign --verify --strict` with its ad hoc signature. The packaged app failed strict verification in bundle context with `code has no resources but signature indicates they must be present`. The executable bytes match the verified staged copy. Owning gate: not yet determined. [Signing receipt](LEDGER.md#macos-packaged-app-signing-receipt)

The locked, offline macOS workspace check and Clippy pass on GPUI Fast 0.1.20 and GPUI Kit 0.12.0. The two historical exact typing-budget failures are covered by the [L-0202 owner decision](#owner-decisions). The R-PERF-1 table tracks performance separately. The ledger IDs identify who owns the next test or port. They do not establish a root cause.

## R-PERF-3 log append

All five log-append pairs qualified against v0.6.0. The median changes were +0.45% CPU and +0.26% wall p10 (NEUTRAL). The independent log ceiling returned PASS at 0.5570 ms CPU/append and 0.5165 ms wall p10. The retained-layer Metal oracle matched a full redraw on 141/141 frames. Eleven of 14 P3b workloads passed. Middle Enter Immediate exceeded both ceilings. String-close Immediate and Total remain PENDING after unstable CPU controls. Open editor relative timings, GPU/energy parity and live text-plus-caret latency still block final validation. [Raw pairs and original limits](log-perf/MEASUREMENTS.md)

## R-PERF-1f cold editor rows

First-paint Immediate comparisons against v0.6.0 on the grouped-span build were PENDING (A/A) for middle Enter, INCONCLUSIVE for block close and INCONCLUSIVE for string close. Thirteen of fourteen original P3b rows passed. On middle Enter, 0.8266 ms CPU/key met the ticket target and 0.7798 ms wall p10 exceeded the original 0.7718545 ms ceiling. The qualified wall regression blocks acceptance. Log append and the text-plus-caret presentation gate retain their separate acceptance requirements. All nine injected-work controls still reject extra work.

The original final ordinary and extended calendar rows retain their INCONCLUSIVE classifications and both meet NEUTRAL-OR-BETTER. The independent equal-action comparisons both earned GAIN. [Five-pair evidence and individual controls](editor-1f/MEASUREMENTS.md#results-from-the-frozen-builds)

## R-LATEST-7 native platforms

The first Ubuntu build succeeded with 15 RustUI library failures. All 1,470 library tests passed once the fixtures selected all with the host keymap. The Playground test `f0_tab_switch_keeps_rows_and_editor_text_and_caret` then failed with “editor text was not retained” under the macOS document-start shortcut. The fixture now sends Ctrl-Home on Linux and Windows. The next hosted Linux workspace test run passed with the original assertions.

The Linux workspace build and tests pass. Both Wayland and X11 controls open and draw a native window on the tag and the R-LATEST-7 branch. The Wayland fixture runs Weston inside Xvfb for an input seat and starts RustUI with `DISPLAY` unset. It checks for a native output because neither Fast version designates a primary Wayland display.

The Windows workspace build and tests pass on hosted Windows Server 2025. The Windows Lab counts kernel and user CPU through `GetProcessTimes` (L-0242), and rejects requests for the macOS-only native-event driver (L-0243). These paths have passing Windows tests.

| Resolved Windows check | First error | Ledger |
| --- | --- | --- |
| Tagged Fast 0.1.14 library controls | The linked test executable exits `0xc0000139` (`STATUS_ENTRYPOINT_NOT_FOUND`) before running tests on both Server 2022 and Server 2025. | L-0238, L-0239 |
| Current Fast 0.1.20 compositor and scheduling controls | The linked Fast 0.1.20 test executable exited with the same loader error on Server 2025. | L-0238, L-0239 |

Both suites pass after the scratch test link embeds each release's application manifest for `TaskDialogIndirect` in Common Controls v6. Interactive DirectX pixel parity and first paint after idle remain PENDING. The relevant test requires an interactive desktop and was ignored in hosted CI. [Windows API requirement](https://learn.microsoft.com/en-us/windows/win32/api/commctrl/nf-commctrl-taskdialogindirect)

## Resolved calendar library tests

Both original extreme-year tests now pass. The v0.6.0 keyboard fixture also passed the inward steps and the four jiff boundary transitions in a detached test worktree. The table retains the previous failures.

| Failing test | Assertion location | First error | Ledger |
| --- | --- | --- | --- |
| `components::input::date_picker::tests::keyboard_selects_day_after_chrono_minimum` | `crates/rustui/src/components/input/date_picker.rs:579:32` | assertion left == right failed (actual Some(-262143-01-01), expected Some(-262143-01-02)) | L-0191 |
| `components::input::date_picker::tests::keyboard_selects_day_before_chrono_maximum` | `crates/rustui/src/components/input/date_picker.rs:579:32` | assertion left == right failed (actual Some(+262142-12-31), expected Some(+262142-12-30)) | L-0191 |

## Owner decisions

- **L-0202, 5 Dec 2026.** The owner accepted the indent-guide difference against v0.6.0 and approved exact counts of 451 views, 4,045 layout nodes and 6,760 prepaints for both 200-key typing modes. The historical expectations were 452, 4,048 and 6,764. Both modes still require 223 frames. The earlier entries below retain the disposition at the time of each run. [Light comparison](editor-1d/light-comparison.png) · [Dark comparison](editor-1d/dark-comparison.png) · [401-frame comparisons per mode and appearance](editor-1d/pixel-comparison.json)
- **Levien shadows.** The light and dark pixel comparison still awaits owner review. [Rendering evidence](RENDERING.md)

## R-PERF-1 blockers for R-LATEST-V

The owner authorized PR #9’s merge into the foundation while performance remained open. R-PERF-1 must resolve every row with the original P3b ceilings, A/A qualification and five alternating matched pairs against v0.6.0. These rows block R-LATEST-V and the merge into main. [PR #9](https://github.com/abouzoubaa/rustui2/pull/9) · [Timing evidence](LEDGER.md#focused-matched-headless-comparisons)

| Workload | Open evidence from PR #9 |
| --- | --- |
| Middle Enter Immediate | Five-pair regression, +13.87% CPU and +12.08% wall p10. Unqualified in the P3b ceiling run. |
| Middle Enter Total | Five-pair gain. The P3b ceiling run still needs a qualified result. |
| Log append | Five-pair regression, +4.39% CPU and +4.20% wall p10. Both P3b ceilings exceeded. |
| Block-close Immediate | Previous five-pair regression. Unqualified in the latest P3b ceiling run. Three of five fresh pairs completed. |
| Block-close Total | Previous P3b ceiling miss. The latest P3b row qualified within its ceilings, with three of five fresh pairs complete. |
| String-close Immediate | Previous five-pair regression. Both latest P3b ceilings exceeded. Three of five fresh pairs completed. |
| String-close Total | Latest P3b row qualified within its ceilings. Three of five fresh pairs completed. |
| Warm typing Immediate | Inconclusive across five pairs. |
| End Enter Immediate | Inconclusive across five pairs. End Enter Total qualified as neutral. |
| Scroll | Latest P3b row qualified within its ceilings. Five-pair result inconclusive after one wall p10 pair exceeded +3%. |

The R-LATEST-6a rerun passed all 14 ceilings at v0.6.0. All 14 branch rows qualified their A/A control. Middle Enter Immediate, block-close Immediate and Total, string-close Immediate, log append and scroll exceeded an original ceiling. Five matched pairs also left start Enter Immediate and end Enter Total inconclusive. R-PERF-1 must clear those timings before final validation. The existing test and threshold files are unchanged.

### R-PERF-1 five-pair disposition

Five pairs against both baselines completed for all 14 rows. Against v0.6.0, three rows regressed, eight were inconclusive, one was neutral and two gained. Twelve of 14 still block on their five-pair verdict or their absolute ceiling. Both exact typing-work gates also remain open. [Pair-by-pair results](LEDGER.md#five-paired-runs-against-each-baseline)

- **REGRESSION** `block-close.immediate`, `newline-middle.immediate`, `string-close.immediate`.
- **INCONCLUSIVE** `block-close.total`, `log`, `newline-end.immediate`, `newline-end.total`, `newline-start.immediate`, `string-close.total`, `typing.immediate`, `typing.total`.
- **NEUTRAL** `scroll`.
- **GAIN** `newline-middle.total`, `newline-start.total`.

Applying the same rule to the pre-ticket and tagged arms of these five blocks yields nine blocking rows before the changes and twelve after. Warm typing Total and start/end Enter Immediate moved from neutral to inconclusive. Log moved from regression to inconclusive and scroll became neutral, but both still miss an absolute ceiling. The two exact typing-work failures persist on both builds.

### R-PERF-1 absolute ceilings

The frozen release passed 14/14 rows. The pre-ticket build qualified all 14 and passed 8/14. The candidate passed 7/14, exceeded the same six qualified rows and left warm typing Immediate unqualified (CPU A/A −5.12%). P3b exited 1 on its qualified regressions before a retry. Each row must pass both its original CPU and wall-p10 ceilings. Values are milliseconds per operation.

| Workload | CPU ceiling | Candidate CPU | Wall p10 ceiling | Candidate wall p10 |
| --- | ---: | ---: | ---: | ---: |
| newline-middle.immediate | 0.8505 | 0.9022 | 0.7719 | 0.8305 |
| block-close.immediate | 0.8609 | 0.8631 | 0.7646 | 0.7867 |
| block-close.total | 15.1841 | 15.3524 | 14.6996 | 14.7823 |
| string-close.immediate | 0.8524 | 0.9097 | 0.7778 | 0.8264 |
| scroll | 0.1490 | 0.1492 | 0.1343 | 0.1337 |
| log | 0.5880 | 0.5971 | 0.5398 | 0.5493 |

### R-PERF-1 typing work and pixel parity

Both typing modes still require 452 view renders, 4,048 layout nodes and 6,764 prepaints for the scripted sequence. The candidate was compared with the recorded native v0.6.0 Metal oracle at startup and at the first painted revision and settlement of each of 200 keys. For each mode, text, selection, cursor offset and caret geometry matched on 401/401 captures. Full-frame RGBA matched on 0/401, including the initial frame. Against a fresh capture from the exact pre-ticket head, all 401 borrowed-mode RGBA hashes, text hashes and caret states matched the candidate. The tag difference predates these two changes. L-0202 stays open. The owner’s condition for a budget change has not been met.

### R-PERF-1c startup pixel difference

L-0202 stays open. Startup readback at 2,400 × 1,600 pixels differed from v0.6.0 at 5,900 pixels, all inside x=204…236, y=162…1461 (inclusive). Pre-ticket, candidate split and candidate unsplit images were byte-identical. Omitting only the editor indent-guide paint call on both versions eliminated the entire startup RGBA difference. No alpha pixels changed. Both typing budgets and the owner’s parity requirement still apply. [Measurements and primitive ownership](LEDGER.md#r-perf-1c-rounded-quad-split)

The rounded diagnostic remains opt-in. Removing the split increased qualified GPU readback times during typing and middle Enter. The cached interior also regressed against the split on qualified first-paint GPU comparisons for typing (+11.55%) and string close (+10.53%). Warm typing with the cached interior was CPU-neutral against the shipping split. Cached string-close Immediate regressed against v0.6.0 by 8.51% CPU and 5.80% wall p10. The shipping split stays enabled. Energy per operation and cached scroll/log CPU comparisons against both reference releases remain pending. The cached-interior experiment and CPU qualifications are tracked in the [rounded-quad ledger](LEDGER.md#r-perf-1c-rounded-quad-split).

The final shipping split passed 9/14 original P3b rows. Four had qualified ceiling failures: block-close Immediate (wall p10), block-close Total (CPU and wall p10), string-close Immediate (both), and log append (both). Middle Enter Immediate measured 0.8729 ms CPU/key against the 0.831 ms ticket target, but its +4.12% CPU A/A prevented qualification. [Per-row controls and five-pair results](LEDGER.md#isolated-paired-measurements)

Exact-code CI first stopped at the formatting check in [rendering_parity.rs, line 103](https://github.com/abouzoubaa/rustui2/blob/c3f5666811d69b2be5cc82a801218817cba08dbf/crates/rustui/tests/rendering_parity.rs#L103). The pinned formatter wrapped the existing pixel equality assertion in a0a28a4d7. The complete workspace formatting command then exited 0 locally. Linux and Windows passed on the original code head. [Failed source step](https://github.com/abouzoubaa/rustui2/actions/runs/47420866625/job/145349122070)

The additional Apple crate lib-test invocation stops before executing the pointer-identity unit test. `src/fast/layers/tests.rs:31` expects the upstream sibling `gpui` directory. Recreating the original Core and Linux source locations in a scratch tree exposed missing upstream test-font assets (`src/fast/color_bitmap_fonts.rs:51`, `src/fast/font_fallbacks.rs:95`). This is a test-fixture packaging failure. The normal native workspace fixture independently rendered and replayed the same scene with a real cached Metal buffer, checked byte-identical pixels, and verified the upload count stayed constant.

### R-PERF-1d editor first paint

L-0202 stays open for owner visual approval. In each of four 401-frame sequences (two typing modes, light and dark), the candidate matches the pre-ticket build on every full Metal frame. Against v0.6.0, text and caret match 401/401 and full-frame RGBA matches 0/401. Replaying the same scenes after removing only the indent-guide primitive yields 401/401 matching images per sequence. Both exact typing workloads remain at 451 views, 4,045 layout nodes and 6,760 prepaints against budgets of 452, 4,048 and 6,764. All nine injected-work controls still reject extra work.

On the isolated tab-stop change, middle Enter Immediate remains PENDING for both comparisons. Identical candidate binaries differed by +3.97% CPU. The candidate’s descriptive median was 0.886 ms/key in the blocks collected for the qualified Total timer, above the 0.831 target. Middle Enter Total gained against v0.6.0. Block-close Immediate and Total were inconclusive against v0.6.0. Both string-close comparisons against v0.6.0 remain pending after failed A/A. Warm typing also remains pending because candidate Immediate failed its control. The native probe identified the eliminated space measurement on the tagged engine as well. The remaining window-only shape counts preserve the original gap. [Individual A/A and scored pairs](editor-1d/README.md#paired-headless-cpu-and-wall-results)

The independent unmodified P3b gate qualified all 14 rows on its first control. Nine passed. The five qualified failures are middle Enter Immediate, block-close Immediate and Total, string-close Immediate and log append. Middle Enter measured 0.8908 ms CPU/key and 0.8189 ms wall p10. Both absolute limits and the owner’s 0.831 ms CPU target remain blocking. The isolated comparisons and the original absolute gate use independent binaries and controls. [Original limits and measurements](editor-1d/p3b.json)

On the implementation head `ea8d92966`, hosted Linux and Windows passed. Source CI’s first real failure was the existing typing work assertion, 451 measured views against 452 required. The same check then reported both typing modes’ node and prepaint mismatches. All nine injected operations were rejected. This is a test failure. [Exact-head source job](https://github.com/abouzoubaa/rustui2/actions/runs/47437777338/job/145407475268) · [Budget assertion](../../../scripts/check_work_budgets.py#L39)

[Light comparison](editor-1d/light-comparison.png) · [Dark comparison](editor-1d/dark-comparison.png) · [All frames and paint inputs](editor-1d/README.md) · [Timing disposition](LEDGER.md#r-perf-1d-editor-first-paint)

### R-PERF-1e source rows and gutter probes

The isolated source-row change passed 10 of the 14 original P3b ceilings. Middle Enter Immediate measured 0.8957 ms CPU/key against the owner’s 0.831 ms target. Block-close Total, string-close Immediate and log append also exceeded their original limits. No performance item closed on this result. [Source-change absolute readings](editor-1e/source-p3b.json)

The final unfiltered binary qualified all 14 P3b rows on its first A/A. Ten passed. CPU results for the four misses were 0.8695 ms/key for middle Enter Immediate, 15.2172 ms/key for block-close Total, 0.8738 ms/key for string-close Immediate and 0.5902 ms/append for log. Block-close Immediate passed at 0.8337 ms/key. In the independent five-pair run, middle Enter Immediate was 0.8715 ms/key; the 0.831 target remains open. [Original limits and all final readings](editor-1e/gutter-p3b.json)

The editor’s previous-row settings key records the font descriptor without a font-registration epoch. Fast’s lower exact and recent shape caches do invalidate on font registration. The edit fixtures held both epochs at zero. Reusing an otherwise identical row across a font installation remains unverified. [Cache keys and observed misses](editor-1e/source/README.md)

L-0202 still requires the owner's indent-guide visual decision. Its normal and copy-text typing counts use their original budgets. Log append and both calendar navigation workloads retain their independent acceptance gates. [Isolated comparisons and P3b ceilings](editor-1e/MEASUREMENTS.md) · [Native first-paint and selection fixtures](editor-1e/README.md)

On implementation commit `69adc672b`, hosted Linux and Windows passed. The source job’s first failing assertion was the L-0202 typing budget, 451 views against 452, followed by the previously recorded layout and prepaint mismatches. All nine injected controls rejected the extra work. Both conditional jobs were skipped. The code review completed on that commit with zero findings. [Source job and full log](https://github.com/abouzoubaa/rustui2/actions/runs/47457225674/job/145473780114) · [Failing assertion](https://github.com/abouzoubaa/rustui2/blob/69adc672b37c6dc92c085c86ee72dffe90e52a8a/scripts/check_work_budgets.py#L39)

## Calendar timing blockers for R-LATEST-V

Both R-LATEST-6a calendar fixtures qualified A/A and regressed in all five pairs against v0.6.0. The ordinary result also qualified as neutral against the last foundation commit before the ticket. [Calendar workload, controls and profiles](LEDGER.md#r-latest-6a-calendar-timing)

| Workload | Median paired CPU / wall p10 change vs v0.6.0 | Disposition |
| --- | ---: | --- |
| Ordinary picker navigation | +47.24% / +77.26% | Predates R-LATEST-6a. Window layout and prepaint dominate the profile. |
| Extended-year picker navigation | +51.98% / +84.18% | The foundation had no active extended-year navigation to compare. The v0.6.0 regression remains open. |

On R-PERF-2, removing the unchanged month-count notification reduced calendar grid builds from two to one per key. All five pairs improved against the preceding head. Against v0.6.0, the ordinary and extended comparisons both remain INCONCLUSIVE on the combined CPU and wall criteria. The historical page keys leave the month unchanged on v0.6.0 and change it on Kit 0.12.0. The original workload gates remain in force. [Per-key costs, work counts and all five pairs](calendar-perf/MEASUREMENTS.md)

The bounded day-grid change removed all repeated date formatting from both warmed workloads. In its five qualified pairs against v0.6.0, ordinary median CPU / wall p10 changed by −11.73% / −4.33% and extended by −9.13% / −2.98%. Both remain **INCONCLUSIVE**. One ordinary and three extended wall readings missed the −3% gain threshold. The extended workload gained against the unchanged-count fix. Every original ceiling and both calendar gates remain in force. [Five pairs and control readings](calendar-perf/MEASUREMENTS.md#reusing-immutable-day-identities)

The final candidate’s separate P3b run exited 2 after the Mac switched to battery during measurement. Zero of 14 ceilings qualified on that run. The switch followed completion of the paired calendar measurements. [Original ceiling readings and disqualification](calendar-perf/cell-p3b.json)

On the authorized AC repeat, 11 of 14 ceilings passed. String-close Immediate exceeded CPU (0.8672 ms against 0.85235) and wall p10 (0.7957 against 0.77783375). Log append exceeded CPU (0.5896 against 0.5879775) and wall p10 (0.5468 against 0.5398225). Middle Enter Immediate remains PENDING at +3.02% CPU A/A. Both qualified overruns and the unqualified middle Enter remain blockers for R-LATEST-V. [Per-row controls and limits](calendar-perf/cell-p3b-ac.json)

The final R-PERF-2 calendar workloads each meet the owner’s additional NEUTRAL-OR-BETTER rule. Their historical five-pair classifications remain INCONCLUSIVE. The largest unrounded changes across the ten scored values were −2.553% ordinary and −2.690% extended. The earlier extended month-count fix had a +3.956% reading and does not qualify against the tag. [All eight comparisons](calendar-perf/MEASUREMENTS.md#r-perf-1f-acceptance-of-the-existing-calendar-pairs)

## Mandatory R-LATEST-3 release-source acceptance

All six cases below passed on Fast 0.1.20 and at the v0.6.0 tag in R-LATEST-3. The table preserves their earlier failure messages. R-LATEST-6 updates the draw-first source assertion for the revised highlighter adapter under the same ordering and stale-result requirements. Performance acceptance remains open.

At the R-LATEST-1 checkpoint the native preflight accepted the latest package imports, the offline external consumer and all 1,000 vendor origins. Release-source passed notice freshness, 17 native behaviour checks and both inspector tests. Its Python group still has six failures. The owner independently verified that the source suite at both 22b76fb and 6340b08 passed 798 of 804 tests and failed the same six below. R-LATEST-3 must exercise pool and scope defaults, coalescing, both ordering/admission paths, frame-source handoff and capacity on live Fast 0.1.20. Keep the v0.6.0 reference checks and the API, behavior, performance and single-engine gates. All six named historical controls passed again against the tagged source during R-LATEST-2. All six equivalent live cases must pass on Fast 0.1.20 for R-LATEST-3 acceptance.

| Failing test | First error | Ledger |
| --- | --- | --- |
| `test_g5_candidate.CandidateStateTests.test_exact_pool_and_scope_tests_and_default_off` | FileNotFoundError: [Errno 2] No such file or directory: 'crates/rustui-gpui-fast-apple/src/fast/immediate_present.rs' | L-0138 |
| `test_g5_draw_first.DrawFirstTests.test_candidate_surface_coalescing_state` | FileNotFoundError: [Errno 2] No such file or directory: 'crates/rustui-gpui-fast/src/fast/change_present.rs' | L-0118, L-0144 |
| `test_g5_draw_first.DrawFirstTests.test_cpu_admission_precedes_all_runtime_scene_builds` | FileNotFoundError: [Errno 2] No such file or directory: 'crates/rustui-gpui-fast/src/fast/immediate_present.rs' | L-0126, L-0138 |
| `test_g5_draw_first.DrawFirstTests.test_draw_first_is_queued_after_local_edit_before_legacy_effects` | ValueError: substring not found for window.fast_draw_after_edit(cx) before cx.emit(InputEvent::Change) | L-0126, L-0155 |
| `test_g5_frame_sources.FrameSourceTests.test_runtime_selection_and_generation_safe_handoff` | FileNotFoundError: [Errno 2] No such file or directory: 'crates/rustui-gpui-fast-macos/src/fast/frame_pacing.rs' | L-0127 |
| `test_g5_present_order_safety.PresentOrderSafetyTests.test_order_source_drain_dirty_retry_and_legacy_capacity` | FileNotFoundError: [Errno 2] No such file or directory: 'crates/rustui-gpui-fast/src/fast/present_order.rs' | L-0146 |

At the R-LATEST-2 checkpoint the optional `p2-motion-diagnostics` Lab build also stopped at `apps/rustui-lab/src/g0/motion.rs:45` with E0425. Its configuration log reads `gpui::fast_coalesce_enabled()`, which Fast 0.1.20 does not export. R-LATEST-3 owns the diagnostic together with L-0118 and L-0144. It must report the actual coalescing state. The round 2 display-sync probe uses the ordinary G0 scroll workload on both versions.

## Historical deterministic Lab work budgets

All nine baseline workloads and their injected-extra-operation controls passed at v0.6.0. On latest, five normal workloads meet every counter budget: hover, both scroll configurations and both drag configurations. Four workloads fail. Eight injected operations produced a rejected measurement. The idle control failed its own runtime assertion before comparison. For typing and log, the normal measurements already differ from the baseline, so an extra-operation rejection alone does not establish parity.

The shared test is `g0::budgets::scripted_work_counts`. Its fixtures retain the original operations and the thresholds in `perf/budgets.toml`. The table gives the measured work counts on the first build checkpoint and the RTL slider revision, in that order. Five typing counts differed between runs. Both runs failed the same 17 comparisons and both idle assertions. The cause of the count variation remains unverified. Both increased and decreased counts fail exact-match metrics.

| Workload | Counter or failing assertion | Expected | Observed (first / revised) | Ledger |
| --- | --- | ---: | ---: | --- |
| `typing` | frames | 223 | 209 / 209 | L-0166–L-0173, L-0202 |
| `typing` | frame_max | 3 | 2 / 2 | L-0166–L-0173, L-0202 |
| `typing` | views | 452 | 839 / 839 | L-0166–L-0173, L-0202 |
| `typing` | layout_nodes | 4048 | 5620 / 5620 | L-0166–L-0173, L-0202 |
| `typing` | layout_leaves | 2 | 3 / 3 | L-0166–L-0173, L-0202 |
| `typing` | layout_dirty | 8 | 12 / 12 | L-0166–L-0173, L-0202 |
| `typing` | prepaints | 6764 | 9513 / 9513 | L-0166–L-0173, L-0202 |
| `typing` | injections_full | 0 | 10 / 12 | L-0166–L-0173, L-0202 |
| `typing_copy_text` | frames | 223 | 209 / 209 | L-0166–L-0173, L-0202 |
| `typing_copy_text` | frame_max | 3 | 2 / 2 | L-0166–L-0173, L-0202 |
| `typing_copy_text` | views | 452 | 839 / 839 | L-0166–L-0173, L-0202 |
| `typing_copy_text` | layout_nodes | 4048 | 5628 / 5620 | L-0166–L-0173, L-0202 |
| `typing_copy_text` | layout_leaves | 2 | 4 / 3 | L-0166–L-0173, L-0202 |
| `typing_copy_text` | layout_dirty | 8 | 16 / 12 | L-0166–L-0173, L-0202 |
| `typing_copy_text` | prepaints | 6764 | 9531 / 9513 | L-0166–L-0173, L-0202 |
| `typing_copy_text` | injections_full | 0 | 12 / 12 | L-0166–L-0173, L-0202 |
| `log` | rows | 3361 | 3300 / 3300 | L-0202 |
| `idle` | Unrelated view render at `apps/rustui-lab/src/g0/budgets.rs:149` | zero unrelated views | WindowState | L-0194, L-0202 |
| `idle` extra-operation control | Same runtime assertion before the budget comparison | comparison reached | WindowState | L-0194, L-0202 |

At the R-LATEST-1 checkpoint the complete native check exited 101. Its library and focused scene tests totaled 1,857 passed, 26 failed and 7 ignored. The isolated Lab adds nine normal workload evaluations (5 passed, 4 failed) and nine extra-operation controls (8 rejected, 1 failed before comparison). Counting each distinct failing library test, normal workload and release-source check once gives 36 open cases. The idle control shares the idle workload’s assertion.

## R-LATEST-2 rendering investigations

The tagged deterministic idle fixture completed 20 frames with 40 view renders. Its extra operation produced 21 frames and 42 renders. The branch reproduced 100 renders and the unrelated-view assertion. Caching the plugin view still produced 60 renders. An independent change omitting only the empty deferred notification layer produced 41, including a render of `WindowTouchSelectionOverlay`. Both trials failed the original 40-render assertion. Neither change was adopted. The root splice guard correctly rejects a deferred draw outside the rebuilt gaps. L-0202 remains open. See [native rendering](RENDERING.md) for the measurement control, pixel differences and Stage G coverage.

The tagged and latest native Stage G suites passed nine Metal proofs, 4,500 scroll-frame comparisons and the allocation checks at three sizes. The real Kit editor passed 3,000 partial-frame comparisons on each version. The Levien shadow comparison still needs owner visual approval. GPU time, energy and paired work-count acceptance remain open after the inconclusive A/A control.

The R-LATEST-2 `scripts/check.sh` run exited 101. Workspace libraries reported 1,856 passed, 26 failed and 7 ignored. The work-counter test passed, the CoreText group reported two passes and one failure, and all 15 native renderer tests passed. Across those Rust groups that gives 1,874 passed, 27 failed and 7 ignored. Five of nine normal Lab workloads passed and eight of nine injected controls produced the expected rejection. Counting each Lab evaluation once gives **1,887 passed, 32 failed and 7 ignored** for the full check. Idle failed the same assertion in both Lab evaluations.

The release-source run exited 101 at the plain CoreText test after notice verification. Its Python group ran separately and passed 798 of 804 tests, reproducing exactly the six mandatory R-LATEST-3 errors above. Counting distinct open cases as at the previous checkpoint gives **36 → 37**: the same 26 library tests, four workloads and six G5 checks, plus the new plain CoreText coverage.

Round 2 reproduced the same `scripts/check.sh` totals (exit 101 with 1,887 passed, 32 failed and 7 ignored) and the same failing test names and workloads. The existing mandatory suite remains at 37 distinct open cases. With the newly identified optional motion-diagnostic compilation failure above, the inventory now contains 38. The display-sync evidence gap is a separate measurement prerequisite. [Round 2 result](RENDERING.md#round-2-qualification)

## R-LATEST-3 scheduling checkpoint

The distinct failure count fell from **38 to 31**. All six G5 source errors and the motion-diagnostic compile error are fixed. The remaining cases are the same 26 workspace library tests, the CoreText hit test L-0102 and four Lab workloads. The six G5 controls and the nine native Metal proofs pass independently on both revisions. The rustui API gate exits 0 with an empty diff.

| Lab workload | v0.6.0 | Fast 0.1.20 | Remaining failure |
|---|---:|---:|---|
| Typing | 223 builds, 452 views, 6,764 prepaints | 209 builds, 839 views, 9,837 prepaints | Exact work budgets, including eight full injection passes against zero allowed |
| Copy-text typing | 223 builds, 452 views, 6,764 prepaints | 209 builds, 839 views, 9,837 prepaints | Same work-count failures |
| Idle | 20 frames, 40 views | 20 frames, 100 views | Unrelated WindowState render. The injected control also stops at the unrelated-view assertion. |
| Log | 3,361 rows | 3,300 rows | Exact row-count budget |

The production cadence calculation now drives virtual refreshes in the Lab. All nine tagged workloads and nine injected controls passed. On the branch five workloads and eight injected controls passed. A scratch trial suppressed the empty deferred notification layer and limited selection notifications to changed touch geometry. Idle still rendered the touch-selection overlay, with 41 views normally and 43 after injection against 40 and 42 on the tag. The trial was discarded. The full native check exited 101 with **1,887 passed, 32 failed and 7 ignored**, counting each Lab evaluation once. See [the combined qualification](RENDERING.md#r-latest-3-combined-measurement).

The independent synchronization gate passed both warmups. It failed during the tag’s first scroll A/A retry with four out-of-tolerance presentations outside qualifying gaps. This measurement blocker is tracked separately from the 31 functional cases. No cross-version timings were accepted.

## R-LATEST-4 editor and text

Distinct open cases fell **31 → 26**. The four L-0228 tab cases passed with their original assertions, including the Playground editor text-and-caret case. The L-0102 plain Hebrew CoreText fixture also passed, including its interior caret checks. The remaining cases are the 22 workspace library tests above and four deterministic Lab workloads. The negative idle control hits the same assertion as normal idle. [Stage P evidence](LEDGER.md#r-latest-4-editor-and-text)

| Scene | v0.6.0 | Latest | Gate |
| --- | --- | --- | --- |
| Typing, borrowed text | 223 frames, 452 views, 4,048 layout nodes | 224 frames, 1,123 views, 6,308 nodes | Fail |
| Typing, copy text | 223 frames, 452 views, 4,048 layout nodes | 224 frames, 1,123 views, 6,308 nodes | Fail |
| Idle | 20 frames, 40 views | 20 frames, 100 views | Fail, unrelated root/overlay renders |
| Log | 3,361 rendered rows | 3,300 rendered rows | Fail, exact count |
| Hover | 2,700 rows | 2,700 rows | Pass |
| Scroll, slot off / on | 200 frames, 6,716 primitives each | Same in both modes | Pass / pass |
| Drag, slot off / on | 300 frames, 2,400 primitives each | Same in both modes | Pass / pass |

**Typing.** The previous checkpoint counted 839 views in 209 frames and at least 5,620 layout nodes. Type-level counters showed the styled editor state was absent from those totals. L-0235 now registers it exactly once per render. In 224 frames the latest trace counted 224 renders each for the editor, its host, Kit Root, WindowState and WindowTouchSelectionOverlay, plus three single renders. On the tag the editor and host rendered 223 times each and six ancillary views rendered once each. The branch ran zero full injection and highlight queries, matched the tag’s three-frame maximum, and still exceeded the layout and prepaint budgets (10,836 prepaints vs 6,764). Computing colours off-thread and suppressing notifications when the visible result is unchanged reduced redundant work. Three independent processes per mode produced identical reported work counts within each mode, including allocations. Each of the six recorded 224 frames, 1,123 views, 6,308 layout nodes and 10,836 prepaints. Borrowing allocated 382,206,403 bytes per workload, compared with 715,123,852 when copying. Both typing gates stay open under L-0202. No timing result is associated with these counts.

A second disposable probe attributed each newly computed layout bound to the view issuing the bounds request, including parent bounds computed by that request. The probe reconciled exactly to the unmodified counter in both runs.

| Typing layout-bound requester | v0.6.0 | Latest | Difference |
| --- | ---: | ---: | ---: |
| Kit WindowState | 7 | 1,568 | +1,561 |
| Kit Root | 449 | 1,120 | +671 |
| EditorState | 2,477 | 2,500 | +23 |
| RustUI component host | 892 | 896 | +4 |
| Outside an attributed view | 223 | 224 | +1 |
| **Total** | **4,048** | **6,308** | **+2,260** |

Root and WindowState account for 2,232 of the 2,260 additional layout nodes. R-LATEST-6 must also rerun both typing variants when repairing the shared root layers. The remaining 28 nodes and the extra frame are still R-LATEST-4 work.

**Idle.** Every one of the 60 excess renders is accounted for by 20 renders each of Kit Root, WindowState and the touch-selection overlay. Base mounts each plugin view under its [root](../../../crates/rustui-gpui-base/src/root.rs), and Component mounts the touch overlay as a child of [WindowState](../../../crates/rustui-gpui-component/src/root.rs). The overlay renders even when it returns an empty div. The focused input and its host each render 20 times on both revisions. R-LATEST-6 owns the shared root/overlay invalidation; idle blinks still have to meet the original gate. The same root renders account for most of the typing excess.

**Log.** The row-range trace showed matching visible tail rows and measurement rows on both versions. On promotion only the tag requested `909..970` in addition. Those 61 offscreen rows account for the full difference. Fast #170 deliberately paints the visible rows on promotion and grows overscan on subsequent frames. The exact gate stays open under L-0202. The owner decision is how to reconcile upstream’s reduced promotion work with the existing exact log-row requirement. [Upstream change and tests](https://github.com/longbridge/gpui-fast/commit/a6bf056ba4b9a1b9fa3413aab38fce2ad0479288)

The full native check exited 101. Rust test groups reported 1,880 passed, 22 failed and 7 ignored. The nine normal workloads contributed five passes and four failures; the nine injected controls contributed eight passes and the idle assertion failure. Across all groups, **1,893 passed, 27 failed and 7 ignored**. The v0.6.0 Lab passed all nine workloads and rejected all nine injected operations. The paired timing and energy gates for rendering, scheduling and Stage P remain deferred. Levien shadows remain pending owner review.


## R-LATEST-5 accessibility, input and IME

The focused run passed 221 RustUI library cases and the Playground list, grid and editor resize check. The dialog text field receives native test-window key input when it opens and reopens. Tab and Shift-Tab stay inside the dialog. Escape returns focus to the trigger. A removed focused child falls back to the first eligible child on reactivation. The drawer cannot tab into the background and a removed modal owner releases its guard. [Accessibility and modal cases](LEDGER.md#r-latest-5-accessibility-input-and-ime)

| Input source | Preedit | Candidate choice supplied to input handler | Commit and binding | Cancel | UTF-16 caret and candidate anchor | Native input source and candidate panel |
| --- | --- | --- | --- | --- | --- | --- |
| Arabic | Pass | Pass | Pass | Pass | Pass | PENDING |
| Japanese | Pass | Pass | Pass | Pass | Pass | PENDING |

The same test adds preedit after a surrogate pair on the preceding line and exercises nonempty marked text, candidate replacement, empty preedit, committed selection and anchor geometry. It passed on a disposable v0.6.0 checkout and on latest. The native input source, its candidate UI and physical keyboard interaction require the manual check.

**Log.** The Metal test `log_scene_pixels_match_full_redraw_through_layer_promotion` compares 141 full-size frames at 2× using the Lab log surface, real CoreText glyphs and independent Metal renderers. It covers the initial unpromoted frame, 100 appends, promotion, and 40 wheel frames with movement in both directions and continued reuse. All pixels matched. The owner-approved exact budget passes at 3,300 rows. The extra-operation control builds 3,333 and is rejected. All other budgets remain active.

**Typing.** At operation 194 of the 200-key workload, the edited pre-parse tree extended a single-line Rust type declaration into the next row. That added a temporary gutter fold marker. The worker’s colours were unchanged, but removing the marker invalidated the editor and built a second frame. The port trims trailing whitespace from changed nodes when deriving provisional folds. The fully parsed tree still supplies the authoritative folds. An intermediate run built 223 frames with 6,276 layout nodes. The last eight extra editor nodes came from provisional fold icons when Enter split adjacent Rust line-comment text at operations 86 and 171. The scope check now rejects a provisional multi-line Rust line comment as a fold. Both variants build 223 frames and compute 6,268 nodes, with two measured leaves and eight dirty nodes. The frame, leaf and dirty-node counts match v0.6.0. The 2,220-node difference versus the tag’s 4,048 nodes belongs to Kit Root and WindowState in R-LATEST-6. The full typing budgets remain active.

Distinct open cases fell **26 → 7**. The full native `scripts/check.sh` run exited 101 with **1,914 passed, 8 failed and 7 ignored** across all test groups. The seven open cases are four workspace tests and three normal Lab workloads. The idle extra-operation control hits the same unrelated-view assertion as normal idle.

## R-LATEST-6 widgets, theme, RTL and Root

The original Arabic locale-switch and HSLA/hex tests pass without changing their assertions. The root's inactive toast layer no longer forces a full rebuild on each caret blink or edit. The touch overlay observes actual touch activity and reuses its empty surface while inactive. Live toasts still follow the window on resize, and a long press mounts the edit menu, whose Copy action closes the menu and preserves the selection. Those two controls pass on v0.6.0 and latest.

| Lab workload | v0.6.0 | R-LATEST-6 | Gate and injected extra operation |
| --- | --- | --- | --- |
| Typing | 223 frames, 452 views, 4,048 nodes, 6,764 prepaints | 223 frames, 451 views, 4,045 nodes, 6,760 prepaints | Exact gate fails on the three reduced counts. Extra operation rejected at frame 224. |
| Copy-text typing | 223 frames, 452 views, 4,048 nodes, 6,764 prepaints | 223 frames, 451 views, 4,045 nodes, 6,760 prepaints | Exact gate fails on the three reduced counts. Extra operation rejected at frame 224. |
| Idle | 20 frames, 40 views | 20 frames, 40 views | Pass. Extra operation rejected at frame 21. |

The first trial removed the empty deferred layer and mounted the touch overlay only when a snapshot existed. It still rendered WindowState once during idle (41 renders) and both typing variants produced 451 views, 4,049 nodes and 6,763 prepaints. The second trial decoupled the touch overlay from ordinary caret changes. Both typing cases stay active under L-0202. The exact budgets and their counting paths are intact.

PR #8’s native release preflight at f96eb69a rejected the Lab’s direct macOS dev-dependency on `gpui-fast-apple`. The RustUI test-support context now owns the same Metal factory. The original dependency-boundary check and native preflight pass, and the restored release notice binding verifies against Cargo.lock. [Original CI run](https://github.com/abouzoubaa/rustui2/actions/runs/47237930548/job/144721699708)

The final `scripts/check.sh` run exited 101 with **1,918 passed, 4 failed and 7 ignored**. The four distinct open cases are the two exact typing workloads and the two extreme-year date tests. All nine extra-operation controls rejected the extra work. The original log pixel comparison still passed all 141 frames after the RustUI test-context change, and the exact log gate passed at 3,300 rows with 3,333 rejected.

The original R-LATEST-6 source run passed 23 native controls and 809 of 810 source tests. `test_draw_first_is_queued_after_local_edit_before_legacy_effects` (L-0126, L-0155) expected the old borrow spelling and failed on the foundation as well. The original test still passes at v0.6.0. The follow-up keeps the draw-before-effects ordering assertion and checks that actual revision and text comparisons reject a stale result before any syntax, cache or fold update. The adapter publishes fold state only after both checks accept the result.

Warm headless typing exceeds the original baseline in all five pairs after A/A qualification. This blocks performance acceptance even though idle and log work gates pass. [Paired results](LEDGER.md#r-latest-6-warm-headless-typing)

`./scripts/check.sh --perf` passed on v0.6.0 and exited 1 with REGRESSION on the migration branch. Qualified failures cover warm typing, newline middle and end, string close, block-close Total, scroll and log. Block-close Immediate was unqualified because its wall p10 A/A changed by −3.54%. Both measurements block integration under the existing performance rules.

### R-LATEST-6 round 2

The fold-cache-only comparison put Total typing below the tag in all five qualified pairs while Immediate still regressed. With viewport reuse and the typed scene batches, both warm typing timers then qualified as NEUTRAL in all five pairs. The final comparisons preserved neutral warm typing. [Round 2 ledger](LEDGER.md#r-latest-6-round-2-cpu-investigation)

The cross-version Metal typing oracle compared the initial frame, first painted revision and settled frame for each of 200 scripted keys, in both borrowed-text and copy-text modes. Each mode matched all 401 text hashes and caret states. All 401 RGBA hashes per mode differed, including the initial frame. The owner’s pixel prerequisite is unmet and both exact-count gates stay unchanged.

Qualified paired regressions remain in `newline-middle.immediate`, `block-close.immediate`, `string-close.immediate`, `scroll`, `log`. The inconclusive rows are `newline-end.immediate`, `newline-end.total`, `newline-start.immediate`. [Five-pair results and controls](LEDGER.md#final-matched-headless-comparisons)

The reviewed code checkpoint’s `scripts/check.sh` finished in source CI with 1,920 passed, 4 failed and 7 ignored. Both extreme-year calendar tests and the two exact typing workloads reproduced their known failures. Both typing modes counted 223 frames, 451 views, 4,045 layout nodes and 6,760 prepaints. All nine injected-work controls rejected the extra work. Native release source verification passed. [Source CI](https://github.com/abouzoubaa/rustui2/actions/runs/47260855719)

The unchanged branch P3b ceiling check exited 1 with REGRESSION. Qualified ceiling misses remain for middle-of-file Enter Immediate, end-of-file Enter Immediate and Total, block-close Total, string-close Immediate, scroll and log. Block-close Immediate exceeded the A/A control and was excluded from the ceiling verdict. Its separate five-pair comparison qualified and regressed.

### R-LATEST-6 focused follow-up

Before the first edited revision was painted, both versions built two frames. The migrated editor did more uncached shaping in those frames for middle Enter, block close and string close. Independent scroll and log profiles also found additional glyph-layer replay work. L-0202 removes a temporary primitive clone from that replay path. The native scroll and Lab log tests still match independent Metal redraws. Performance acceptance, both exact typing gates and the two R-LATEST-6a calendar cases remain open. [Profiles and validation](LEDGER.md#focused-foreground-and-renderer-profiles)

P3b still fails string-close Immediate and log append against their original CPU and wall p10 ceilings. Five matched pairs retain the start and middle Enter Total gains, with middle Enter Immediate still regressing. Scroll stayed within its P3b ceilings and its five-pair result is inconclusive after one wall p10 pair exceeded +3%. Log append regressed in every pair (+4.39% CPU and +4.20% wall p10 at the median). [Focused comparison table](LEDGER.md#focused-matched-headless-comparisons)

Exact-code source CI passed native release verification. `scripts/check.sh` finished with 1,921 passed, four failed and seven ignored across all groups. The two calendar cases and two exact typing budgets reproduced their known assertions. Idle stayed at 40 views and log stayed at 3,300 rows. Every one of the nine injected-work controls rejected the extra work, including the 3,333-row log sample. [Source CI](https://github.com/abouzoubaa/rustui2/actions/runs/47276830182)

## R-FIX-1 — mixed-direction plain-line caret and hit testing

**R-FIX-1e remains open.** The candidate handles the two extraction findings and the zero-advance tab that separated “o” from the “ffi” ligature. The candidate’s two preedit surfaces each differ from foundation at 38,632 pixels. The tag failed the Arabic preedit caret assertion. Additional Kit selection, editor range, IME/accessibility, truncation and shimmer regressions are pending. The staged Kit unit-test setup did not select tests. Keep the exact-head review, pixel decision and the three inherited full-release blockers mandatory. [R-FIX-1e audit, triptychs and geometry](r-fix-1e/README.md)


**Open Stage R blocker; type: code / behavior regression.** PR #21 found that
shipped Fast does not preserve the historical mixed-direction plain-line
contract. Seven closest-hit probes and three caret positions differ on the
historical geometry; both direct-hit controls match. Independently shaped
`AאבגZ` also fails: byte 3's caret is at 12.84502 px instead of the shaped
32.130203 px edge, and closest hit returns byte 1 where direct hit returns 3.
The relevant implementation is
`crates/rustui-gpui-fast/src/text_system/line_layout.rs`. The tagged individual
bidi control passes; wrapped-row and pure RTL passing controls do not close
this plain-line regression. R-CONSOLIDATE imports no PR #21 commit or test.
[PR #21 evidence and exact probes](https://github.com/abouzoubaa/rustui2/blob/cf391cb7e00b38310042a2447c489ff749b3bfe0/docs/stage-r/latest/R-TOOLS-6-CI-EQUIVALENCE.md#plain-mixed-direction-text).
R-FIX-1 is proposed separately; no behavior fix or waiver occurs here.

The R-FIX-1 foundation run reproduced both original failures. The Apple plain-line producer discards direction even when identical glyph geometry requires opposite caret edges. The blocker stays open pending a producer-scope decision. [Observed and required values](LEDGER.md#r-fix-1-scope-stop)

R-FIX-1c reproduces the original red controls and restores the required results on CoreText. Keep this blocker open while validating the independent Linux and Windows producers, work controls and release gates on PR #23.

R-FIX-1c remains open after independent review. Cosmic backend rows leave the legacy wrap-boundary list empty. The interactive-text hitbox generator visits only the first row and reads unwrapped glyph coordinates. Its production implementation lies outside the approved hunk map. Review also identified DirectWrite paint/hit disagreement for RTL glyphs, dropped wrapped-row alignment and incorrect retained measurements. The proposed continuation requires owner authorization for those consumers. The candidate also fails the workspace Clippy gate in the newly included tab controls and fails the Linux native Arabic font selection. [Interactive hitbox consumer](https://github.com/abouzoubaa/rustui2/blob/e6c7a24e0c35daf02d00c66136211b04e0ce847b/crates/rustui-gpui-fast/src/fast/interactive_text.rs#L128) · [Linux control failure](https://github.com/abouzoubaa/rustui2/actions/runs/47615832402/job/145975699089)

R-FIX-1d keeps this blocker open. The Arabic and Japanese IME fixtures draw different glyph positions on the same two wrapped rows of pre-existing tabbed text. The historical logical tab lookup can pick a glyph from a different visual cluster. Restoring that lookup in a diagnostic build reproduces both reference images byte-for-byte. The unchanged surface hashes remain mandatory pending an owner visual decision. PR #23 carries the two comparisons, native producer checks and independent review.

The final R-FIX-1d product also restores the syntax colors assigned to logical byte ranges on those two mixed rows. Each preedit capture differs from its reference at 38,833 pixels. The pixel gate remains open for the owner to inspect the actual captures. [Arabic and Japanese comparisons and counts](LEDGER.md#r-fix-1d-remaining-blockers)

`TextLayout::wrapped_text()` drops soft newlines from Cosmic backend rows. A two-row fixture with a final hard newline reproduced the defect. The row byte ranges already exist, but the public consumer reads only the legacy glyph-boundary list. Updating the method in `elements/text.rs` requires an owner scope decision. [Exact consumer](https://github.com/abouzoubaa/rustui2/blob/4cead2f906b3ed0fbf0888c56b77208073535041/crates/rustui-gpui-fast/src/elements/text.rs#L807) · [Open review finding](https://github.com/abouzoubaa/rustui2/pull/23#discussion_r4815695603)


The preserved Windows native tab control also expects byte zero of Hebrew `אב` at x = 0. The direction-aware result on Consolas at 12 px is 14.484375 px. This is an explicit conflict with the existing assertion, which starts its cursor at the visual left and adds each logical character's width. The new Windows integration executable separately failed to load before running its native controls. [Existing assertion](https://github.com/abouzoubaa/rustui2/blob/e6c7a24e0c35daf02d00c66136211b04e0ce847b/crates/rustui-gpui-fast-windows/src/direct_write.rs#L1942) · [Windows CI](https://github.com/abouzoubaa/rustui2/actions/runs/47615832402/job/145975699290)

The behavioral preedit fixtures pass on macOS. The independent pixel oracle differs on the Arabic and Japanese preedit surfaces (nine of eleven match). Visual and release acceptance remain open. [Recorded reference surfaces](https://github.com/abouzoubaa/rustui2/blob/e6c7a24e0c35daf02d00c66136211b04e0ce847b/docs/stage-r/latest/editor-1e/gutter-frames.json)

## R-FIX-2 — patched cosmic-text source ownership

**Stage R migration acceptance remains open.** R-FIX-2 imports cosmic-text 0.19.0 under `crates/cosmic-text` and checks its approved initial-span bidi postimage in place. The archived verifier and registry origin audit preserve the historical replay. The [ownership ledger](LEDGER.md#r-fix-2--cosmic-text-source-ownership) records the candidate.
No dependency change is made in R-CONSOLIDATE. Every earlier open performance,
presentation, input, GPU/energy, visual and migration gate above remains open
unless its recorded owner decision explicitly closed it.

### R-FIX-1b ownership validation

The Windows CI test fixture expects a registry lock entry and stages the vendored 0.1.20 adapter. With the owned path crate it exits during setup at `scripts/test_windows_platform.py:72`. No Windows unit test runs in that invocation. The original mixed-direction caret/hit blocker remains open pending adapter validation and a separate behavior change. [Initializer inventory and ownership proof](LEDGER.md#r-fix-1b-adapter-ownership-preflight)

R-OWN-ADAPTERS addresses both the Windows fixture setup failure above and the stale external-consumer lock on PR #24. The revised setup passes locally for the tag, foundation and owned checkout. The native suite and release receipts are tracked in the [ownership ledger](LEDGER.md#r-own-adapters). The mixed-direction and cosmic-text ownership gates remain open.

### R-FIX-1f acceptance on PR #23

| Open item | Required evidence |
|---|---|
| Preedit visual decision | Run the eleven-surface pixel oracle, retain both original hashes, and obtain the owner’s final review of the [Arabic](r-fix-1f/arabic-preedit.png) and [Japanese](r-fix-1f/japanese-preedit.png) triptychs. |
| Full native release | Run `scripts/verify-release.sh macos`. Native focus, workspace formatting and the missing rounded-clip test fixture remain mandatory under [the original blocker IDs](#r-fix-1c-inherited-full-macos-release-blockers). |
| Candidate qualification | The PR receipt must identify this revision’s source, Linux and Windows jobs, original PR #21 tests, native suites, counted-shaping test, Kit selections, nine work scenes and nine injected controls. A cancelled source job requires one rerun and a step-level disposition. |
| Independent review | Request a review of the pushed SHA, address every finding and verify the review receipt. Only the owner may approve a merge. |

The earlier Kit library target failed to compile before executing any test. The calendar keyboard test now compiles and passes with the seven approved conversions. Its expected dates, weekdays and selected value remain intact. [Library test inventory and calendar diff](LEDGER.md#r-fix-1f-paragraph-reflow-and-kit-selection)

#### R-FIX-1f follow-up on the first pushed candidate

- Independent review found that resetting trailing whitespace changed cluster order without changing glyph traversal. The test `reset_trailing_spaces_keep_the_painters_glyph_stream_in_visual_order` compares the complete font, glyph and source-index sequence for each visual cluster. [Finding on 6df129c8](https://github.com/abouzoubaa/rustui2/pull/23#discussion_r4817235637)
- The Linux editor-host test failed for the upstream caret at byte 12. Cosmic's word wrapping drops the blank before the next word. The editor cannot select that logical end unless the row retains the omitted source bytes. Keep the original Linux, Windows and macOS host round trips as the acceptance test. [Linux job](https://github.com/abouzoubaa/rustui2/actions/runs/47661435942/job/146119627902)
- Source failed its notice freshness check. Verify the packaged notices against a fresh pinned release build and rerun `scripts/verify-release.sh source`. [Source job](https://github.com/abouzoubaa/rustui2/actions/runs/47661435942/job/146119627745)
- In the first local full check, `metal_texture_upload_updates_retained_scene_pixels` expected `[0, 0, 255, 255]` and read `[255, 0, 0, 255]`. The final-head full check and the original Metal assertion remain mandatory. [Original assertion](https://github.com/abouzoubaa/rustui2/blob/6df129c837ce1a4a25c4be891c8457aaf36d0edc/crates/rustui/tests/rendering_parity.rs#L409)

#### Kit library failures exposed by running the entire target

On the first candidate, the exact-source fixture ran 1,892 library tests. Of those, 1,857 passed and the following 35 failed. Each ID is an open test until its disposition is verified. Run the fixture with selector `::` for the complete suite or pass a full ID to reproduce one test. The PR handoff compares these failures with the starting revision.

- `button::tests::accessibility_role_label_and_disabled_action_surface`
- `dock::tab_group::tests::an_empty_group_asks_the_renderer_for_its_empty_state`
- `dock::tab_group::tests::the_renderer_composes_frame_then_tab_bar_then_content`
- `input::element::tests::a_folded_line_shows_its_placeholder_right_after_the_text_and_unfolds_on_click`
- `input::element::tests::active_line_follows_the_input_and_its_menu_focus`
- `input::element::tests::gutter_typography_updates_wrapping_scrollbars_and_pointer_coordinates`
- `input::element::tests::overview_ruler_marks_follow_a_left_scrollbar`
- `input::state::tests::test_inline_token_hover_same_offset_replacement_exits_predecessor`
- `input::state::tests::test_input_does_not_invalidate_cached_parent_during_paint`
- `input::state::tests::test_scroll_bounce_releases_when_the_end_packet_is_horizontal`
- `input::state::tests::test_scroll_bounce_stretches_past_the_end_and_springs_back`
- `link::tests::accessibility_exposes_link_role_label_and_action_surface`
- `nav_stack::tests::the_outgoing_view_is_dropped_once_its_exit_has_run`
- `scroll_bounce::tests::list_stretches_only_the_distance_past_either_edge`
- `scroll_bounce::tests::phaseless_wheel_scrolls_back_right_after_bouncing`
- `scroll_bounce::tests::trackpad_direction_change_between_frames_does_not_bounce_in_the_middle`
- `scroll_bounce::tests::trackpad_release_between_frames_does_not_bounce_in_the_middle`
- `scrollbar::tests::repeated_touch_and_mouse_drags_keep_the_painted_grab_point`
- `selectable_text::tests::a_press_on_an_element_marked_keep_text_selection_keeps_it`
- `switch::tests::accessibility_exposes_switch_role_label_and_toggled_state`
- `tabs::tests::exposes_tab_accessibility_state`
- `text::inline::retained_layout_tests::the_same_paragraph_rendered_twice_in_a_frame_keeps_one_layout_and_paints_both`
- `text::inline_flow::tests::frames::a_flow_shown_twice_is_not_laid_out_again`
- `text::state::tests::reveal_range::a_reveal_that_cannot_be_shown_gives_up`
- `text::text_view::tests::link_tooltip_shows_on_one_of_two_renderings_of_a_document`
- `text::text_view::tests::long_press_release_keeps_handles_which_drag_the_selection`
- `text::text_view::tests::long_press_selects_word_then_drag_extends_selection`
- `text::text_view::tests::ordered_markdown_list_start_reaches_layout_marker`
- `text::text_view::tests::table_row_backgrounds_follow_the_frame_corner_radius`
- `text_selection::tests::redrawing_selectable_text_leaves_its_readers_retained`
- `toast::tests::bottom_stack_reflow_moves_up_without_an_opposite_direction_jump`
- `toast::tests::keyed_stack_reflow_moves_from_the_current_visual_position`
- `toggle::tests::accessibility_exposes_button_role_toggled_state_and_action`
- `virtual_list::tests::horizontal_visible_range_and_deferred_scroll_are_preserved`
- `virtual_list::tests::vertical_visible_range_and_deferred_scroll_are_preserved`

### R-INTEGRATE-1 inherited blockers

Starting revision `1feaadbedf5e22a724e5686f1e6867da19b0c039`, pinned Cargo 1.100.1. The full Kit run and full macOS release check reproduce the inherited failures below. Every blocker remains open.

| Blocker | Starting-revision reproduction |
| --- | --- |
| Kit library | The exact-source `gpui-base ::` selection ran 1,893 tests. The fixture exited 1 with 1,858 passing and the [same 35 failing IDs](#kit-library-failures-exposed-by-running-the-entire-target). |
| `R-AX-FOCUS` | `scripts/verify-release.sh macos` reported `focused-element` exit 1. Both the window and panel returned `AXWindow` where the named text input was required. |
| `R-FMT-WORKSPACE` | Full release reported `format` exit 1. The workspace formatter reported 49 hunks across 21 files. |
| `R-APPLE-CLIP-FIXTURE` | The same format step independently reported missing `rounded_clip_fixtures.rs` in the Apple `rounded_clip_tests` module. |
| Metal upload | `metal_texture_upload_updates_retained_scene_pixels` selected one test and passed on the starting SHA. The earlier [R-TOOLS-7 full check](https://github.com/abouzoubaa/rustui2/pull/26) failed this same assertion at `rendering_parity.rs:409`, reading red `[255, 0, 0, 255]` for the expected blue `[0, 0, 255, 255]`. The rendering test and its product inputs are identical at those two revisions. |

Reproduce the Kit and Metal selections and the full release gate from the repository root with the shared Cargo target directory.

```sh
python3 scripts/rustui_native.py -- python3 docs/stage-r/latest/r-fix-1f/kit-tests.py "$EVIDENCE/kit" gpui-base ::
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test -p rustui --test rendering_parity --locked --offline metal_texture_upload_updates_retained_scene_pixels -- --exact --nocapture --test-threads=1
python3 scripts/rustui_native.py -- scripts/verify-release.sh macos
```

Adil approved the two R-FIX-1f preedit surfaces at candidate `49ef8c143cb65bc4d03511443b8963fd5a12cb44` in Command Center receipts #1 and #3. Their full-surface RGBA hashes come from `82f0591e247890845b94d147c5293d09595276f2`. The eleven-surface oracle still requires final-head validation. [Arabic comparison](https://github.com/abouzoubaa/rustui2/blob/82f0591e247890845b94d147c5293d09595276f2/docs/stage-r/latest/r-fix-1f/arabic-preedit.png) · [Japanese comparison](https://github.com/abouzoubaa/rustui2/blob/82f0591e247890845b94d147c5293d09595276f2/docs/stage-r/latest/r-fix-1f/japanese-preedit.png)

Adil accepted the three additive Fast signatures on the same candidate in receipt #2.

- `BackendWrappedRow::alignment_shift(&self, align: crate::TextAlign, width: Pixels) -> Pixels`
- `WrappedLineLayout::row_count(&self) -> usize`
- `WrappedLineLayout::row_width(&self, row: usize) -> Pixels`

All inherited failures and the separate merge decision remain open. [R-CLOSE-1 decision record](LEDGER.md#r-close-1-owner-decisions-on-pr-28)

## R-UNIFY shipping reproducers

Adil signed off the [eight-path transfer](../IMPLEMENTATION-PLAN.md#r-unify-transfer-checklist) on 14 Dec 2026. These three tests fail on shipping. They stay OPEN under R-UNIFY and block its completion and release. Each has an explicit ignore reason. An ignored test never counts as passing.

Run on macOS from the pinned toolchain environment with `python3 scripts/rustui_native.py -- cargo test --locked --offline -p rustui --test native_release_controls -- --ignored --test-threads=1`.

- Calendar 21/28 · [`calendar_date_picker::multi_month_heading_geometry`](../../../crates/rustui/tests/native_release_controls/calendar_date_picker.rs#L465-L554). In a 480 px header the LTR title centers are 154.25/312 px instead of 120/360 px. RTL gives 325.25/167 px instead of 360/120 px. Widening either navigation button shifts both centers. The test measures the equal-column contract through the painted titles.
- Date Picker 23/30 · [`calendar_date_picker::date_picker_popup_tracks_the_trigger_leading_edge`](../../../crates/rustui/tests/native_release_controls/calendar_date_picker.rs#L416-L457). For an 80 px wider trigger in an RTL app, the same day moves 0 px instead of 80 px with an RTL picker and 80 px instead of 0 px with explicit LTR. Both LTR-app cases match.
- Select 24/26/31/33 · [`select_rtl::searchable_select_propagates_the_control_direction`](../../../crates/rustui/tests/native_release_controls/select_rtl.rs#L174-L318). In an LTR app the RTL override leaves the search prefix, typed text and option content in the left half. All three should move to the right half. The LTR control stays left as expected.


## R-LATEST-V Base failure-ID reconciliation

Adil’s 2026-12-14 clarification excludes only the three [transferred shipping reproducers](#r-unify-shipping-reproducers) from the R-LATEST-V failure count. They stay open in R-UNIFY.

**current count not proven at 1b1f86d2**. This comparison maps the eight named IDs to the historical 35. The two logs record earlier test selections.

- **Base log** — `/Users/Abium/Developer/rustui2/target/r-unify-select/native-text-field-host-core/base-fixture.log`.
- **Historical Kit log** — `/Users/Abium/Developer/rustui2-evidence/R-INTEGRATE-1/1feaadbedf5e22a724e5686f1e6867da19b0c039/kit.log`, the [starting-revision reproduction](#r-integrate-1-inherited-blockers).

| Exact Base test ID | Entry in historical 35 | Base receipt | Historical receipt | Mapping |
|---|---|---|---|---|
| `input::element::tests::a_folded_line_shows_its_placeholder_right_after_the_text_and_unfolds_on_click` | [Line 399](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/latest/KNOWN-FAILURES.md?plain=1#L399) | Base log:1902 | Historical Kit log:4707 | RECONCILED |
| `input::element::tests::active_line_follows_the_input_and_its_menu_focus` | [Line 400](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/latest/KNOWN-FAILURES.md?plain=1#L400) | Base log:1903 | Historical Kit log:4708 | RECONCILED |
| `input::element::tests::gutter_typography_updates_wrapping_scrollbars_and_pointer_coordinates` | [Line 401](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/latest/KNOWN-FAILURES.md?plain=1#L401) | Base log:1904 | Historical Kit log:4709 | RECONCILED |
| `input::element::tests::overview_ruler_marks_follow_a_left_scrollbar` | [Line 402](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/latest/KNOWN-FAILURES.md?plain=1#L402) | Base log:1905 | Historical Kit log:4710 | RECONCILED |
| `input::state::tests::test_inline_token_hover_same_offset_replacement_exits_predecessor` | [Line 403](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/latest/KNOWN-FAILURES.md?plain=1#L403) | Base log:1906 | Historical Kit log:4711 | RECONCILED |
| `input::state::tests::test_input_does_not_invalidate_cached_parent_during_paint` | [Line 404](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/latest/KNOWN-FAILURES.md?plain=1#L404) | Base log:1907 | Historical Kit log:4712 | RECONCILED |
| `input::state::tests::test_scroll_bounce_releases_when_the_end_packet_is_horizontal` | [Line 405](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/latest/KNOWN-FAILURES.md?plain=1#L405) | Base log:1908 | Historical Kit log:4713 | RECONCILED |
| `input::state::tests::test_scroll_bounce_stretches_past_the_end_and_springs_back` | [Line 406](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/latest/KNOWN-FAILURES.md?plain=1#L406) | Base log:1909 | Historical Kit log:4714 | RECONCILED |

### Base dependency work parked

Adil chose option B on 14 Dec 2026. Base dependency work is parked. All 35 historical Base cases stay **OPEN** and unverified under R-LATEST-V. This ruling authorizes no waiver, transfer to R-UNIFY or retry. **Current count not proven at `1b1f86d2`.**

Preserve `target/base-35-final/lock-audit.log` and its resolved scratch Base lock. `target/base-35-final/scratch-path.txt` points to that scratch checkout. `target/base-35-final/SUMMARY.md` records the 35 IDs that did not run.

## PR 40 unverified API blockers

**Corrected option A · Adil, 2026-12-15 · PR #40 only.** The **248 carried usages** (109 + 88 + 51) and **267 separate addition groups** below remain **OPEN, UNVERIFIED and blocking R-LATEST-V**. The 139 failures with [migration guidance owed](public-api/PR40-MIGRATION.md#migration-guidance-owed-carried-open-for-r-latest-v) retain their original failure evidence. The missing evidence for them concerns the replacement.

[Owner decision](LEDGER.md#pr-40-owner-decisions) · [Reconciliation](public-api/PR40-MAPPING.md#api-b-7-corrected-option-a). No standing waiver. New or unmatched final-head differences stay OPEN. Chorus is out of scope. PR #40 is on hold. No merge is approved.

### OPEN-ORIGINAL · 109 unverified usages

The 95 original usages have 84 dependency blockers, eight unstable-feature blockers and three test-support blockers. The 14 addition probes lack a successful old usage. IDs link to the recorded source and the final column links to the first error. G, K and B denote Fast, Component and Base respectively.

| Usage | Affected use | Blocker | Evidence |
|---|---|---|---|
| [U0_001](public-api/PR40-MAPPING.md?plain=1#L3996) | <code>B::text::TextViewPrepaintState Send bound</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4582) |
| [U0_002](public-api/PR40-MAPPING.md?plain=1#L4001) | <code>B::text::TextViewPrepaintState Send use</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4583) |
| [U0_003](public-api/PR40-MAPPING.md?plain=1#L4006) | <code>B::text::TextViewPrepaintState Sync bound</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4584) |
| [U0_004](public-api/PR40-MAPPING.md?plain=1#L4011) | <code>B::text::TextViewPrepaintState Sync use</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4585) |
| [U0_005](public-api/PR40-MAPPING.md?plain=1#L4016) | <code>Name the root Editor</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4586) |
| [U0_006](public-api/PR40-MAPPING.md?plain=1#L4021) | <code>Name the input Editor</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4587) |
| [U0_007](public-api/PR40-MAPPING.md?plain=1#L4026) | <code>CalendarState Freeze metadata</code> | BLOCKER-UNSTABLE · <code>freeze</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4588) |
| [U0_008](public-api/PR40-MAPPING.md?plain=1#L4031) | <code>RopeLines iteration extension</code> | BLOCKER-DEPENDENCY · <code>itertools</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4589) |
| [U0_009](public-api/PR40-MAPPING.md?plain=1#L4036) | <code>Matcher iteration extension</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4590) |
| [U0_011](public-api/PR40-MAPPING.md?plain=1#L4046) | <code>B::Editor !RefUnwindSafe metadata</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4591) |
| [U0_012](public-api/PR40-MAPPING.md?plain=1#L4051) | <code>B::Editor !UnwindSafe metadata</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4592) |
| [U0_013](public-api/PR40-MAPPING.md?plain=1#L4056) | <code>B::Editor Freeze metadata</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4593) |
| [U0_014](public-api/PR40-MAPPING.md?plain=1#L4061) | <code>B::Editor Send bound</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4594) |
| [U0_015](public-api/PR40-MAPPING.md?plain=1#L4066) | <code>B::Editor Sync bound</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4595) |
| [U0_016](public-api/PR40-MAPPING.md?plain=1#L4071) | <code>B::Editor Unpin bound</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4596) |
| [U0_017](public-api/PR40-MAPPING.md?plain=1#L4076) | <code>B::Editor UnsafeUnpin metadata</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4597) |
| [U0_018](public-api/PR40-MAPPING.md?plain=1#L4081) | <code>B::Editor G::IntoElement bound / B::Editor into_element / B::Editor G::IntoElement projection</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4598) |
| [U0_019](public-api/PR40-MAPPING.md?plain=1#L4086) | <code>B::Editor G::RenderOnce bound / B::Editor RenderOnce rendering</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4599) |
| [U0_020](public-api/PR40-MAPPING.md?plain=1#L4091) | <code>B::Editor G::AnimationExt bound</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4600) |
| [U0_021](public-api/PR40-MAPPING.md?plain=1#L4096) | <code>B::Editor B::TestTextExt bound / B::Editor test_alt_text</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4601) |
| [U0_022](public-api/PR40-MAPPING.md?plain=1#L4101) | <code>B::Editor CastableFrom&lt;ST, Initialized, Initialized&gt; metadata</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4602) |
| [U0_023](public-api/PR40-MAPPING.md?plain=1#L4106) | <code>B::Editor CastableFrom&lt;ST, Uninit, Uninit&gt; metadata</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4603) |
| [U0_024](public-api/PR40-MAPPING.md?plain=1#L4111) | <code>B::Editor Into&lt;U&gt; bound / B::Editor into</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4604) |
| [U0_025](public-api/PR40-MAPPING.md?plain=1#L4116) | <code>B::Editor TryFrom&lt;U&gt; bound / B::Editor try_from / B::Editor TryFrom&lt;@&gt; projection</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4605) |
| [U0_026](public-api/PR40-MAPPING.md?plain=1#L4121) | <code>B::Editor TryInto&lt;U&gt; bound / B::Editor try_into / B::Editor TryInto&lt;@&gt; projection</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4606) |
| [U0_027](public-api/PR40-MAPPING.md?plain=1#L4126) | <code>B::Editor Any bound / B::Editor type_id</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4607) |
| [U0_028](public-api/PR40-MAPPING.md?plain=1#L4131) | <code>B::Editor Borrow&lt;T&gt; bound / B::Editor borrow</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4608) |
| [U0_029](public-api/PR40-MAPPING.md?plain=1#L4136) | <code>B::Editor BorrowMut&lt;T&gt; bound / B::Editor borrow_mut</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4609) |
| [U0_030](public-api/PR40-MAPPING.md?plain=1#L4141) | <code>B::Editor From&lt;T&gt; bound / B::Editor from</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4610) |
| [U0_031](public-api/PR40-MAPPING.md?plain=1#L4146) | <code>B::Editor crossbeam_epoch::Pointable bound</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4611) |
| [U0_032](public-api/PR40-MAPPING.md?plain=1#L4151) | <code>B::Editor either::IntoEither bound</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4612) |
| [U0_033](public-api/PR40-MAPPING.md?plain=1#L4156) | <code>B::Editor G::prelude::FluentBuilder bound</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4613) |
| [U0_034](public-api/PR40-MAPPING.md?plain=1#L4161) | <code>B::Editor G::View bound / B::Editor View rendering</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4614) |
| [U0_035](public-api/PR40-MAPPING.md?plain=1#L4166) | <code>B::Editor objc2::rc::autorelease::AutoreleaseSafe metadata</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4615) |
| [U0_036](public-api/PR40-MAPPING.md?plain=1#L4171) | <code>B::Editor tracing::Instrument bound</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4616) |
| [U0_037](public-api/PR40-MAPPING.md?plain=1#L4176) | <code>B::Editor tracing::instrument::WithSubscriber bound</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4617) |
| [U0_038](public-api/PR40-MAPPING.md?plain=1#L4181) | <code>B::Editor yoke::erased::ErasedDestructor metadata</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4618) |
| [U0_039](public-api/PR40-MAPPING.md?plain=1#L4186) | <code>B::Editor Read&lt;Exclusive, BecauseExclusive&gt; metadata</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4619) |
| [U0_040](public-api/PR40-MAPPING.md?plain=1#L4191) | <code>B::Editor ppv_lite86::types::VZip&lt;V&gt; metadata</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4620) |
| [U0_041](public-api/PR40-MAPPING.md?plain=1#L4196) | <code>B::Editor ALIGN</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4621) |
| [U0_044](public-api/PR40-MAPPING.md?plain=1#L4201) | <code>B::Editor entity_id</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4622) |
| [U0_047](public-api/PR40-MAPPING.md?plain=1#L4206) | <code>B::Editor into_any_element</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4623) |
| [U0_052](public-api/PR40-MAPPING.md?plain=1#L4211) | <code>B::Editor test_text</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4624) |
| [U0_056](public-api/PR40-MAPPING.md?plain=1#L4216) | <code>B::Editor vzip</code> | BLOCKER-DEPENDENCY · <code>ppv_lite86</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4625) |
| [U0_060](public-api/PR40-MAPPING.md?plain=1#L4221) | <code>B::Editor Pointable projection</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4626) |
| [U0_061](public-api/PR40-MAPPING.md?plain=1#L4226) | <code>B::Editor deref</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4627) |
| [U0_062](public-api/PR40-MAPPING.md?plain=1#L4231) | <code>B::Editor deref_mut</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4628) |
| [U0_063](public-api/PR40-MAPPING.md?plain=1#L4236) | <code>B::Editor drop</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4629) |
| [U0_064](public-api/PR40-MAPPING.md?plain=1#L4241) | <code>B::Editor init</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4630) |
| [U1_021](public-api/PR40-MAPPING.md?plain=1#L1960) | <code>Use the fill re-export as Lyon</code> | BLOCKER-DEPENDENCY · <code>lyon_tessellation</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4460) |
| [U1_022](public-api/PR40-MAPPING.md?plain=1#L1965) | <code>Use the stroke re-export as Lyon</code> | BLOCKER-DEPENDENCY · <code>lyon_tessellation</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4461) |
| [U1_023](public-api/PR40-MAPPING.md?plain=1#L1970) | <code>Construct a fill style</code> | BLOCKER-DEPENDENCY · <code>lyon_tessellation</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4462) |
| [U1_024](public-api/PR40-MAPPING.md?plain=1#L1975) | <code>Construct a stroke style</code> | BLOCKER-DEPENDENCY · <code>lyon_tessellation</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4463) |
| [U1_025](public-api/PR40-MAPPING.md?plain=1#L1980) | <code>Match a fill style</code> | BLOCKER-DEPENDENCY · <code>lyon_tessellation</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4464) |
| [U1_026](public-api/PR40-MAPPING.md?plain=1#L1985) | <code>Match a stroke style</code> | BLOCKER-DEPENDENCY · <code>lyon_tessellation</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4465) |
| [U1_063](public-api/PR40-MAPPING.md?plain=1#L2170) | <code>G::Path&lt;G::Pixels&gt; Freeze metadata</code> | BLOCKER-UNSTABLE · <code>freeze</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4469) |
| [U1_071](public-api/PR40-MAPPING.md?plain=1#L2210) | <code>G::Path&lt;G::Pixels&gt; UnsafeUnpin metadata</code> | BLOCKER-UNSTABLE · <code>unsafe_unpin</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4471) |
| [U1_079](public-api/PR40-MAPPING.md?plain=1#L2250) | <code>G::Path&lt;G::Pixels&gt; CastableFrom&lt;ST, Initialized, Initialized&gt; metadata</code> | BLOCKER-DEPENDENCY · <code>zerocopy</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4475) |
| [U1_082](public-api/PR40-MAPPING.md?plain=1#L2265) | <code>G::Path&lt;G::Pixels&gt; CastableFrom&lt;ST, Uninit, Uninit&gt; metadata</code> | BLOCKER-DEPENDENCY · <code>zerocopy</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4478) |
| [U1_106](public-api/PR40-MAPPING.md?plain=1#L2385) | <code>G::Path&lt;G::Pixels&gt; CloneToUninit metadata</code> | BLOCKER-UNSTABLE · <code>clone_to_uninit</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4481) |
| [U1_112](public-api/PR40-MAPPING.md?plain=1#L2415) | <code>G::Path&lt;G::Pixels&gt; crossbeam_epoch::Pointable bound</code> | BLOCKER-DEPENDENCY · <code>crossbeam_epoch</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4484) |
| [U1_115](public-api/PR40-MAPPING.md?plain=1#L2430) | <code>G::Path&lt;G::Pixels&gt; dyn_clone::DynClone bound</code> | BLOCKER-DEPENDENCY · <code>dyn_clone</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4487) |
| [U1_118](public-api/PR40-MAPPING.md?plain=1#L2445) | <code>G::Path&lt;G::Pixels&gt; either::IntoEither bound</code> | BLOCKER-DEPENDENCY · <code>either</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4490) |
| [U1_121](public-api/PR40-MAPPING.md?plain=1#L2460) | <code>G::Path&lt;G::Pixels&gt; objc2::rc::autorelease::AutoreleaseSafe metadata</code> | BLOCKER-DEPENDENCY · <code>objc2</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4493) |
| [U1_124](public-api/PR40-MAPPING.md?plain=1#L2475) | <code>G::Path&lt;G::Pixels&gt; tracing::Instrument bound</code> | BLOCKER-DEPENDENCY · <code>tracing</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4496) |
| [U1_127](public-api/PR40-MAPPING.md?plain=1#L2490) | <code>G::Path&lt;G::Pixels&gt; tracing::instrument::WithSubscriber bound</code> | BLOCKER-DEPENDENCY · <code>tracing</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4499) |
| [U1_130](public-api/PR40-MAPPING.md?plain=1#L2505) | <code>G::Path&lt;G::Pixels&gt; yoke::erased::ErasedDestructor metadata</code> | BLOCKER-DEPENDENCY · <code>yoke</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4502) |
| [U1_133](public-api/PR40-MAPPING.md?plain=1#L2520) | <code>G::Path&lt;G::Pixels&gt; Read&lt;Exclusive, BecauseExclusive&gt; metadata</code> | BLOCKER-DEPENDENCY · <code>zerocopy</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4505) |
| [U1_136](public-api/PR40-MAPPING.md?plain=1#L2535) | <code>G::Path&lt;G::Pixels&gt; ppv_lite86::types::VZip&lt;V&gt; metadata</code> | BLOCKER-DEPENDENCY · <code>ppv_lite86</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4508) |
| [U1_139](public-api/PR40-MAPPING.md?plain=1#L2550) | <code>G::Path&lt;G::Pixels&gt; ALIGN</code> | BLOCKER-DEPENDENCY · <code>crossbeam_epoch</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4511) |
| [U1_142](public-api/PR40-MAPPING.md?plain=1#L2565) | <code>G::Path&lt;G::Pixels&gt; __clone_box via public helper</code> | BLOCKER-DEPENDENCY · <code>dyn_clone</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4514) |
| [U1_154](public-api/PR40-MAPPING.md?plain=1#L2575) | <code>G::Path&lt;G::Pixels&gt; vzip</code> | BLOCKER-DEPENDENCY · <code>ppv_lite86</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4515) |
| [U1_187](public-api/PR40-MAPPING.md?plain=1#L2620) | <code>G::Path&lt;G::Pixels&gt; Pointable projection</code> | BLOCKER-DEPENDENCY · <code>crossbeam_epoch</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4522) |
| [U1_197](public-api/PR40-MAPPING.md?plain=1#L2635) | <code>G::Path&lt;G::Pixels&gt; clone_to_uninit</code> | BLOCKER-UNSTABLE · <code>clone_to_uninit</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4525) |
| [U1_198](public-api/PR40-MAPPING.md?plain=1#L2640) | <code>G::Path&lt;G::Pixels&gt; deref</code> | BLOCKER-DEPENDENCY · <code>crossbeam_epoch</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4526) |
| [U1_199](public-api/PR40-MAPPING.md?plain=1#L2645) | <code>G::Path&lt;G::Pixels&gt; deref_mut</code> | BLOCKER-DEPENDENCY · <code>crossbeam_epoch</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4527) |
| [U1_200](public-api/PR40-MAPPING.md?plain=1#L2650) | <code>G::Path&lt;G::Pixels&gt; drop</code> | BLOCKER-DEPENDENCY · <code>crossbeam_epoch</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4528) |
| [U1_201](public-api/PR40-MAPPING.md?plain=1#L2655) | <code>G::Path&lt;G::Pixels&gt; init</code> | BLOCKER-DEPENDENCY · <code>crossbeam_epoch</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4529) |
| [U1_217](public-api/PR40-MAPPING.md?plain=1#L2735) | <code>Accept an external fill option</code> | BLOCKER-DEPENDENCY · <code>lyon_tessellation</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4540) |
| [U1_218](public-api/PR40-MAPPING.md?plain=1#L2740) | <code>Accept an external stroke option</code> | BLOCKER-DEPENDENCY · <code>lyon_tessellation</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4541) |
| [U2_090](public-api/PR40-MAPPING.md?plain=1#L3005) | <code>B::Positioner IntoElement bound / B::Positioner conversion / B::Positioner associated type</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4547) |
| [U2_093](public-api/PR40-MAPPING.md?plain=1#L3010) | <code>B::RoundedFrameCover IntoElement bound / B::RoundedFrameCover conversion / B::RoundedFrameCover associated type</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4548) |
| [U2_096](public-api/PR40-MAPPING.md?plain=1#L3015) | <code>B::ScrollBounce IntoElement bound / B::ScrollBounce conversion / B::ScrollBounce associated type</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4549) |
| [U2_105](public-api/PR40-MAPPING.md?plain=1#L3030) | <code>B::SelectableText IntoElement bound / B::SelectableText conversion / B::SelectableText associated type</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4550) |
| [U2_108](public-api/PR40-MAPPING.md?plain=1#L3035) | <code>B::TextSelectionLayer IntoElement bound / B::TextSelectionLayer conversion / B::TextSelectionLayer associated type</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4551) |
| [U2_129](public-api/PR40-MAPPING.md?plain=1#L3070) | <code>B::MotionReveal IntoElement bound / B::MotionReveal conversion / B::MotionReveal associated type</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4552) |
| [U2_132](public-api/PR40-MAPPING.md?plain=1#L3075) | <code>B::text::TextView IntoElement bound / B::text::TextView conversion / B::text::TextView associated type</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4553) |
| [U4_007](public-api/PR40-MAPPING.md?plain=1#L3134) | <code>VisualTestPlatform statement</code> | BLOCKER-TEST-SUPPORT · <code>VisualTestPlatform</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4559) |
| [U4_008](public-api/PR40-MAPPING.md?plain=1#L3139) | <code>VisualTestPlatform unit result</code> | BLOCKER-TEST-SUPPORT · <code>VisualTestPlatform</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4560) |
| [U4_009](public-api/PR40-MAPPING.md?plain=1#L3144) | <code>VisualTestPlatform function pointer</code> | BLOCKER-TEST-SUPPORT · <code>VisualTestPlatform</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4561) |
| [U4_010](public-api/PR40-MAPPING.md?plain=1#L3149) | <code>Platform implementor</code> | BLOCKER-DEPENDENCY · <code>futures_channel</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4562) |
| [U7_001](public-api/PR40-MAPPING.md?plain=1#L3310) | <code>Base calendar weekday</code> | BLOCKER-DEPENDENCY · <code>gpui_base</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4568) |
| [U8_017](public-api/PR40-MAPPING.md?plain=1#L3887) | <code>Highlighter Freeze metadata</code> | BLOCKER-UNSTABLE · <code>freeze</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4574) |
| [U8_018](public-api/PR40-MAPPING.md?plain=1#L3892) | <code>Chart conditional Freeze metadata</code> | BLOCKER-UNSTABLE · <code>freeze</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4575) |
| [U8_021](public-api/PR40-MAPPING.md?plain=1#L3907) | <code>Chart conditional UnsafeUnpin metadata</code> | BLOCKER-UNSTABLE · <code>unsafe_unpin</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L4576) |
| [IA009](public-api/PR40-MAPPING.md?plain=1#L5575) | <code>G::LayerContent</code> | v0.6.0 <code>E0659 `LayerContent` is ambiguous</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L5230) |
| [IA010](public-api/PR40-MAPPING.md?plain=1#L5577) | <code>G::LayerFrame</code> | v0.6.0 <code>E0659 `LayerFrame` is ambiguous</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L5231) |
| [IA011](public-api/PR40-MAPPING.md?plain=1#L5579) | <code>G::LayerKey</code> | v0.6.0 <code>E0659 `LayerKey` is ambiguous</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L5232) |
| [IA016](public-api/PR40-MAPPING.md?plain=1#L5589) | <code>G::SceneLayers</code> | v0.6.0 <code>E0659 `SceneLayers` is ambiguous</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L5237) |
| [IA018](public-api/PR40-MAPPING.md?plain=1#L5593) | <code>G::TileCoord</code> | v0.6.0 <code>E0659 `TileCoord` is ambiguous</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L5239) |
| [IA022](public-api/PR40-MAPPING.md?plain=1#L5601) | <code>G::decode_layer_tile</code> | v0.6.0 <code>E0659 `decode_layer_tile` is ambiguous</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L5243) |
| [IA024](public-api/PR40-MAPPING.md?plain=1#L5605) | <code>G::layer_tile_id</code> | v0.6.0 <code>E0659 `layer_tile_id` is ambiguous</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L5245) |
| [IA025](public-api/PR40-MAPPING.md?plain=1#L5607) | <code>G::layer_tile_texture_id</code> | v0.6.0 <code>E0659 `layer_tile_texture_id` is ambiguous</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L5246) |
| [IA029](public-api/PR40-MAPPING.md?plain=1#L5620) | <code>G::LAYER_TILE_TEXTURE_BASE</code> | v0.6.0 <code>E0659 `LAYER_TILE_TEXTURE_BASE` is ambiguous</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L5250) |
| [MB053](public-api/PR40-MAPPING.md?plain=1#L5826) | <code>K::chart::CandlestickChart&lt;(), String, f32&gt;::prepaint</code> | v0.6.0 <code>E0034 multiple applicable items in scope</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L5348) |
| [MB098](public-api/PR40-MAPPING.md?plain=1#L5921) | <code>K::setting::SelectIndex::equivalent</code> | v0.6.0 <code>E0432 unresolved import `equivalent`</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L5393) |
| [MB099](public-api/PR40-MAPPING.md?plain=1#L5923) | <code>K::setting::SelectIndex::equivalent</code> | v0.6.0 <code>E0432 unresolved import `hashbrown`</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L5394) |
| [MB214](public-api/PR40-MAPPING.md?plain=1#L6178) | <code>K::plot::PlotElement&lt;P&gt;::a11y_role</code> | v0.6.0 <code>E0034 multiple applicable items in scope</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L5509) |
| [MB215](public-api/PR40-MAPPING.md?plain=1#L6180) | <code>K::plot::PlotElement&lt;P&gt;::write_a11y_info</code> | v0.6.0 <code>E0034 multiple applicable items in scope</code> | [Error](public-api/PR40-MAPPING.md?plain=1#L5510) |

### D1-GUIDANCE-OWED · 88 tested failures

Each receipt records the tested failure. [Migration guidance is owed](public-api/PR40-MIGRATION.md#tested-failures-without-guidance) for each old usage.

| Usage and evidence | Old usage |
|---|---|
| [U1_008](public-api/PR40-MAPPING.md?plain=1#L1895) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1370) | <code>fn check(builder:G::PathBuilder,a:G::Point&lt;G::Pixels&gt;,b:G::Point&lt;G::Pixels&gt;,c:G::Point&lt;G::Pixels&gt;,uv0:G::Point&lt;f32&gt;,uv1:G::Point&lt;f32&gt;,uv2:G::Point&lt;f32&gt;) { let mut path = builder.build().unwrap(); path.push_triangle((a,b,c), (uv0,uv1,uv2)); }</code> |
| [U1_009](public-api/PR40-MAPPING.md?plain=1#L1900) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1371) | <code>fn check(builder:G::PathBuilder,factor:f32) { let mut path = builder.build().unwrap(); let _: G::Path&lt;G::ScaledPixels&gt; = path.scale(factor); }</code> |
| [U1_010](public-api/PR40-MAPPING.md?plain=1#L1905) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1372) | <code>fn check(builder:G::PathBuilder) { let mut path = builder.build().unwrap(); let _: G::Bounds&lt;G::Pixels&gt; = path.clipped_bounds(); }</code> |
| [U1_012](public-api/PR40-MAPPING.md?plain=1#L4432) · [receipt](public-api/PR40-MAPPING.md?plain=1#L4449) | <code>G::PathBuilder::build_path(buffers)</code> |
| [U1_014](public-api/PR40-MAPPING.md?plain=1#L1925) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1376) | <code>fn check(vertex:G::PathVertex&lt;G::Pixels&gt;) { let _: G::PathVertex&lt;G::Pixels&gt; = vertex; }</code> |
| [U1_015](public-api/PR40-MAPPING.md?plain=1#L1930) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1377) | <code>fn check(content_mask:G::ContentMask&lt;G::Pixels&gt;,st_position:G::Point&lt;f32&gt;,xy_position:G::Point&lt;G::Pixels&gt;) { G::PathVertex { content_mask, st_position, xy_position }; }</code> |
| [U1_016](public-api/PR40-MAPPING.md?plain=1#L1935) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1378) | <code>fn check(vertex:G::PathVertex&lt;G::Pixels&gt;,factor:f32) { let _: G::PathVertex&lt;G::ScaledPixels&gt; = vertex.scale(factor); }</code> |
| [U1_017](public-api/PR40-MAPPING.md?plain=1#L1940) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1379) | <code>fn check(scaled_vertex:G::PathVertex_ScaledPixels) { let _: G::PathVertex_ScaledPixels = scaled_vertex; }</code> |
| [U1_018](public-api/PR40-MAPPING.md?plain=1#L1945) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1380) | <code>fn check(index:usize) { let id = G::PathId(index); }</code> |
| [U1_019](public-api/PR40-MAPPING.md?plain=1#L1950) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1381) | <code>fn check(id:G::PathId) { let _: usize = id.0; }</code> |
| [U1_020](public-api/PR40-MAPPING.md?plain=1#L1955) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1382) | <code>fn check(id:G::PathId) { let G::PathId(index) = id; }</code> |
| [U1_027](public-api/PR40-MAPPING.md?plain=1#L1990) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1389) | <code>fn check(builder:G::PathBuilder) { let mut path = builder.build().unwrap(); let field = &amp;path.bounds; }</code> |
| [U1_028](public-api/PR40-MAPPING.md?plain=1#L1995) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1390) | <code>fn check(builder:G::PathBuilder,other:G::PathBuilder) { let mut path = builder.build().unwrap(); path.bounds = other.build().unwrap().bounds; }</code> |
| [U1_029](public-api/PR40-MAPPING.md?plain=1#L2000) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1391) | <code>fn check(builder:G::PathBuilder) { let mut path = builder.build().unwrap(); let field = &amp;path.color; }</code> |
| [U1_030](public-api/PR40-MAPPING.md?plain=1#L2005) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1392) | <code>fn check(builder:G::PathBuilder,other:G::PathBuilder) { let mut path = builder.build().unwrap(); path.color = other.build().unwrap().color; }</code> |
| [U1_031](public-api/PR40-MAPPING.md?plain=1#L2010) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1393) | <code>fn check(builder:G::PathBuilder) { let mut path = builder.build().unwrap(); let field = &amp;path.content_mask; }</code> |
| [U1_032](public-api/PR40-MAPPING.md?plain=1#L2015) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1394) | <code>fn check(builder:G::PathBuilder,other:G::PathBuilder) { let mut path = builder.build().unwrap(); path.content_mask = other.build().unwrap().content_mask; }</code> |
| [U1_033](public-api/PR40-MAPPING.md?plain=1#L2020) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1395) | <code>fn check(builder:G::PathBuilder) { let mut path = builder.build().unwrap(); let field = &amp;path.id; }</code> |
| [U1_034](public-api/PR40-MAPPING.md?plain=1#L2025) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1396) | <code>fn check(builder:G::PathBuilder,other:G::PathBuilder) { let mut path = builder.build().unwrap(); path.id = other.build().unwrap().id; }</code> |
| [U1_035](public-api/PR40-MAPPING.md?plain=1#L2030) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1397) | <code>fn check(builder:G::PathBuilder) { let mut path = builder.build().unwrap(); let field = &amp;path.order; }</code> |
| [U1_036](public-api/PR40-MAPPING.md?plain=1#L2035) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1398) | <code>fn check(builder:G::PathBuilder,other:G::PathBuilder) { let mut path = builder.build().unwrap(); path.order = other.build().unwrap().order; }</code> |
| [U1_037](public-api/PR40-MAPPING.md?plain=1#L2040) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1399) | <code>fn check(builder:G::PathBuilder) { let mut path = builder.build().unwrap(); let field = &amp;path.vertices; }</code> |
| [U1_038](public-api/PR40-MAPPING.md?plain=1#L2045) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1400) | <code>fn check(builder:G::PathBuilder,other:G::PathBuilder) { let mut path = builder.build().unwrap(); path.vertices = other.build().unwrap().vertices; }</code> |
| [U1_039](public-api/PR40-MAPPING.md?plain=1#L2050) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1401) | <code>fn check(mut vertex:G::PathVertex&lt;G::Pixels&gt;) { let field = &amp;vertex.content_mask; }</code> |
| [U1_040](public-api/PR40-MAPPING.md?plain=1#L2055) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1402) | <code>fn check(mut vertex:G::PathVertex&lt;G::Pixels&gt;,value:G::ContentMask&lt;G::Pixels&gt;) { vertex.content_mask = value; }</code> |
| [U1_041](public-api/PR40-MAPPING.md?plain=1#L2060) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1403) | <code>fn check(mut vertex:G::PathVertex&lt;G::Pixels&gt;) { let field = &amp;vertex.st_position; }</code> |
| [U1_042](public-api/PR40-MAPPING.md?plain=1#L2065) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1404) | <code>fn check(mut vertex:G::PathVertex&lt;G::Pixels&gt;,value:G::Point&lt;f32&gt;) { vertex.st_position = value; }</code> |
| [U1_043](public-api/PR40-MAPPING.md?plain=1#L2070) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1405) | <code>fn check(mut vertex:G::PathVertex&lt;G::Pixels&gt;) { let field = &amp;vertex.xy_position; }</code> |
| [U1_044](public-api/PR40-MAPPING.md?plain=1#L2075) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1406) | <code>fn check(mut vertex:G::PathVertex&lt;G::Pixels&gt;,value:G::Point&lt;G::Pixels&gt;) { vertex.xy_position = value; }</code> |
| [U1_045](public-api/PR40-MAPPING.md?plain=1#L2080) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1407) | <code>fn check(mut value:G::PathId) { fn check&lt;V: Clone&gt;() {} check::&lt;G::PathId&gt;(); let _: G::PathId = value.clone(); }</code> |
| [U1_046](public-api/PR40-MAPPING.md?plain=1#L2085) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1408) | <code>fn check() { fn check&lt;V: Eq&gt;() {} check::&lt;G::PathId&gt;(); ; }</code> |
| [U1_047](public-api/PR40-MAPPING.md?plain=1#L2090) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1409) | <code>fn check(mut value:G::PathId,other:G::PathId) { fn check&lt;V: PartialEq&gt;() {} check::&lt;G::PathId&gt;(); let _ = value == other; }</code> |
| [U1_048](public-api/PR40-MAPPING.md?plain=1#L2095) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1410) | <code>fn check(mut value:G::PathId) { fn check&lt;V: Debug&gt;() {} check::&lt;G::PathId&gt;(); format!("{:?}", value); }</code> |
| [U1_049](public-api/PR40-MAPPING.md?plain=1#L2100) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1411) | <code>fn check(mut value:G::PathId) { fn check&lt;V: Hash&gt;() {} check::&lt;G::PathId&gt;(); value.hash(&amp;mut std::collections::hash_map::DefaultHasher::new()); }</code> |
| [U1_050](public-api/PR40-MAPPING.md?plain=1#L2105) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1412) | <code>fn check() { fn check&lt;V: Copy&gt;() {} check::&lt;G::PathId&gt;(); ; }</code> |
| [U1_052](public-api/PR40-MAPPING.md?plain=1#L2115) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1414) | <code>fn check() { fn check&lt;V: Send&gt;() {} check::&lt;G::PathId&gt;(); ; }</code> |
| [U1_054](public-api/PR40-MAPPING.md?plain=1#L2125) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1416) | <code>fn check() { fn check&lt;V: Sync&gt;() {} check::&lt;G::PathId&gt;(); ; }</code> |
| [U1_055](public-api/PR40-MAPPING.md?plain=1#L2130) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1417) | <code>fn check() { fn check&lt;V: Unpin&gt;() {} check::&lt;G::PathId&gt;(); ; }</code> |
| [U1_057](public-api/PR40-MAPPING.md?plain=1#L2140) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1419) | <code>fn check() { fn check&lt;V: RefUnwindSafe&gt;() {} check::&lt;G::PathId&gt;(); ; }</code> |
| [U1_058](public-api/PR40-MAPPING.md?plain=1#L2145) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1420) | <code>fn check() { fn check&lt;V: UnwindSafe&gt;() {} check::&lt;G::PathId&gt;(); ; }</code> |
| [U1_060](public-api/PR40-MAPPING.md?plain=1#L2155) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1422) | <code>fn check(mut value:G::PathVertex&lt;G::Pixels&gt;) { fn check&lt;V: Clone&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); let _: G::PathVertex&lt;G::Pixels&gt; = value.clone(); }</code> |
| [U1_062](public-api/PR40-MAPPING.md?plain=1#L2165) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1424) | <code>fn check(mut value:G::PathVertex&lt;G::Pixels&gt;) { fn check&lt;V: Debug&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); format!("{:?}", value); }</code> |
| [U1_066](public-api/PR40-MAPPING.md?plain=1#L2185) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1428) | <code>fn check() { fn check&lt;V: Send&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); ; }</code> |
| [U1_068](public-api/PR40-MAPPING.md?plain=1#L2195) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1430) | <code>fn check() { fn check&lt;V: Sync&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); ; }</code> |
| [U1_070](public-api/PR40-MAPPING.md?plain=1#L2205) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1432) | <code>fn check() { fn check&lt;V: Unpin&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); ; }</code> |
| [U1_074](public-api/PR40-MAPPING.md?plain=1#L2225) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1436) | <code>fn check() { fn check&lt;V: RefUnwindSafe&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); ; }</code> |
| [U1_076](public-api/PR40-MAPPING.md?plain=1#L2235) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1438) | <code>fn check() { fn check&lt;V: UnwindSafe&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); ; }</code> |
| [U1_086](public-api/PR40-MAPPING.md?plain=1#L2285) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1448) | <code>fn check(mut value:G::PathId) { fn check&lt;V: Into&lt;G::PathId&gt;&gt;() {} check::&lt;G::PathId&gt;(); let _: G::PathId = value.into(); }</code> |
| [U1_087](public-api/PR40-MAPPING.md?plain=1#L2290) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1449) | <code>fn check(mut value:G::PathVertex&lt;G::Pixels&gt;) { fn check&lt;V: Into&lt;G::PathVertex&lt;G::Pixels&gt;&gt;&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); let _: G::PathVertex&lt;G::Pixels&gt; = value.into(); }</code> |
| [U1_089](public-api/PR40-MAPPING.md?plain=1#L2300) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1451) | <code>fn check(mut value:G::PathId) { fn check&lt;V: TryFrom&lt;G::PathId&gt;&gt;() {} check::&lt;G::PathId&gt;(); let _: Result&lt;G::PathId,&lt;G::PathId as TryFrom&lt;G::PathId&gt;&gt;::Error&gt; = &lt;G::PathId&gt;::try_from(value); }</code> |
| [U1_090](public-api/PR40-MAPPING.md?plain=1#L2305) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1452) | <code>fn check(mut value:G::PathVertex&lt;G::Pixels&gt;) { fn check&lt;V: TryFrom&lt;G::PathVertex&lt;G::Pixels&gt;&gt;&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); let _: Result&lt;G::PathVertex&lt;G::Pixels&gt;,&lt;G::PathVertex&lt;G::Pixels&gt; as TryFrom&lt;G::PathVertex&lt;G::Pixels&gt;&gt;&gt;::Error&gt; = &lt;G::PathVertex&lt;G::Pixels&gt;&gt;::try_from(value); }</code> |
| [U1_092](public-api/PR40-MAPPING.md?plain=1#L2315) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1454) | <code>fn check(mut value:G::PathId) { fn check&lt;V: TryInto&lt;G::PathId&gt;&gt;() {} check::&lt;G::PathId&gt;(); let _: Result&lt;G::PathId,&lt;G::PathId as TryInto&lt;G::PathId&gt;&gt;::Error&gt; = value.try_into(); }</code> |
| [U1_093](public-api/PR40-MAPPING.md?plain=1#L2320) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1455) | <code>fn check(mut value:G::PathVertex&lt;G::Pixels&gt;) { fn check&lt;V: TryInto&lt;G::PathVertex&lt;G::Pixels&gt;&gt;&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); let _: Result&lt;G::PathVertex&lt;G::Pixels&gt;,&lt;G::PathVertex&lt;G::Pixels&gt; as TryInto&lt;G::PathVertex&lt;G::Pixels&gt;&gt;&gt;::Error&gt; = value.try_into(); }</code> |
| [U1_095](public-api/PR40-MAPPING.md?plain=1#L2330) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1457) | <code>fn check(mut value:G::PathId) { fn check&lt;V: ToOwned&gt;() {} check::&lt;G::PathId&gt;(); let owned: &lt;G::PathId as ToOwned&gt;::Owned = value.to_owned(); let _: G::PathId = owned; }</code> |
| [U1_096](public-api/PR40-MAPPING.md?plain=1#L2335) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1458) | <code>fn check(mut value:G::PathVertex&lt;G::Pixels&gt;) { fn check&lt;V: ToOwned&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); let owned: &lt;G::PathVertex&lt;G::Pixels&gt; as ToOwned&gt;::Owned = value.to_owned(); let _: G::PathVertex&lt;G::Pixels&gt; = owned; }</code> |
| [U1_098](public-api/PR40-MAPPING.md?plain=1#L2345) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1460) | <code>fn check(mut value:G::PathId) { fn check&lt;V: Any&gt;() {} check::&lt;G::PathId&gt;(); Any::type_id(&amp;value); }</code> |
| [U1_099](public-api/PR40-MAPPING.md?plain=1#L2350) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1461) | <code>fn check(mut value:G::PathVertex&lt;G::Pixels&gt;) { fn check&lt;V: Any&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); Any::type_id(&amp;value); }</code> |
| [U1_101](public-api/PR40-MAPPING.md?plain=1#L2360) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1463) | <code>fn check(mut value:G::PathId) { fn check&lt;V: Borrow&lt;G::PathId&gt;&gt;() {} check::&lt;G::PathId&gt;(); let _: &amp;G::PathId = Borrow::borrow(&amp;value); }</code> |
| [U1_102](public-api/PR40-MAPPING.md?plain=1#L2365) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1464) | <code>fn check(mut value:G::PathVertex&lt;G::Pixels&gt;) { fn check&lt;V: Borrow&lt;G::PathVertex&lt;G::Pixels&gt;&gt;&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); let _: &amp;G::PathVertex&lt;G::Pixels&gt; = Borrow::borrow(&amp;value); }</code> |
| [U1_104](public-api/PR40-MAPPING.md?plain=1#L2375) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1466) | <code>fn check(mut value:G::PathId) { fn check&lt;V: BorrowMut&lt;G::PathId&gt;&gt;() {} check::&lt;G::PathId&gt;(); let _: &amp;mut G::PathId = BorrowMut::borrow_mut(&amp;mut value); }</code> |
| [U1_105](public-api/PR40-MAPPING.md?plain=1#L2380) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1467) | <code>fn check(mut value:G::PathVertex&lt;G::Pixels&gt;) { fn check&lt;V: BorrowMut&lt;G::PathVertex&lt;G::Pixels&gt;&gt;&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); let _: &amp;mut G::PathVertex&lt;G::Pixels&gt; = BorrowMut::borrow_mut(&amp;mut value); }</code> |
| [U1_110](public-api/PR40-MAPPING.md?plain=1#L2405) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1472) | <code>fn check(mut value:G::PathId) { fn check&lt;V: From&lt;G::PathId&gt;&gt;() {} check::&lt;G::PathId&gt;(); &lt;G::PathId&gt;::from(value); }</code> |
| [U1_111](public-api/PR40-MAPPING.md?plain=1#L2410) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1473) | <code>fn check(mut value:G::PathVertex&lt;G::Pixels&gt;) { fn check&lt;V: From&lt;G::PathVertex&lt;G::Pixels&gt;&gt;&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); &lt;G::PathVertex&lt;G::Pixels&gt;&gt;::from(value); }</code> |
| [U1_159](public-api/PR40-MAPPING.md?plain=1#L2585) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1508) | <code>fn check(value:G::PathId,mut dest:G::PathId) { value.clone_into(&amp;mut dest); }</code> |
| [U1_176](public-api/PR40-MAPPING.md?plain=1#L2610) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1513) | <code>fn check(value:G::PathVertex&lt;G::Pixels&gt;,mut dest:G::PathVertex&lt;G::Pixels&gt;) { value.clone_into(&amp;mut dest); }</code> |
| [U1_214](public-api/PR40-MAPPING.md?plain=1#L2720) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1535) | <code>fn check(builder:G::PathBuilder,other:G::PathBuilder) { let mut path = builder.build().unwrap(); path.vertices.push(other.build().unwrap().vertices.pop().unwrap()); }</code> |
| [U6_011](public-api/PR40-MAPPING.md?plain=1#L3243) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1654) | <code>fn check(mut sprite:G::MonochromeSprite) { let value: u32 = sprite.pad; }</code> |
| [U6_012](public-api/PR40-MAPPING.md?plain=1#L3248) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1655) | <code>fn check(mut sprite:G::MonochromeSprite) { sprite.pad = 0u32; }</code> |
| [U6_013](public-api/PR40-MAPPING.md?plain=1#L3253) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1656) | <code>fn check(old:G::MonochromeSprite,value:u32) { G::MonochromeSprite { pad: value, ..old }; }</code> |
| [U7_037](public-api/PR40-MAPPING.md?plain=1#L3562) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1707) | <code>D::MIN.week(picker.week_start());</code> |
| [U8_001](public-api/PR40-MAPPING.md?plain=1#L3807) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1746) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check() { fn check&lt;T: Send&gt;() {} check::&lt;K::slider::SliderState&gt;(); }</code> |
| [U8_002](public-api/PR40-MAPPING.md?plain=1#L3812) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1747) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check(value:K::slider::SliderState) { std::thread::scope(&#124;s&#124; { s.spawn(move &#124;&#124; drop(value)); }); }</code> |
| [U8_003](public-api/PR40-MAPPING.md?plain=1#L3817) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1748) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check() { fn check&lt;T: Sync&gt;() {} check::&lt;K::slider::SliderState&gt;(); }</code> |
| [U8_004](public-api/PR40-MAPPING.md?plain=1#L3822) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1749) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check(value:K::slider::SliderState) { std::thread::scope(&#124;s&#124; { s.spawn(&#124;&#124; { inspect(&amp;value); }); }); }</code> |
| [U8_005](public-api/PR40-MAPPING.md?plain=1#L3827) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1750) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check() { fn check&lt;T: RefUnwindSafe&gt;() {} check::&lt;K::slider::SliderState&gt;(); }</code> |
| [U8_006](public-api/PR40-MAPPING.md?plain=1#L3832) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1751) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check(value:K::slider::SliderState) { std::panic::catch_unwind(&#124;&#124; inspect(&amp;value)); }</code> |
| [U8_007](public-api/PR40-MAPPING.md?plain=1#L3837) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1752) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check() { fn check&lt;T: UnwindSafe&gt;() {} check::&lt;K::slider::SliderState&gt;(); }</code> |
| [U8_008](public-api/PR40-MAPPING.md?plain=1#L3842) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1753) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check(value:K::slider::SliderState) { std::panic::catch_unwind(move &#124;&#124; drop(value)); }</code> |
| [U8_009](public-api/PR40-MAPPING.md?plain=1#L3847) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1754) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check&lt;E:K::sidebar::SidebarItem+'static+Send&gt;() { fn check&lt;T: Send&gt;() {} check::&lt;K::sidebar::SidebarGroup&lt;E&gt;&gt;(); }</code> |
| [U8_010](public-api/PR40-MAPPING.md?plain=1#L3852) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1755) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check&lt;E:K::sidebar::SidebarItem+'static+Send&gt;(value:K::sidebar::SidebarGroup&lt;E&gt;) { std::thread::scope(&#124;s&#124; { s.spawn(move &#124;&#124; drop(value)); }); }</code> |
| [U8_011](public-api/PR40-MAPPING.md?plain=1#L3857) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1756) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check&lt;E:K::sidebar::SidebarItem+'static+Sync&gt;() { fn check&lt;T: Sync&gt;() {} check::&lt;K::sidebar::SidebarGroup&lt;E&gt;&gt;(); }</code> |
| [U8_012](public-api/PR40-MAPPING.md?plain=1#L3862) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1757) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check&lt;E:K::sidebar::SidebarItem+'static+Sync&gt;(value:K::sidebar::SidebarGroup&lt;E&gt;) { std::thread::scope(&#124;s&#124; { s.spawn(&#124;&#124; { inspect(&amp;value); }); }); }</code> |
| [U8_013](public-api/PR40-MAPPING.md?plain=1#L3867) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1758) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check&lt;E:K::sidebar::SidebarItem+'static+RefUnwindSafe&gt;() { fn check&lt;T: RefUnwindSafe&gt;() {} check::&lt;K::sidebar::SidebarGroup&lt;E&gt;&gt;(); }</code> |
| [U8_014](public-api/PR40-MAPPING.md?plain=1#L3872) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1759) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check&lt;E:K::sidebar::SidebarItem+'static+RefUnwindSafe&gt;(value:K::sidebar::SidebarGroup&lt;E&gt;) { std::panic::catch_unwind(&#124;&#124; inspect(&amp;value)); }</code> |
| [U8_015](public-api/PR40-MAPPING.md?plain=1#L3877) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1760) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check&lt;E:K::sidebar::SidebarItem+'static+UnwindSafe&gt;() { fn check&lt;T: UnwindSafe&gt;() {} check::&lt;K::sidebar::SidebarGroup&lt;E&gt;&gt;(); }</code> |
| [U8_016](public-api/PR40-MAPPING.md?plain=1#L3882) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1761) | <code>use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect&lt;T&gt;(_:&amp;T) {} fn check&lt;E:K::sidebar::SidebarItem+'static+UnwindSafe&gt;(value:K::sidebar::SidebarGroup&lt;E&gt;) { std::panic::catch_unwind(move &#124;&#124; drop(value)); }</code> |
| [U8_019](public-api/PR40-MAPPING.md?plain=1#L3897) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1764) | <code>fn require_unpin&lt;T:Unpin&gt;() {} fn check&lt;X:Eq+std::hash::Hash+Into&lt;G::SharedString&gt;+'static&gt;() { require_unpin::&lt;K::chart::CandlestickChart&lt;(),X,f32&gt;&gt;(); }</code> |
| [U8_020](public-api/PR40-MAPPING.md?plain=1#L3902) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1765) | <code>fn require_unpin&lt;T:Unpin&gt;() {} fn check&lt;X:Eq+std::hash::Hash+Into&lt;G::SharedString&gt;+'static&gt;(mut chart:K::chart::CandlestickChart&lt;(),X,f32&gt;) { let _ = std::pin::Pin::new(&amp;mut chart); }</code> |

### D2-GUIDANCE-OWED-DERIVED · 51 failures (derived, not tested)

The linked receipts show the original blockers. The [default E0425 evidence](public-api/PR40-MAPPING.md#strict-derivation) covers 28 PathId and 23 PathVertex usages. Test-support remains OPEN. [Migration guidance is owed](public-api/PR40-MIGRATION.md#derived-failures) for each.

| Usage and evidence | Old usage |
|---|---|
| [U1_051](public-api/PR40-MAPPING.md?plain=1#L2110) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1413) · derived, not tested | <code>fn check() { fn need&lt;T: core::marker::Freeze&gt;() {} need::&lt;G::PathId&gt;(); }</code> |
| [U1_053](public-api/PR40-MAPPING.md?plain=1#L2120) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1415) · derived, not tested | <code>fn check() { fn need&lt;T: core::marker::StructuralPartialEq&gt;() {} need::&lt;G::PathId&gt;(); }</code> |
| [U1_056](public-api/PR40-MAPPING.md?plain=1#L2135) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1418) · derived, not tested | <code>fn check() { fn need&lt;T: core::marker::UnsafeUnpin&gt;() {} need::&lt;G::PathId&gt;(); }</code> |
| [U1_064](public-api/PR40-MAPPING.md?plain=1#L2175) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1426) · derived, not tested | <code>fn check() { fn need&lt;T: core::marker::Freeze&gt;() {} need::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); }</code> |
| [U1_072](public-api/PR40-MAPPING.md?plain=1#L2215) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1434) · derived, not tested | <code>fn check() { fn need&lt;T: core::marker::UnsafeUnpin&gt;() {} need::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); }</code> |
| [U1_077](public-api/PR40-MAPPING.md?plain=1#L2240) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1439) · derived, not tested | <code>fn check() { fn check&lt;V: equivalent::Equivalent&lt;G::PathId&gt;&gt;() {} check::&lt;G::PathId&gt;(); ; }</code> |
| [U1_078](public-api/PR40-MAPPING.md?plain=1#L2245) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1440) · derived, not tested | <code>fn check() { fn check&lt;V: hashbrown::Equivalent&lt;G::PathId&gt;&gt;() {} check::&lt;G::PathId&gt;(); ; }</code> |
| [U1_080](public-api/PR40-MAPPING.md?plain=1#L2255) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1442) · derived, not tested | <code>fn check() { fn need&lt;T: zerocopy::pointer::invariant::CastableFrom&lt;G::PathId, Initialized, Initialized&gt;&gt;() {} need::&lt;G::PathId&gt;(); }</code> |
| [U1_081](public-api/PR40-MAPPING.md?plain=1#L2260) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1443) · derived, not tested | <code>fn check() { fn need&lt;T: zerocopy::pointer::invariant::CastableFrom&lt;G::PathVertex&lt;G::Pixels&gt;, Initialized, Initialized&gt;&gt;() {} need::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); }</code> |
| [U1_083](public-api/PR40-MAPPING.md?plain=1#L2270) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1445) · derived, not tested | <code>fn check() { fn need&lt;T: zerocopy::pointer::invariant::CastableFrom&lt;G::PathId, Uninit, Uninit&gt;&gt;() {} need::&lt;G::PathId&gt;(); }</code> |
| [U1_084](public-api/PR40-MAPPING.md?plain=1#L2275) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1446) · derived, not tested | <code>fn check() { fn need&lt;T: zerocopy::pointer::invariant::CastableFrom&lt;G::PathVertex&lt;G::Pixels&gt;, Uninit, Uninit&gt;&gt;() {} need::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); }</code> |
| [U1_107](public-api/PR40-MAPPING.md?plain=1#L2390) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1469) · derived, not tested | <code>fn check() { fn need&lt;T: core::clone::CloneToUninit&gt;() {} need::&lt;G::PathId&gt;(); }</code> |
| [U1_108](public-api/PR40-MAPPING.md?plain=1#L2395) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1470) · derived, not tested | <code>fn check() { fn need&lt;T: core::clone::CloneToUninit&gt;() {} need::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); }</code> |
| [U1_113](public-api/PR40-MAPPING.md?plain=1#L2420) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1475) · derived, not tested | <code>fn check() { fn check&lt;V: crossbeam_epoch::Pointable&gt;() {} check::&lt;G::PathId&gt;(); ; }</code> |
| [U1_114](public-api/PR40-MAPPING.md?plain=1#L2425) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1476) · derived, not tested | <code>fn check() { fn check&lt;V: crossbeam_epoch::Pointable&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); ; }</code> |
| [U1_116](public-api/PR40-MAPPING.md?plain=1#L2435) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1478) · derived, not tested | <code>fn check() { fn check&lt;V: dyn_clone::DynClone&gt;() {} check::&lt;G::PathId&gt;(); ; }</code> |
| [U1_117](public-api/PR40-MAPPING.md?plain=1#L2440) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1479) · derived, not tested | <code>fn check() { fn check&lt;V: dyn_clone::DynClone&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); ; }</code> |
| [U1_119](public-api/PR40-MAPPING.md?plain=1#L2450) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1481) · derived, not tested | <code>fn check() { fn check&lt;V: either::IntoEither&gt;() {} check::&lt;G::PathId&gt;(); ; }</code> |
| [U1_120](public-api/PR40-MAPPING.md?plain=1#L2455) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1482) · derived, not tested | <code>fn check() { fn check&lt;V: either::IntoEither&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); ; }</code> |
| [U1_122](public-api/PR40-MAPPING.md?plain=1#L2465) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1484) · derived, not tested | <code>fn check() { fn need&lt;T: objc2::rc::autorelease::AutoreleaseSafe&gt;() {} need::&lt;G::PathId&gt;(); }</code> |
| [U1_123](public-api/PR40-MAPPING.md?plain=1#L2470) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1485) · derived, not tested | <code>fn check() { fn need&lt;T: objc2::rc::autorelease::AutoreleaseSafe&gt;() {} need::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); }</code> |
| [U1_125](public-api/PR40-MAPPING.md?plain=1#L2480) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1487) · derived, not tested | <code>fn check() { fn check&lt;V: tracing::Instrument&gt;() {} check::&lt;G::PathId&gt;(); ; }</code> |
| [U1_126](public-api/PR40-MAPPING.md?plain=1#L2485) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1488) · derived, not tested | <code>fn check() { fn check&lt;V: tracing::Instrument&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); ; }</code> |
| [U1_128](public-api/PR40-MAPPING.md?plain=1#L2495) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1490) · derived, not tested | <code>fn check() { fn check&lt;V: tracing::instrument::WithSubscriber&gt;() {} check::&lt;G::PathId&gt;(); ; }</code> |
| [U1_129](public-api/PR40-MAPPING.md?plain=1#L2500) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1491) · derived, not tested | <code>fn check() { fn check&lt;V: tracing::instrument::WithSubscriber&gt;() {} check::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); ; }</code> |
| [U1_131](public-api/PR40-MAPPING.md?plain=1#L2510) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1493) · derived, not tested | <code>fn check() { fn need&lt;T: yoke::erased::ErasedDestructor&gt;() {} need::&lt;G::PathId&gt;(); }</code> |
| [U1_132](public-api/PR40-MAPPING.md?plain=1#L2515) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1494) · derived, not tested | <code>fn check() { fn need&lt;T: yoke::erased::ErasedDestructor&gt;() {} need::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); }</code> |
| [U1_134](public-api/PR40-MAPPING.md?plain=1#L2525) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1496) · derived, not tested | <code>fn check() { fn need&lt;T: zerocopy::pointer::invariant::Read&lt;Exclusive, BecauseExclusive&gt;&gt;() {} need::&lt;G::PathId&gt;(); }</code> |
| [U1_135](public-api/PR40-MAPPING.md?plain=1#L2530) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1497) · derived, not tested | <code>fn check() { fn need&lt;T: zerocopy::pointer::invariant::Read&lt;Exclusive, BecauseExclusive&gt;&gt;() {} need::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); }</code> |
| [U1_137](public-api/PR40-MAPPING.md?plain=1#L2540) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1499) · derived, not tested | <code>fn check() { fn need&lt;T: ppv_lite86::types::VZip&lt;G::PathId&gt;&gt;() {} need::&lt;G::PathId&gt;(); }</code> |
| [U1_138](public-api/PR40-MAPPING.md?plain=1#L2545) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1500) · derived, not tested | <code>fn check() { fn need&lt;T: ppv_lite86::types::VZip&lt;G::PathVertex&lt;G::Pixels&gt;&gt;&gt;() {} need::&lt;G::PathVertex&lt;G::Pixels&gt;&gt;(); }</code> |
| [U1_140](public-api/PR40-MAPPING.md?plain=1#L2555) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1502) · derived, not tested | <code>fn check() { &lt;G::PathId as Pointable&gt;::ALIGN; }</code> |
| [U1_141](public-api/PR40-MAPPING.md?plain=1#L2560) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1503) · derived, not tested | <code>fn check() { &lt;G::PathVertex&lt;G::Pixels&gt; as Pointable&gt;::ALIGN; }</code> |
| [U1_155](public-api/PR40-MAPPING.md?plain=1#L2580) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1507) · derived, not tested | <code>fn check(value:G::PathId) { let _: Box&lt;G::PathId&gt; = dyn_clone::clone_box(&amp;value); }</code> |
| [U1_161](public-api/PR40-MAPPING.md?plain=1#L2590) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1509) · derived, not tested | <code>fn check(id:G::PathId,other_id:G::PathId) { equivalent::Equivalent::equivalent(&amp;id, &amp;other_id); }</code> |
| [U1_162](public-api/PR40-MAPPING.md?plain=1#L2595) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1510) · derived, not tested | <code>fn check(id:G::PathId,other_id:G::PathId) { hashbrown::Equivalent::equivalent(&amp;id, &amp;other_id); }</code> |
| [U1_171](public-api/PR40-MAPPING.md?plain=1#L2600) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1511) · derived, not tested | <code>fn check(value:G::PathId) { let out: V = value.vzip(); }</code> |
| [U1_172](public-api/PR40-MAPPING.md?plain=1#L2605) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1512) · derived, not tested | <code>fn check(value:G::PathVertex&lt;G::Pixels&gt;) { let _: Box&lt;G::PathVertex&lt;G::Pixels&gt;&gt; = dyn_clone::clone_box(&amp;value); }</code> |
| [U1_184](public-api/PR40-MAPPING.md?plain=1#L2615) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1514) · derived, not tested | <code>fn check(value:G::PathVertex&lt;G::Pixels&gt;) { let out: V = value.vzip(); }</code> |
| [U1_191](public-api/PR40-MAPPING.md?plain=1#L2625) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1516) · derived, not tested | <code>fn check() { type Output = &lt;G::PathId as Pointable&gt;::Init; }</code> |
| [U1_195](public-api/PR40-MAPPING.md?plain=1#L2630) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1517) · derived, not tested | <code>fn check() { type Output = &lt;G::PathVertex&lt;G::Pixels&gt; as Pointable&gt;::Init; }</code> |
| [U1_202](public-api/PR40-MAPPING.md?plain=1#L2660) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1523) · derived, not tested | <code>fn check(value:G::PathId,dst:*mut u8) { unsafe { value.clone_to_uninit(dst) }; }</code> |
| [U1_203](public-api/PR40-MAPPING.md?plain=1#L2665) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1524) · derived, not tested | <code>fn check(ptr:usize) { unsafe { &lt;G::PathId as Pointable&gt;::deref(ptr) }; }</code> |
| [U1_204](public-api/PR40-MAPPING.md?plain=1#L2670) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1525) · derived, not tested | <code>fn check(ptr:usize) { unsafe { &lt;G::PathId as Pointable&gt;::deref_mut(ptr) }; }</code> |
| [U1_205](public-api/PR40-MAPPING.md?plain=1#L2675) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1526) · derived, not tested | <code>fn check(ptr:usize) { unsafe { &lt;G::PathId as Pointable&gt;::drop(ptr) }; }</code> |
| [U1_206](public-api/PR40-MAPPING.md?plain=1#L2680) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1527) · derived, not tested | <code>fn check(value:G::PathId) { unsafe { &lt;G::PathId as Pointable&gt;::init(value) }; }</code> |
| [U1_207](public-api/PR40-MAPPING.md?plain=1#L2685) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1528) · derived, not tested | <code>fn check(value:G::PathVertex&lt;G::Pixels&gt;,dst:*mut u8) { unsafe { value.clone_to_uninit(dst) }; }</code> |
| [U1_208](public-api/PR40-MAPPING.md?plain=1#L2690) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1529) · derived, not tested | <code>fn check(ptr:usize) { unsafe { &lt;G::PathVertex&lt;G::Pixels&gt; as Pointable&gt;::deref(ptr) }; }</code> |
| [U1_209](public-api/PR40-MAPPING.md?plain=1#L2695) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1530) · derived, not tested | <code>fn check(ptr:usize) { unsafe { &lt;G::PathVertex&lt;G::Pixels&gt; as Pointable&gt;::deref_mut(ptr) }; }</code> |
| [U1_210](public-api/PR40-MAPPING.md?plain=1#L2700) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1531) · derived, not tested | <code>fn check(ptr:usize) { unsafe { &lt;G::PathVertex&lt;G::Pixels&gt; as Pointable&gt;::drop(ptr) }; }</code> |
| [U1_211](public-api/PR40-MAPPING.md?plain=1#L2705) · [receipt](public-api/PR40-MAPPING.md?plain=1#L1532) · derived, not tested | <code>fn check(value:G::PathVertex&lt;G::Pixels&gt;) { unsafe { &lt;G::PathVertex&lt;G::Pixels&gt; as Pointable&gt;::init(value) }; }</code> |

### 267 unverified addition groups

Each group below had **no conflict found by the step 3 inventory**. No group is cleared. The [search limits](public-api/PR40-MAPPING.md#conflict-inventory) and the [occurrence map](public-api/PR40-MAPPING.tsv) identify the scope. Filter `addition_group` by the named ID for exact records. Counts are report occurrences, including repeats across configurations.

| Group | Module or receiver | Kit Base | Kit Component | Fast default | Fast test-support |
|---|---|---:|---:|---:|---:|
| [A001](public-api/PR40-MAPPING.md?plain=1#L4765) | <code>Anchored</code> | 0 | 0 | 3 | 3 |
| [A003](public-api/PR40-MAPPING.md?plain=1#L4767) | <code>AnimationElement</code> | 0 | 0 | 3 | 3 |
| [A004](public-api/PR40-MAPPING.md?plain=1#L4768) | <code>AnyElement</code> | 0 | 0 | 3 | 3 |
| [A008](public-api/PR40-MAPPING.md?plain=1#L4772) | <code>Canvas</code> | 0 | 0 | 3 | 3 |
| [A010](public-api/PR40-MAPPING.md?plain=1#L4774) | <code>ContainerQuery</code> | 0 | 0 | 3 | 3 |
| [A013](public-api/PR40-MAPPING.md?plain=1#L4777) | <code>Deferred</code> | 0 | 0 | 3 | 3 |
| [A014](public-api/PR40-MAPPING.md?plain=1#L4778) | <code>Div</code> | 0 | 0 | 3 | 3 |
| [A016](public-api/PR40-MAPPING.md?plain=1#L4780) | <code>Empty</code> | 0 | 0 | 3 | 3 |
| [A017](public-api/PR40-MAPPING.md?plain=1#L4781) | <code>FillOptions</code> | 0 | 0 | 61 | 61 |
| [A021](public-api/PR40-MAPPING.md?plain=1#L4785) | <code>ImageCacheElement</code> | 0 | 0 | 3 | 3 |
| [A022](public-api/PR40-MAPPING.md?plain=1#L4786) | <code>Img</code> | 0 | 0 | 3 | 3 |
| [A023](public-api/PR40-MAPPING.md?plain=1#L4787) | <code>InteractiveText</code> | 0 | 0 | 3 | 3 |
| [A032](public-api/PR40-MAPPING.md?plain=1#L4796) | <code>List</code> | 0 | 0 | 3 | 3 |
| [A033](public-api/PR40-MAPPING.md?plain=1#L4797) | <code>MonochromeSprite</code> | 0 | 0 | 1 | 1 |
| [A039](public-api/PR40-MAPPING.md?plain=1#L4803) | <code>Path</code> | 0 | 0 | 52 | 52 |
| [A042](public-api/PR40-MAPPING.md?plain=1#L4806) | <code>PathStyle</code> | 0 | 0 | 2 | 2 |
| [A049](public-api/PR40-MAPPING.md?plain=1#L4813) | <code>Scene</code> | 0 | 0 | 3 | 3 |
| [A051](public-api/PR40-MAPPING.md?plain=1#L4815) | <code>Shadow</code> | 0 | 0 | 3 | 3 |
| [A052](public-api/PR40-MAPPING.md?plain=1#L4816) | <code>SpringAnimationElement</code> | 0 | 0 | 3 | 3 |
| [A054](public-api/PR40-MAPPING.md?plain=1#L4818) | <code>Stateful</code> | 0 | 0 | 3 | 3 |
| [A055](public-api/PR40-MAPPING.md?plain=1#L4819) | <code>StrokeOptions</code> | 0 | 0 | 64 | 64 |
| [A056](public-api/PR40-MAPPING.md?plain=1#L4820) | <code>StyledText</code> | 0 | 0 | 3 | 3 |
| [A057](public-api/PR40-MAPPING.md?plain=1#L4821) | <code>Surface</code> | 0 | 0 | 3 | 3 |
| [A062](public-api/PR40-MAPPING.md?plain=1#L4826) | <code>Text</code> | 0 | 0 | 3 | 3 |
| [A066](public-api/PR40-MAPPING.md?plain=1#L4830) | <code>UniformList</code> | 0 | 0 | 3 | 3 |
| [A081](public-api/PR40-MAPPING.md?plain=1#L4845) | <code>gpui_base</code> | 2 | 0 | 0 | 0 |
| [A082](public-api/PR40-MAPPING.md?plain=1#L4846) | <code>gpui_base::Accordion</code> | 17 | 0 | 0 | 0 |
| [A083](public-api/PR40-MAPPING.md?plain=1#L4847) | <code>gpui_base::AccordionHeader</code> | 17 | 0 | 0 | 0 |
| [A084](public-api/PR40-MAPPING.md?plain=1#L4848) | <code>gpui_base::AccordionItem</code> | 17 | 0 | 0 | 0 |
| [A085](public-api/PR40-MAPPING.md?plain=1#L4849) | <code>gpui_base::AccordionPanel</code> | 17 | 0 | 0 | 0 |
| [A086](public-api/PR40-MAPPING.md?plain=1#L4850) | <code>gpui_base::AccordionTrigger</code> | 17 | 0 | 0 | 0 |
| [A087](public-api/PR40-MAPPING.md?plain=1#L4851) | <code>gpui_base::AlertDialog</code> | 17 | 0 | 0 | 0 |
| [A088](public-api/PR40-MAPPING.md?plain=1#L4852) | <code>gpui_base::AlertDialogAction</code> | 17 | 0 | 0 | 0 |
| [A089](public-api/PR40-MAPPING.md?plain=1#L4853) | <code>gpui_base::AlertDialogBackdrop</code> | 17 | 0 | 0 | 0 |
| [A090](public-api/PR40-MAPPING.md?plain=1#L4854) | <code>gpui_base::AlertDialogCancel</code> | 17 | 0 | 0 | 0 |
| [A091](public-api/PR40-MAPPING.md?plain=1#L4855) | <code>gpui_base::AlertDialogClose</code> | 17 | 0 | 0 | 0 |
| [A092](public-api/PR40-MAPPING.md?plain=1#L4856) | <code>gpui_base::AlertDialogDescription</code> | 17 | 0 | 0 | 0 |
| [A093](public-api/PR40-MAPPING.md?plain=1#L4857) | <code>gpui_base::AlertDialogPopup</code> | 17 | 0 | 0 | 0 |
| [A094](public-api/PR40-MAPPING.md?plain=1#L4858) | <code>gpui_base::AlertDialogTitle</code> | 17 | 0 | 0 | 0 |
| [A095](public-api/PR40-MAPPING.md?plain=1#L4859) | <code>gpui_base::Avatar</code> | 16 | 0 | 0 | 0 |
| [A096](public-api/PR40-MAPPING.md?plain=1#L4860) | <code>gpui_base::AvatarFallback</code> | 17 | 0 | 0 | 0 |
| [A097](public-api/PR40-MAPPING.md?plain=1#L4861) | <code>gpui_base::AvatarImage</code> | 16 | 0 | 0 | 0 |
| [A098](public-api/PR40-MAPPING.md?plain=1#L4862) | <code>gpui_base::Button</code> | 22 | 0 | 0 | 0 |
| [A099](public-api/PR40-MAPPING.md?plain=1#L4863) | <code>gpui_base::Calendar</code> | 16 | 0 | 0 | 0 |
| [A100](public-api/PR40-MAPPING.md?plain=1#L4864) | <code>gpui_base::CalendarItem</code> | 17 | 0 | 0 | 0 |
| [A102](public-api/PR40-MAPPING.md?plain=1#L4866) | <code>gpui_base::Checkbox</code> | 17 | 0 | 0 | 0 |
| [A103](public-api/PR40-MAPPING.md?plain=1#L4867) | <code>gpui_base::CheckboxIndicator</code> | 17 | 0 | 0 | 0 |
| [A104](public-api/PR40-MAPPING.md?plain=1#L4868) | <code>gpui_base::Collapsible</code> | 17 | 0 | 0 | 0 |
| [A105](public-api/PR40-MAPPING.md?plain=1#L4869) | <code>gpui_base::ColorPicker</code> | 17 | 0 | 0 | 0 |
| [A106](public-api/PR40-MAPPING.md?plain=1#L4870) | <code>gpui_base::ColorSwatch</code> | 17 | 0 | 0 | 0 |
| [A107](public-api/PR40-MAPPING.md?plain=1#L4871) | <code>gpui_base::Combobox</code> | 17 | 0 | 0 | 0 |
| [A108](public-api/PR40-MAPPING.md?plain=1#L4872) | <code>gpui_base::Date</code> | 6 | 0 | 0 | 0 |
| [A109](public-api/PR40-MAPPING.md?plain=1#L4873) | <code>gpui_base::DatePicker</code> | 17 | 0 | 0 | 0 |
| [A110](public-api/PR40-MAPPING.md?plain=1#L4874) | <code>gpui_base::Dialog</code> | 17 | 0 | 0 | 0 |
| [A111](public-api/PR40-MAPPING.md?plain=1#L4875) | <code>gpui_base::DialogBackdrop</code> | 17 | 0 | 0 | 0 |
| [A112](public-api/PR40-MAPPING.md?plain=1#L4876) | <code>gpui_base::DialogClose</code> | 17 | 0 | 0 | 0 |
| [A113](public-api/PR40-MAPPING.md?plain=1#L4877) | <code>gpui_base::DialogDescription</code> | 17 | 0 | 0 | 0 |
| [A114](public-api/PR40-MAPPING.md?plain=1#L4878) | <code>gpui_base::DialogPopup</code> | 17 | 0 | 0 | 0 |
| [A115](public-api/PR40-MAPPING.md?plain=1#L4879) | <code>gpui_base::DialogTitle</code> | 17 | 0 | 0 | 0 |
| [A116](public-api/PR40-MAPPING.md?plain=1#L4880) | <code>gpui_base::Editor</code> | 102 | 0 | 0 | 0 |
| [A119](public-api/PR40-MAPPING.md?plain=1#L4883) | <code>gpui_base::GridLayout</code> | 32 | 0 | 0 | 0 |
| [A120](public-api/PR40-MAPPING.md?plain=1#L4884) | <code>gpui_base::HoverCard</code> | 16 | 0 | 0 | 0 |
| [A121](public-api/PR40-MAPPING.md?plain=1#L4885) | <code>gpui_base::InputBase</code> | 34 | 0 | 0 | 0 |
| [A122](public-api/PR40-MAPPING.md?plain=1#L4886) | <code>gpui_base::LayoutDirection</code> | 75 | 0 | 0 | 0 |
| [A123](public-api/PR40-MAPPING.md?plain=1#L4887) | <code>gpui_base::Link</code> | 17 | 0 | 0 | 0 |
| [A124](public-api/PR40-MAPPING.md?plain=1#L4888) | <code>gpui_base::LogicalStyledExt</code> | 16 | 0 | 0 | 0 |
| [A125](public-api/PR40-MAPPING.md?plain=1#L4889) | <code>gpui_base::Matcher</code> | 2 | 0 | 0 | 0 |
| [A126](public-api/PR40-MAPPING.md?plain=1#L4890) | <code>gpui_base::MotionReveal</code> | 6 | 0 | 0 | 0 |
| [A127](public-api/PR40-MAPPING.md?plain=1#L4891) | <code>gpui_base::NavPage</code> | 16 | 0 | 0 | 0 |
| [A128](public-api/PR40-MAPPING.md?plain=1#L4892) | <code>gpui_base::NavStack</code> | 16 | 0 | 0 | 0 |
| [A129](public-api/PR40-MAPPING.md?plain=1#L4893) | <code>gpui_base::NumberInput</code> | 18 | 0 | 0 | 0 |
| [A130](public-api/PR40-MAPPING.md?plain=1#L4894) | <code>gpui_base::NumberInputText</code> | 17 | 0 | 0 | 0 |
| [A131](public-api/PR40-MAPPING.md?plain=1#L4895) | <code>gpui_base::OtpInput</code> | 17 | 0 | 0 | 0 |
| [A132](public-api/PR40-MAPPING.md?plain=1#L4896) | <code>gpui_base::Pagination</code> | 17 | 0 | 0 | 0 |
| [A133](public-api/PR40-MAPPING.md?plain=1#L4897) | <code>gpui_base::Popover</code> | 17 | 0 | 0 | 0 |
| [A134](public-api/PR40-MAPPING.md?plain=1#L4898) | <code>gpui_base::Popup</code> | 17 | 0 | 0 | 0 |
| [A135](public-api/PR40-MAPPING.md?plain=1#L4899) | <code>gpui_base::Positioner</code> | 3 | 0 | 0 | 0 |
| [A136](public-api/PR40-MAPPING.md?plain=1#L4900) | <code>gpui_base::Progress</code> | 17 | 0 | 0 | 0 |
| [A137](public-api/PR40-MAPPING.md?plain=1#L4901) | <code>gpui_base::ProgressIndicator</code> | 17 | 0 | 0 | 0 |
| [A138](public-api/PR40-MAPPING.md?plain=1#L4902) | <code>gpui_base::ProgressTrack</code> | 17 | 0 | 0 | 0 |
| [A139](public-api/PR40-MAPPING.md?plain=1#L4903) | <code>gpui_base::Radio</code> | 17 | 0 | 0 | 0 |
| [A140](public-api/PR40-MAPPING.md?plain=1#L4904) | <code>gpui_base::RadioGroup</code> | 17 | 0 | 0 | 0 |
| [A141](public-api/PR40-MAPPING.md?plain=1#L4905) | <code>gpui_base::ReduceMotionPreference</code> | 68 | 0 | 0 | 0 |
| [A144](public-api/PR40-MAPPING.md?plain=1#L4908) | <code>gpui_base::ResizeHandle</code> | 6 | 0 | 0 | 0 |
| [A145](public-api/PR40-MAPPING.md?plain=1#L4909) | <code>gpui_base::Root</code> | 16 | 0 | 0 | 0 |
| [A146](public-api/PR40-MAPPING.md?plain=1#L4910) | <code>gpui_base::RootPlugin</code> | 1 | 0 | 0 | 0 |
| [A147](public-api/PR40-MAPPING.md?plain=1#L4911) | <code>gpui_base::RoundedFrameCover</code> | 1 | 0 | 0 | 0 |
| [A148](public-api/PR40-MAPPING.md?plain=1#L4912) | <code>gpui_base::ScrollBounce</code> | 1 | 0 | 0 | 0 |
| [A149](public-api/PR40-MAPPING.md?plain=1#L4913) | <code>gpui_base::ScrollableMask</code> | 1 | 0 | 0 | 0 |
| [A152](public-api/PR40-MAPPING.md?plain=1#L4916) | <code>gpui_base::Select</code> | 17 | 0 | 0 | 0 |
| [A153](public-api/PR40-MAPPING.md?plain=1#L4917) | <code>gpui_base::SelectableText</code> | 4 | 0 | 0 | 0 |
| [A154](public-api/PR40-MAPPING.md?plain=1#L4918) | <code>gpui_base::Sheet</code> | 16 | 0 | 0 | 0 |
| [A155](public-api/PR40-MAPPING.md?plain=1#L4919) | <code>gpui_base::StateStyle</code> | 16 | 0 | 0 | 0 |
| [A156](public-api/PR40-MAPPING.md?plain=1#L4920) | <code>gpui_base::Switch</code> | 17 | 0 | 0 | 0 |
| [A157](public-api/PR40-MAPPING.md?plain=1#L4921) | <code>gpui_base::SwitchThumb</code> | 17 | 0 | 0 | 0 |
| [A158](public-api/PR40-MAPPING.md?plain=1#L4922) | <code>gpui_base::SwitchTrack</code> | 17 | 0 | 0 | 0 |
| [A159](public-api/PR40-MAPPING.md?plain=1#L4923) | <code>gpui_base::Tab</code> | 18 | 0 | 0 | 0 |
| [A160](public-api/PR40-MAPPING.md?plain=1#L4924) | <code>gpui_base::Table</code> | 17 | 0 | 0 | 0 |
| [A161](public-api/PR40-MAPPING.md?plain=1#L4925) | <code>gpui_base::TableBody</code> | 17 | 0 | 0 | 0 |
| [A162](public-api/PR40-MAPPING.md?plain=1#L4926) | <code>gpui_base::TableCaption</code> | 17 | 0 | 0 | 0 |
| [A163](public-api/PR40-MAPPING.md?plain=1#L4927) | <code>gpui_base::TableCell</code> | 17 | 0 | 0 | 0 |
| [A164](public-api/PR40-MAPPING.md?plain=1#L4928) | <code>gpui_base::TableHead</code> | 17 | 0 | 0 | 0 |
| [A165](public-api/PR40-MAPPING.md?plain=1#L4929) | <code>gpui_base::TableHeader</code> | 17 | 0 | 0 | 0 |
| [A166](public-api/PR40-MAPPING.md?plain=1#L4930) | <code>gpui_base::TableRow</code> | 17 | 0 | 0 | 0 |
| [A167](public-api/PR40-MAPPING.md?plain=1#L4931) | <code>gpui_base::Tabs</code> | 18 | 0 | 0 | 0 |
| [A168](public-api/PR40-MAPPING.md?plain=1#L4932) | <code>gpui_base::TextSelectionLayer</code> | 1 | 0 | 0 | 0 |
| [A169](public-api/PR40-MAPPING.md?plain=1#L4933) | <code>gpui_base::TimeField</code> | 16 | 0 | 0 | 0 |
| [A170](public-api/PR40-MAPPING.md?plain=1#L4934) | <code>gpui_base::TimeFieldEvent</code> | 1 | 0 | 0 | 0 |
| [A171](public-api/PR40-MAPPING.md?plain=1#L4935) | <code>gpui_base::TimeFieldSegment</code> | 17 | 0 | 0 | 0 |
| [A172](public-api/PR40-MAPPING.md?plain=1#L4936) | <code>gpui_base::Toast</code> | 17 | 0 | 0 | 0 |
| [A173](public-api/PR40-MAPPING.md?plain=1#L4937) | <code>gpui_base::ToastStack</code> | 17 | 0 | 0 | 0 |
| [A174](public-api/PR40-MAPPING.md?plain=1#L4938) | <code>gpui_base::Toggle</code> | 17 | 0 | 0 | 0 |
| [A175](public-api/PR40-MAPPING.md?plain=1#L4939) | <code>gpui_base::ToggleGroup</code> | 17 | 0 | 0 | 0 |
| [A176](public-api/PR40-MAPPING.md?plain=1#L4940) | <code>gpui_base::Toolbar</code> | 17 | 0 | 0 | 0 |
| [A177](public-api/PR40-MAPPING.md?plain=1#L4941) | <code>gpui_base::ToolbarGroup</code> | 17 | 0 | 0 | 0 |
| [A178](public-api/PR40-MAPPING.md?plain=1#L4942) | <code>gpui_base::Tooltip</code> | 17 | 0 | 0 | 0 |
| [A179](public-api/PR40-MAPPING.md?plain=1#L4943) | <code>gpui_base::TooltipPositioner</code> | 2 | 0 | 0 | 0 |
| [A180](public-api/PR40-MAPPING.md?plain=1#L4944) | <code>gpui_base::TooltipRequest</code> | 1 | 0 | 0 | 0 |
| [A181](public-api/PR40-MAPPING.md?plain=1#L4945) | <code>gpui_base::Tree</code> | 16 | 0 | 0 | 0 |
| [A184](public-api/PR40-MAPPING.md?plain=1#L4948) | <code>gpui_base::VirtualList</code> | 17 | 0 | 0 | 0 |
| [A191](public-api/PR40-MAPPING.md?plain=1#L4955) | <code>gpui_base::input::EditorScrollbarContext</code> | 3 | 0 | 0 | 0 |
| [A199](public-api/PR40-MAPPING.md?plain=1#L4963) | <code>gpui_base::input::InputPresentation</code> | 1 | 0 | 0 | 0 |
| [A212](public-api/PR40-MAPPING.md?plain=1#L4976) | <code>gpui_base::plot::PlotAppearScope</code> | 1 | 0 | 0 | 0 |
| [A214](public-api/PR40-MAPPING.md?plain=1#L4978) | <code>gpui_base::slider::Slider</code> | 34 | 0 | 0 | 0 |
| [A215](public-api/PR40-MAPPING.md?plain=1#L4979) | <code>gpui_base::slider::SliderIndicator</code> | 34 | 0 | 0 | 0 |
| [A217](public-api/PR40-MAPPING.md?plain=1#L4981) | <code>gpui_base::slider::SliderThumb</code> | 34 | 0 | 0 | 0 |
| [A218](public-api/PR40-MAPPING.md?plain=1#L4982) | <code>gpui_base::slider::SliderTrack</code> | 34 | 0 | 0 | 0 |
| [A219](public-api/PR40-MAPPING.md?plain=1#L4983) | <code>gpui_base::text::Link</code> | 67 | 0 | 0 | 0 |
| [A221](public-api/PR40-MAPPING.md?plain=1#L4985) | <code>gpui_base::text::TextView</code> | 46 | 0 | 0 | 0 |
| [A222](public-api/PR40-MAPPING.md?plain=1#L4986) | <code>gpui_base::text::TextViewPrepaintState</code> | 2 | 0 | 0 | 0 |
| [A223](public-api/PR40-MAPPING.md?plain=1#L4987) | <code>gpui_base::text::TextViewStyle</code> | 4 | 0 | 0 | 0 |
| [A226](public-api/PR40-MAPPING.md?plain=1#L4990) | <code>gpui_component::Icon</code> | 0 | 1 | 0 | 0 |
| [A227](public-api/PR40-MAPPING.md?plain=1#L4991) | <code>gpui_component::ThemeColor</code> | 0 | 1 | 0 | 0 |
| [A228](public-api/PR40-MAPPING.md?plain=1#L4992) | <code>gpui_component::ThemeConfigColors</code> | 0 | 1 | 0 | 0 |
| [A231](public-api/PR40-MAPPING.md?plain=1#L4995) | <code>gpui_component::ThemeTokens</code> | 0 | 1 | 0 | 0 |
| [A232](public-api/PR40-MAPPING.md?plain=1#L4996) | <code>gpui_component::TitleBar</code> | 0 | 1 | 0 | 0 |
| [A233](public-api/PR40-MAPPING.md?plain=1#L4997) | <code>gpui_component::accordion::Accordion</code> | 0 | 1 | 0 | 0 |
| [A234](public-api/PR40-MAPPING.md?plain=1#L4998) | <code>gpui_component::accordion::AccordionItem</code> | 0 | 1 | 0 | 0 |
| [A235](public-api/PR40-MAPPING.md?plain=1#L4999) | <code>gpui_component::alert::Alert</code> | 0 | 1 | 0 | 0 |
| [A236](public-api/PR40-MAPPING.md?plain=1#L5000) | <code>gpui_component::attachment::Attachment</code> | 0 | 1 | 0 | 0 |
| [A237](public-api/PR40-MAPPING.md?plain=1#L5001) | <code>gpui_component::attachment::AttachmentActions</code> | 0 | 1 | 0 | 0 |
| [A238](public-api/PR40-MAPPING.md?plain=1#L5002) | <code>gpui_component::attachment::AttachmentContent</code> | 0 | 1 | 0 | 0 |
| [A239](public-api/PR40-MAPPING.md?plain=1#L5003) | <code>gpui_component::attachment::AttachmentDescription</code> | 0 | 1 | 0 | 0 |
| [A240](public-api/PR40-MAPPING.md?plain=1#L5004) | <code>gpui_component::attachment::AttachmentGroup</code> | 0 | 1 | 0 | 0 |
| [A241](public-api/PR40-MAPPING.md?plain=1#L5005) | <code>gpui_component::attachment::AttachmentMedia</code> | 0 | 1 | 0 | 0 |
| [A242](public-api/PR40-MAPPING.md?plain=1#L5006) | <code>gpui_component::attachment::AttachmentTitle</code> | 0 | 1 | 0 | 0 |
| [A243](public-api/PR40-MAPPING.md?plain=1#L5007) | <code>gpui_component::avatar::Avatar</code> | 0 | 1 | 0 | 0 |
| [A244](public-api/PR40-MAPPING.md?plain=1#L5008) | <code>gpui_component::avatar::AvatarGroup</code> | 0 | 1 | 0 | 0 |
| [A245](public-api/PR40-MAPPING.md?plain=1#L5009) | <code>gpui_component::breadcrumb::Breadcrumb</code> | 0 | 1 | 0 | 0 |
| [A246](public-api/PR40-MAPPING.md?plain=1#L5010) | <code>gpui_component::breadcrumb::BreadcrumbItem</code> | 0 | 1 | 0 | 0 |
| [A247](public-api/PR40-MAPPING.md?plain=1#L5011) | <code>gpui_component::bubble::Bubble</code> | 0 | 1 | 0 | 0 |
| [A248](public-api/PR40-MAPPING.md?plain=1#L5012) | <code>gpui_component::bubble::BubbleContent</code> | 0 | 1 | 0 | 0 |
| [A249](public-api/PR40-MAPPING.md?plain=1#L5013) | <code>gpui_component::bubble::BubbleGroup</code> | 0 | 1 | 0 | 0 |
| [A250](public-api/PR40-MAPPING.md?plain=1#L5014) | <code>gpui_component::bubble::BubbleReactions</code> | 0 | 1 | 0 | 0 |
| [A253](public-api/PR40-MAPPING.md?plain=1#L5017) | <code>gpui_component::button::ButtonGroup</code> | 0 | 1 | 0 | 0 |
| [A254](public-api/PR40-MAPPING.md?plain=1#L5018) | <code>gpui_component::button::DropdownButton</code> | 0 | 1 | 0 | 0 |
| [A255](public-api/PR40-MAPPING.md?plain=1#L5019) | <code>gpui_component::button::Toggle</code> | 0 | 1 | 0 | 0 |
| [A256](public-api/PR40-MAPPING.md?plain=1#L5020) | <code>gpui_component::button::ToggleGroup</code> | 0 | 1 | 0 | 0 |
| [A257](public-api/PR40-MAPPING.md?plain=1#L5021) | <code>gpui_component::calendar::Calendar</code> | 0 | 1 | 0 | 0 |
| [A258](public-api/PR40-MAPPING.md?plain=1#L5022) | <code>gpui_component::carousel::Carousel</code> | 0 | 1 | 0 | 0 |
| [A259](public-api/PR40-MAPPING.md?plain=1#L5023) | <code>gpui_component::carousel::CarouselContent</code> | 0 | 1 | 0 | 0 |
| [A260](public-api/PR40-MAPPING.md?plain=1#L5024) | <code>gpui_component::carousel::CarouselItem</code> | 0 | 1 | 0 | 0 |
| [A261](public-api/PR40-MAPPING.md?plain=1#L5025) | <code>gpui_component::carousel::CarouselNext</code> | 0 | 1 | 0 | 0 |
| [A262](public-api/PR40-MAPPING.md?plain=1#L5026) | <code>gpui_component::carousel::CarouselPagination</code> | 0 | 1 | 0 | 0 |
| [A263](public-api/PR40-MAPPING.md?plain=1#L5027) | <code>gpui_component::carousel::CarouselPaginationItem</code> | 0 | 1 | 0 | 0 |
| [A264](public-api/PR40-MAPPING.md?plain=1#L5028) | <code>gpui_component::carousel::CarouselPrevious</code> | 0 | 1 | 0 | 0 |
| [A274](public-api/PR40-MAPPING.md?plain=1#L5038) | <code>gpui_component::collapsible::Collapsible</code> | 0 | 1 | 0 | 0 |
| [A275](public-api/PR40-MAPPING.md?plain=1#L5039) | <code>gpui_component::color_picker::ColorPicker</code> | 0 | 1 | 0 | 0 |
| [A276](public-api/PR40-MAPPING.md?plain=1#L5040) | <code>gpui_component::color_picker::ColorSelect</code> | 0 | 1 | 0 | 0 |
| [A279](public-api/PR40-MAPPING.md?plain=1#L5043) | <code>gpui_component::date_picker::DatePicker</code> | 0 | 1 | 0 | 0 |
| [A280](public-api/PR40-MAPPING.md?plain=1#L5044) | <code>gpui_component::date_picker::DateRangePresetValue</code> | 0 | 2 | 0 | 0 |
| [A281](public-api/PR40-MAPPING.md?plain=1#L5045) | <code>gpui_component::date_picker::DateTime</code> | 0 | 6 | 0 | 0 |
| [A282](public-api/PR40-MAPPING.md?plain=1#L5046) | <code>gpui_component::dialog::AlertDialog</code> | 0 | 1 | 0 | 0 |
| [A283](public-api/PR40-MAPPING.md?plain=1#L5047) | <code>gpui_component::dialog::Dialog</code> | 0 | 1 | 0 | 0 |
| [A284](public-api/PR40-MAPPING.md?plain=1#L5048) | <code>gpui_component::dialog::DialogContent</code> | 0 | 1 | 0 | 0 |
| [A285](public-api/PR40-MAPPING.md?plain=1#L5049) | <code>gpui_component::dialog::DialogDescription</code> | 0 | 1 | 0 | 0 |
| [A286](public-api/PR40-MAPPING.md?plain=1#L5050) | <code>gpui_component::dialog::DialogFooter</code> | 0 | 1 | 0 | 0 |
| [A287](public-api/PR40-MAPPING.md?plain=1#L5051) | <code>gpui_component::dialog::DialogHeader</code> | 0 | 1 | 0 | 0 |
| [A288](public-api/PR40-MAPPING.md?plain=1#L5052) | <code>gpui_component::dialog::DialogTitle</code> | 0 | 1 | 0 | 0 |
| [A296](public-api/PR40-MAPPING.md?plain=1#L5060) | <code>gpui_component::empty::Empty</code> | 0 | 1 | 0 | 0 |
| [A297](public-api/PR40-MAPPING.md?plain=1#L5061) | <code>gpui_component::empty::EmptyContent</code> | 0 | 1 | 0 | 0 |
| [A298](public-api/PR40-MAPPING.md?plain=1#L5062) | <code>gpui_component::empty::EmptyDescription</code> | 0 | 1 | 0 | 0 |
| [A299](public-api/PR40-MAPPING.md?plain=1#L5063) | <code>gpui_component::empty::EmptyHeader</code> | 0 | 1 | 0 | 0 |
| [A300](public-api/PR40-MAPPING.md?plain=1#L5064) | <code>gpui_component::empty::EmptyMedia</code> | 0 | 1 | 0 | 0 |
| [A301](public-api/PR40-MAPPING.md?plain=1#L5065) | <code>gpui_component::empty::EmptyTitle</code> | 0 | 1 | 0 | 0 |
| [A302](public-api/PR40-MAPPING.md?plain=1#L5066) | <code>gpui_component::form::Field</code> | 0 | 1 | 0 | 0 |
| [A303](public-api/PR40-MAPPING.md?plain=1#L5067) | <code>gpui_component::form::Form</code> | 0 | 1 | 0 | 0 |
| [A304](public-api/PR40-MAPPING.md?plain=1#L5068) | <code>gpui_component::group_box::GroupBox</code> | 0 | 1 | 0 | 0 |
| [A306](public-api/PR40-MAPPING.md?plain=1#L5070) | <code>gpui_component::hover_card::HoverCard</code> | 0 | 1 | 0 | 0 |
| [A312](public-api/PR40-MAPPING.md?plain=1#L5076) | <code>gpui_component::input::InputGroup</code> | 0 | 1 | 0 | 0 |
| [A313](public-api/PR40-MAPPING.md?plain=1#L5077) | <code>gpui_component::input::InputGroupAddon</code> | 0 | 1 | 0 | 0 |
| [A314](public-api/PR40-MAPPING.md?plain=1#L5078) | <code>gpui_component::input::InputGroupButton</code> | 0 | 1 | 0 | 0 |
| [A315](public-api/PR40-MAPPING.md?plain=1#L5079) | <code>gpui_component::input::InputGroupText</code> | 0 | 1 | 0 | 0 |
| [A318](public-api/PR40-MAPPING.md?plain=1#L5082) | <code>gpui_component::input::InputToken</code> | 0 | 1 | 0 | 0 |
| [A331](public-api/PR40-MAPPING.md?plain=1#L5095) | <code>gpui_component::input::Textarea</code> | 0 | 1 | 0 | 0 |
| [A334](public-api/PR40-MAPPING.md?plain=1#L5098) | <code>gpui_component::link::Link</code> | 0 | 1 | 0 | 0 |
| [A335](public-api/PR40-MAPPING.md?plain=1#L5099) | <code>gpui_component::list::List</code> | 0 | 1 | 0 | 0 |
| [A336](public-api/PR40-MAPPING.md?plain=1#L5100) | <code>gpui_component::list::ListItem</code> | 0 | 1 | 0 | 0 |
| [A338](public-api/PR40-MAPPING.md?plain=1#L5102) | <code>gpui_component::live_region::LiveRegion</code> | 0 | 84 | 0 | 0 |
| [A339](public-api/PR40-MAPPING.md?plain=1#L5103) | <code>gpui_component::marker::Marker</code> | 0 | 1 | 0 | 0 |
| [A340](public-api/PR40-MAPPING.md?plain=1#L5104) | <code>gpui_component::marker::MarkerContent</code> | 0 | 1 | 0 | 0 |
| [A341](public-api/PR40-MAPPING.md?plain=1#L5105) | <code>gpui_component::marker::MarkerIcon</code> | 0 | 1 | 0 | 0 |
| [A342](public-api/PR40-MAPPING.md?plain=1#L5106) | <code>gpui_component::menu::ContextMenu</code> | 0 | 2 | 0 | 0 |
| [A346](public-api/PR40-MAPPING.md?plain=1#L5110) | <code>gpui_component::message::Message</code> | 0 | 1 | 0 | 0 |
| [A347](public-api/PR40-MAPPING.md?plain=1#L5111) | <code>gpui_component::message::MessageAvatar</code> | 0 | 1 | 0 | 0 |
| [A348](public-api/PR40-MAPPING.md?plain=1#L5112) | <code>gpui_component::message::MessageContent</code> | 0 | 1 | 0 | 0 |
| [A349](public-api/PR40-MAPPING.md?plain=1#L5113) | <code>gpui_component::message::MessageFooter</code> | 0 | 1 | 0 | 0 |
| [A350](public-api/PR40-MAPPING.md?plain=1#L5114) | <code>gpui_component::message::MessageGroup</code> | 0 | 1 | 0 | 0 |
| [A351](public-api/PR40-MAPPING.md?plain=1#L5115) | <code>gpui_component::message::MessageHeader</code> | 0 | 1 | 0 | 0 |
| [A352](public-api/PR40-MAPPING.md?plain=1#L5116) | <code>gpui_component::message_scroller::MessageScroller</code> | 0 | 1 | 0 | 0 |
| [A354](public-api/PR40-MAPPING.md?plain=1#L5118) | <code>gpui_component::notification::Notification</code> | 0 | 1 | 0 | 0 |
| [A355](public-api/PR40-MAPPING.md?plain=1#L5119) | <code>gpui_component::pagination::Pagination</code> | 0 | 1 | 0 | 0 |
| [A356](public-api/PR40-MAPPING.md?plain=1#L5120) | <code>gpui_component::plot::tooltip::Tooltip</code> | 0 | 1 | 0 | 0 |
| [A358](public-api/PR40-MAPPING.md?plain=1#L5122) | <code>gpui_component::progress::Progress</code> | 0 | 1 | 0 | 0 |
| [A359](public-api/PR40-MAPPING.md?plain=1#L5123) | <code>gpui_component::progress::ProgressCircle</code> | 0 | 1 | 0 | 0 |
| [A360](public-api/PR40-MAPPING.md?plain=1#L5124) | <code>gpui_component::questionnaire::Questionnaire</code> | 0 | 1 | 0 | 0 |
| [A361](public-api/PR40-MAPPING.md?plain=1#L5125) | <code>gpui_component::questionnaire::QuestionnaireActions</code> | 0 | 1 | 0 | 0 |
| [A362](public-api/PR40-MAPPING.md?plain=1#L5126) | <code>gpui_component::questionnaire::QuestionnaireChoice</code> | 0 | 1 | 0 | 0 |
| [A363](public-api/PR40-MAPPING.md?plain=1#L5127) | <code>gpui_component::questionnaire::QuestionnaireChoiceDescription</code> | 0 | 1 | 0 | 0 |
| [A364](public-api/PR40-MAPPING.md?plain=1#L5128) | <code>gpui_component::questionnaire::QuestionnaireChoices</code> | 0 | 1 | 0 | 0 |
| [A365](public-api/PR40-MAPPING.md?plain=1#L5129) | <code>gpui_component::questionnaire::QuestionnaireDescription</code> | 0 | 1 | 0 | 0 |
| [A366](public-api/PR40-MAPPING.md?plain=1#L5130) | <code>gpui_component::questionnaire::QuestionnaireError</code> | 0 | 1 | 0 | 0 |
| [A367](public-api/PR40-MAPPING.md?plain=1#L5131) | <code>gpui_component::questionnaire::QuestionnaireInput</code> | 0 | 1 | 0 | 0 |
| [A368](public-api/PR40-MAPPING.md?plain=1#L5132) | <code>gpui_component::questionnaire::QuestionnaireItem</code> | 0 | 1 | 0 | 0 |
| [A369](public-api/PR40-MAPPING.md?plain=1#L5133) | <code>gpui_component::questionnaire::QuestionnaireNext</code> | 0 | 1 | 0 | 0 |
| [A370](public-api/PR40-MAPPING.md?plain=1#L5134) | <code>gpui_component::questionnaire::QuestionnairePrevious</code> | 0 | 1 | 0 | 0 |
| [A371](public-api/PR40-MAPPING.md?plain=1#L5135) | <code>gpui_component::questionnaire::QuestionnaireProgress</code> | 0 | 1 | 0 | 0 |
| [A372](public-api/PR40-MAPPING.md?plain=1#L5136) | <code>gpui_component::questionnaire::QuestionnaireSkip</code> | 0 | 1 | 0 | 0 |
| [A373](public-api/PR40-MAPPING.md?plain=1#L5137) | <code>gpui_component::questionnaire::QuestionnaireSubmit</code> | 0 | 1 | 0 | 0 |
| [A374](public-api/PR40-MAPPING.md?plain=1#L5138) | <code>gpui_component::questionnaire::QuestionnaireTitle</code> | 0 | 1 | 0 | 0 |
| [A375](public-api/PR40-MAPPING.md?plain=1#L5139) | <code>gpui_component::radio::Radio</code> | 0 | 1 | 0 | 0 |
| [A376](public-api/PR40-MAPPING.md?plain=1#L5140) | <code>gpui_component::radio::RadioGroup</code> | 0 | 1 | 0 | 0 |
| [A377](public-api/PR40-MAPPING.md?plain=1#L5141) | <code>gpui_component::rating::Rating</code> | 0 | 1 | 0 | 0 |
| [A378](public-api/PR40-MAPPING.md?plain=1#L5142) | <code>gpui_component::scroll::Scrollable</code> | 0 | 1 | 0 | 0 |
| [A381](public-api/PR40-MAPPING.md?plain=1#L5145) | <code>gpui_component::searchable_list::SearchableListItemElement</code> | 0 | 2 | 0 | 0 |
| [A384](public-api/PR40-MAPPING.md?plain=1#L5148) | <code>gpui_component::separator::Separator</code> | 0 | 1 | 0 | 0 |
| [A386](public-api/PR40-MAPPING.md?plain=1#L5150) | <code>gpui_component::setting::SettingField</code> | 0 | 1 | 0 | 0 |
| [A387](public-api/PR40-MAPPING.md?plain=1#L5151) | <code>gpui_component::setting::SettingGroup</code> | 0 | 1 | 0 | 0 |
| [A391](public-api/PR40-MAPPING.md?plain=1#L5155) | <code>gpui_component::sheet::Sheet</code> | 0 | 1 | 0 | 0 |
| [A392](public-api/PR40-MAPPING.md?plain=1#L5156) | <code>gpui_component::shimmer::ShimmerText</code> | 0 | 1 | 0 | 0 |
| [A393](public-api/PR40-MAPPING.md?plain=1#L5157) | <code>gpui_component::sidebar::Sidebar</code> | 0 | 1 | 0 | 0 |
| [A394](public-api/PR40-MAPPING.md?plain=1#L5158) | <code>gpui_component::sidebar::SidebarFooter</code> | 0 | 1 | 0 | 0 |
| [A396](public-api/PR40-MAPPING.md?plain=1#L5160) | <code>gpui_component::sidebar::SidebarHeader</code> | 0 | 1 | 0 | 0 |
| [A397](public-api/PR40-MAPPING.md?plain=1#L5161) | <code>gpui_component::sidebar::SidebarMenu</code> | 0 | 1 | 0 | 0 |
| [A398](public-api/PR40-MAPPING.md?plain=1#L5162) | <code>gpui_component::sidebar::SidebarMenuItem</code> | 0 | 1 | 0 | 0 |
| [A399](public-api/PR40-MAPPING.md?plain=1#L5163) | <code>gpui_component::skeleton::Skeleton</code> | 0 | 1 | 0 | 0 |
| [A402](public-api/PR40-MAPPING.md?plain=1#L5166) | <code>gpui_component::speech::SpeechButton</code> | 0 | 1 | 0 | 0 |
| [A403](public-api/PR40-MAPPING.md?plain=1#L5167) | <code>gpui_component::speech::SpeechWaveform</code> | 0 | 1 | 0 | 0 |
| [A404](public-api/PR40-MAPPING.md?plain=1#L5168) | <code>gpui_component::status_bar::StatusBar</code> | 0 | 1 | 0 | 0 |
| [A405](public-api/PR40-MAPPING.md?plain=1#L5169) | <code>gpui_component::stepper::Stepper</code> | 0 | 1 | 0 | 0 |
| [A406](public-api/PR40-MAPPING.md?plain=1#L5170) | <code>gpui_component::stepper::StepperItem</code> | 0 | 1 | 0 | 0 |
| [A411](public-api/PR40-MAPPING.md?plain=1#L5175) | <code>gpui_component::table::Table</code> | 0 | 1 | 0 | 0 |
| [A412](public-api/PR40-MAPPING.md?plain=1#L5176) | <code>gpui_component::table::TableBody</code> | 0 | 1 | 0 | 0 |
| [A413](public-api/PR40-MAPPING.md?plain=1#L5177) | <code>gpui_component::table::TableCaption</code> | 0 | 1 | 0 | 0 |
| [A414](public-api/PR40-MAPPING.md?plain=1#L5178) | <code>gpui_component::table::TableCell</code> | 0 | 1 | 0 | 0 |
| [A415](public-api/PR40-MAPPING.md?plain=1#L5179) | <code>gpui_component::table::TableFooter</code> | 0 | 1 | 0 | 0 |
| [A416](public-api/PR40-MAPPING.md?plain=1#L5180) | <code>gpui_component::table::TableHead</code> | 0 | 1 | 0 | 0 |
| [A417](public-api/PR40-MAPPING.md?plain=1#L5181) | <code>gpui_component::table::TableHeader</code> | 0 | 1 | 0 | 0 |
| [A419](public-api/PR40-MAPPING.md?plain=1#L5183) | <code>gpui_component::tag::Tag</code> | 0 | 1 | 0 | 0 |
| [A421](public-api/PR40-MAPPING.md?plain=1#L5185) | <code>gpui_component::theme::ThemeColor</code> | 0 | 1 | 0 | 0 |
| [A422](public-api/PR40-MAPPING.md?plain=1#L5186) | <code>gpui_component::theme::ThemeConfigColors</code> | 0 | 1 | 0 | 0 |
| [A424](public-api/PR40-MAPPING.md?plain=1#L5188) | <code>gpui_component::theme::ThemeTokens</code> | 0 | 1 | 0 | 0 |
| [A425](public-api/PR40-MAPPING.md?plain=1#L5189) | <code>gpui_component::time_field::TimeField</code> | 0 | 1 | 0 | 0 |
| [A426](public-api/PR40-MAPPING.md?plain=1#L5190) | <code>gpui_component::toolbar::Toolbar</code> | 0 | 1 | 0 | 0 |
| [A427](public-api/PR40-MAPPING.md?plain=1#L5191) | <code>gpui_component::toolbar::ToolbarGroup</code> | 0 | 1 | 0 | 0 |
| [A428](public-api/PR40-MAPPING.md?plain=1#L5192) | <code>gpui_component::tooltip::Tooltip</code> | 0 | 1 | 0 | 0 |
| [A429](public-api/PR40-MAPPING.md?plain=1#L5193) | <code>gpui_component::tree::Tree</code> | 0 | 1 | 0 | 0 |
| **267** | **2,587 occurrences** | **1,880** | **227** | **240** | **240** |
