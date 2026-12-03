# Foundation known failures

The locked, offline macOS workspace check and Clippy pass on GPUI Fast 0.1.20 and GPUI Kit 0.12.0. The following failures remain active on the foundation branch. The ledger IDs identify who owns the next test or port. They do not establish a root cause.

## Workspace library tests

At R-LATEST-4 the seven workspace library groups reported 1,860 passed, 22 failed and 7 ignored. All 22 failures below previously passed on v0.6.0. Both native work-counter assertions passed.

| Failing test | Assertion location | First error | Ledger |
| --- | --- | --- | --- |
| `components::data::list::p2_list_semantics_tests::component_list_exposes_selectable_roles_and_selected_state` | `crates/rustui/src/components/data/list.rs:1070:17` | missing ListBox | L-0081 |
| `components::data::list::p2_list_semantics_tests::rustui_list_exposes_selection_and_nonselectable_semantics` | `crates/rustui/src/components/data/list.rs:1139:17` | missing ListBox | L-0081 |
| `components::data::tree::p2_disabled_keyboard_tests::disabled_base_tree_folders_ignore_keyboard_expansion_and_collapse` | `crates/rustui/src/components/data/tree.rs:1816:13` | disabled collapsed folder must stay closed after right | L-0088 |
| `components::data::tree::rendered_accessibility_tests::rendered_tree_projects_root_name_and_one_based_row_levels` | `crates/rustui/src/components/data/tree.rs:1552:52` | called Option::unwrap() on a None value | L-0066, L-0087 |
| `components::disabled_tests::combo_box::recovery` | `crates/rustui/src/components/disabled_tests.rs:530:18` | second popup option | L-0081 |
| `components::disabled_tests::navigation_split_item::accessibility` | `crates/rustui/src/components/disabled_tests.rs:938:21` | assertion left == right failed: NavigationSplitItem: disabled AX node: {"role":"TreeItem","label":"Target","selected":false} (actual Null, expected true) | L-0064 |
| `components::disabled_tests::picker::recovery` | `crates/rustui/src/components/disabled_tests.rs:530:18` | second popup option | L-0081 |
| `components::disabled_tests::property_choice::recovery` | `crates/rustui/src/components/disabled_tests.rs:530:18` | second popup option | L-0081 |
| `components::disabled_tests::sidebar_item::accessibility` | `crates/rustui/src/components/disabled_tests.rs:938:21` | assertion left == right failed: SidebarItem: disabled AX node: {"role":"TreeItem","label":"Target","selected":false} (actual Null, expected true) | L-0064 |
| `components::disabled_tests::tree_item::accessibility` | `crates/rustui/src/components/disabled_tests.rs:938:21` | assertion left == right failed: TreeItem: disabled AX node: {"role":"TreeItem","label":"Target","selected":false} (actual Null, expected true) | L-0085, L-0091 |
| `components::disabled_tests::tree_item::recovery` | `crates/rustui/src/components/disabled_tests.rs:947:13` | TreeItem: enabled control has no focusable element | L-0085, L-0091 |
| `components::input::color_picker::rendered_locale_tests::hsla_keyboard_controls_and_hex_commit_update_owner` | `crates/rustui/src/components/input/color_picker.rs:1567:13` | assertion failed: (owner.read(app).component().color.unwrap().h - 0.26).abs() < 0.0001 | L-0227 |
| `components::input::color_picker::rendered_locale_tests::open_picker_retains_color_and_mode_across_locale_switch` | `crates/rustui/src/components/input/color_picker.rs:1433:13` | assertion left == right failed (actual 1, expected 0) | L-0227 |
| `components::input::date_picker::tests::keyboard_selects_day_after_chrono_minimum` | `crates/rustui/src/components/input/date_picker.rs:579:32` | assertion left == right failed (actual Some(-262143-01-01), expected Some(-262143-01-02)) | L-0191 |
| `components::input::date_picker::tests::keyboard_selects_day_before_chrono_maximum` | `crates/rustui/src/components/input/date_picker.rs:579:32` | assertion left == right failed (actual Some(+262142-12-31), expected Some(+262142-12-30)) | L-0191 |
| `components::overlay::dialog::tests::native_dialog_text_field_updates_original_owner` | `crates/rustui/src/components/overlay/dialog.rs:681:13` | assertion left == right failed (actual "", expected "RustUI") | L-0097, L-0105, L-0115 |
| `components::overlay::drawer::tests::unfocused_components_modal_does_not_tab_to_background` | `crates/rustui/src/components/overlay/drawer_tests.rs:234:21` | focus escaped the modal | L-0097, L-0105, L-0115 |
| `overlay_focus_recovery_tests::dialog_restores_first_child_when_focused_child_was_removed` | `crates/rustui/src/components/overlay/focus_recovery_tests.rs:218:9` | assertion failed: modal_root.contains(&first, window) | L-0097, L-0105, L-0115 |
| `overlay_focus_recovery_tests::dialog_restores_last_focused_child_after_reactivation` | `crates/rustui/src/components/overlay/focus_recovery_tests.rs:218:9` | assertion failed: modal_root.contains(&first, window) | L-0097, L-0105, L-0115 |
| `overlay_focus_recovery_tests::modal_owner_removal_releases_focus_guard` | `crates/rustui/src/components/overlay/focus_recovery_tests.rs:218:9` | assertion failed: modal_root.contains(&first, window) | L-0097, L-0105, L-0115 |
| `runtime::window::tests::initial_traversal_is_scoped_to_its_root_window` | `crates/rustui/src/runtime/window.rs:936:42` | assertion failed: window.focused(app).is_none() | L-0229 |
| `story_smoke_tests::f0_list_keyed_grid_and_editor_resize_with_the_window` | `apps/rustui-playground/src/story_smoke_tests.rs:504:36` | missing List/Some("RustUI List") viewport | L-0081 |

## Owner decisions

- **L-0191, extreme calendar years.** The owner deferred interactive navigation beyond jiff’s civil range. Both chrono extremes survive rendering and attempted write-back exactly. The two keyboard tests above still require moving one day inward from each limit. Inside the civil range, the public chrono binding round-trips without a time-zone conversion.
- **L-0097, L-0115, initial modal focus.** Kit 0.12.0 schedules focus on an eligible child at first paint in `gpui-component/src/root.rs`, in `WindowState::schedule_initial_focus`. The tagged fixtures also exercise tabbing from the container. The child-versus-container default needs owner review. Containment, text delivery and restoration each retain their own assertions.

## Mandatory R-LATEST-3 release-source acceptance

**Current status.** All six cases below pass on Fast 0.1.20 and at the v0.6.0 tag. The table preserves their earlier failure messages. The latest optional motion build also compiles. Performance acceptance remains open.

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
