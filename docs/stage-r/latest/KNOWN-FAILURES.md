# R-LATEST-1 known failures

The locked, offline macOS workspace check and Clippy pass on GPUI Fast 0.1.20 and GPUI Kit 0.12.0. The following failures remain active on the foundation branch. The ledger IDs identify who owns the next test or port. They do not establish a root cause.

## Workspace library tests

The seven library targets reported 1,856 passed, 26 failed and 7 ignored. All 26 failing cases passed on v0.6.0, including the two extreme-year keyboard tests run against the tagged sources. The separate native work-counter assertion passed.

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
| `components::disabled_tests::tab_item::recovery` | `crates/rustui/src/components/disabled_tests.rs:971:13` | TabItem: disabling focused target did not immediately focus next element | L-0228 |
| `components::disabled_tests::tree_item::accessibility` | `crates/rustui/src/components/disabled_tests.rs:938:21` | assertion left == right failed: TreeItem: disabled AX node: {"role":"TreeItem","label":"Target","selected":false} (actual Null, expected true) | L-0085, L-0091 |
| `components::disabled_tests::tree_item::recovery` | `crates/rustui/src/components/disabled_tests.rs:947:13` | TreeItem: enabled control has no focusable element | L-0085, L-0091 |
| `components::input::color_picker::rendered_locale_tests::hsla_keyboard_controls_and_hex_commit_update_owner` | `crates/rustui/src/components/input/color_picker.rs:1567:13` | assertion failed: (owner.read(app).component().color.unwrap().h - 0.26).abs() < 0.0001 | L-0227 |
| `components::input::color_picker::rendered_locale_tests::open_picker_retains_color_and_mode_across_locale_switch` | `crates/rustui/src/components/input/color_picker.rs:1433:13` | assertion left == right failed (actual 1, expected 0) | L-0227 |
| `components::input::date_picker::tests::keyboard_selects_day_after_chrono_minimum` | `crates/rustui/src/components/input/date_picker.rs:579:32` | assertion left == right failed (actual Some(-262143-01-01), expected Some(-262143-01-02)) | L-0191 |
| `components::input::date_picker::tests::keyboard_selects_day_before_chrono_maximum` | `crates/rustui/src/components/input/date_picker.rs:579:32` | assertion left == right failed (actual Some(+262142-12-31), expected Some(+262142-12-30)) | L-0191 |
| `components::navigation::tab_view::tests::implicit_tabs_preserve_keyboard_focus_when_items_change` | `crates/rustui/src/components/navigation/tab_view.rs:716:32` | assertion left == right failed (actual "first", expected "second") | L-0228 |
| `components::navigation::tab_view::tests::native_keyboard_skips_disabled_tabs_and_commits_only_on_activation` | `crates/rustui/src/components/navigation/tab_view.rs:798:13` | assertion left == right failed (actual "first", expected "third") | L-0228 |
| `components::overlay::dialog::tests::native_dialog_text_field_updates_original_owner` | `crates/rustui/src/components/overlay/dialog.rs:681:13` | assertion left == right failed (actual "", expected "RustUI") | L-0097, L-0105, L-0115 |
| `components::overlay::drawer::tests::unfocused_components_modal_does_not_tab_to_background` | `crates/rustui/src/components/overlay/drawer_tests.rs:234:21` | focus escaped the modal | L-0097, L-0105, L-0115 |
| `overlay_focus_recovery_tests::dialog_restores_first_child_when_focused_child_was_removed` | `crates/rustui/src/components/overlay/focus_recovery_tests.rs:218:9` | assertion failed: modal_root.contains(&first, window) | L-0097, L-0105, L-0115 |
| `overlay_focus_recovery_tests::dialog_restores_last_focused_child_after_reactivation` | `crates/rustui/src/components/overlay/focus_recovery_tests.rs:218:9` | assertion failed: modal_root.contains(&first, window) | L-0097, L-0105, L-0115 |
| `overlay_focus_recovery_tests::modal_owner_removal_releases_focus_guard` | `crates/rustui/src/components/overlay/focus_recovery_tests.rs:218:9` | assertion failed: modal_root.contains(&first, window) | L-0097, L-0105, L-0115 |
| `runtime::window::tests::initial_traversal_is_scoped_to_its_root_window` | `crates/rustui/src/runtime/window.rs:936:42` | assertion failed: window.focused(app).is_none() | L-0229 |
| `story_smoke_tests::f0_list_keyed_grid_and_editor_resize_with_the_window` | `apps/rustui-playground/src/story_smoke_tests.rs:504:36` | missing List/Some("RustUI List") viewport | L-0081 |
| `story_smoke_tests::f0_tab_switch_keeps_rows_and_editor_text_and_caret` | `apps/rustui-playground/src/story_smoke_tests.rs:260:5` | editor text/caret was not retained | L-0168, L-0196 |

## Owner decisions

- **L-0191, extreme calendar years.** The owner deferred interactive navigation beyond jiff’s civil range. Both chrono extremes survive rendering and attempted write-back exactly. The two keyboard tests above still require moving one day inward from each limit. Inside the civil range, the public chrono binding round-trips without a time-zone conversion.
- **L-0097, L-0115, initial modal focus.** Kit 0.12.0 schedules focus on an eligible child at first paint in `gpui-component/src/root.rs`, in `WindowState::schedule_initial_focus`. The tagged fixtures also exercise tabbing from the container. The child-versus-container default needs owner review. Containment, text delivery and restoration each retain their own assertions.

## Release-source tests

The native preflight accepted the latest package imports, the offline external consumer and all 1,000 vendor origins. The release-source command passed notice freshness, 17 native behaviour checks and both inspector tests. The following six Python checks fail before the release can pass. R-LATEST-3 must prove the ordinary-source equivalents and keep the ordering and admission assertions.

| Failing test | First error | Ledger |
| --- | --- | --- |
| `test_g5_candidate.CandidateStateTests.test_exact_pool_and_scope_tests_and_default_off` | FileNotFoundError: [Errno 2] No such file or directory: 'crates/rustui-gpui-fast-apple/src/fast/immediate_present.rs' | L-0138 |
| `test_g5_draw_first.DrawFirstTests.test_candidate_surface_coalescing_state` | FileNotFoundError: [Errno 2] No such file or directory: 'crates/rustui-gpui-fast/src/fast/change_present.rs' | L-0118, L-0144 |
| `test_g5_draw_first.DrawFirstTests.test_cpu_admission_precedes_all_runtime_scene_builds` | FileNotFoundError: [Errno 2] No such file or directory: 'crates/rustui-gpui-fast/src/fast/immediate_present.rs' | L-0126, L-0138 |
| `test_g5_draw_first.DrawFirstTests.test_draw_first_is_queued_after_local_edit_before_legacy_effects` | ValueError: substring not found for window.fast_draw_after_edit(cx) before cx.emit(InputEvent::Change) | L-0126, L-0155 |
| `test_g5_frame_sources.FrameSourceTests.test_runtime_selection_and_generation_safe_handoff` | FileNotFoundError: [Errno 2] No such file or directory: 'crates/rustui-gpui-fast-macos/src/fast/frame_pacing.rs' | L-0127 |
| `test_g5_present_order_safety.PresentOrderSafetyTests.test_order_source_drain_dirty_retry_and_legacy_capacity` | FileNotFoundError: [Errno 2] No such file or directory: 'crates/rustui-gpui-fast/src/fast/present_order.rs' | L-0146 |

## Deterministic Lab work budgets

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

The complete native check exits 101. Its library and focused scene tests total 1,857 passed, 26 failed and 7 ignored. The isolated Lab adds nine normal workload evaluations (5 passed, 4 failed) and nine extra-operation controls (8 rejected, 1 failed before comparison). Counting each distinct failing library test, normal workload and release-source check once gives 36 open cases. The idle control shares the idle workload’s assertion.
