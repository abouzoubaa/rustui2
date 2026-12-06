# Previously unselected Kit Base library tests

The production workspace consumed Kit as a dependency. Its package library test harness did not compile. This inventory lists the 1,891 pre-existing libtest IDs from that harness on macOS with Fast and test support. Some source modules also run under separate RustUI integration targets. The two R-FIX-1f regressions cover native selection paint and AccessKit range geometry. The list records discovery independently of pass/fail results.

<details><summary>a11y_disabled (2)</summary>

```text
a11y_disabled::tests::a_disabled_control_marks_its_node_disabled
a11y_disabled::tests::the_test_support_snapshot_sees_the_flag
```

</details>

<details><summary>accordion (4)</summary>

```text
accordion::tests::a_disabled_trigger_marks_its_node_disabled
accordion::tests::header_and_panel_project_structural_roles
accordion::tests::pointer_requests_next_controlled_state_and_respects_disabled
accordion::tests::trigger_projects_expanded_accessibility_state
```

</details>

<details><summary>actions (1)</summary>

```text
actions::tests::confirm_keeps_its_secondary_payload
```

</details>

<details><summary>alert_dialog (2)</summary>

```text
alert_dialog::tests::backdrop_is_not_closable_by_default
alert_dialog::tests::host_style_positions_the_popup
```

</details>

<details><summary>animation (4)</summary>

```text
animation::tests::cubic_bezier_is_monotonic_and_clamped
animation::tests::cubic_bezier_matches_engine_published_values
animation::tests::cubic_bezier_matches_the_css_definition
animation::tests::cubic_bezier_with_thirds_x_maps_time_identically
```

</details>

<details><summary>auto_scroll (2)</summary>

```text
auto_scroll::tests::delta_uses_dead_zone_and_symmetric_edge_ramps
auto_scroll::tests::stop_clears_delta_and_drag_position
```

</details>

<details><summary>avatar (2)</summary>

```text
avatar::tests::fallback_renders_without_an_image
avatar::tests::image_slot_takes_precedence_over_fallback
```

</details>

<details><summary>button (11)</summary>

```text
button::tests::accessibility_role_label_and_disabled_action_surface
button::tests::disabled_button_ignores_hover_and_active_styles
button::tests::disabled_button_is_inert_and_blocks_parent_activation
button::tests::disabled_style_applies_only_while_disabled_and_then_wins
button::tests::disabling_focused_button_preserves_bidirectional_traversal
button::tests::enter_and_space_use_one_native_keyboard_click_each
button::tests::fixed_height_button_centers_ordinary_child_geometry
button::tests::is_disabled_reports_the_disabled_state
button::tests::pointer_activation_fires_once
button::tests::selected_disabled_and_instance_styles_follow_the_shared_priority
button::tests::state_styling_methods_are_available_to_applications
```

</details>

<details><summary>calendar (11)</summary>

```text
calendar::tests::activation_emits_only_for_complete_enabled_values
calendar::tests::calendar_items_expose_names_in_every_view
calendar::tests::calendar_keyboard_moves_pages_and_selects
calendar::tests::day_month_and_year_views_have_complete_transitions
calendar::tests::disabled_date_is_rejected
calendar::tests::month_navigation_crosses_year
calendar::tests::picker_views_use_stable_grid_layouts
calendar::tests::range_selection_restarts_and_completes
calendar::tests::six_week_month_is_not_truncated
calendar::tests::today_follows_the_system_clock
calendar::tests::year_page_navigation_respects_both_bounds
```

</details>

<details><summary>checkbox (8)</summary>

```text
checkbox::tests::accessibility_exposes_role_label_and_all_toggle_states
checkbox::tests::controlled_state_and_styling_are_application_owned
checkbox::tests::disabled_checkbox_is_inert_and_allows_pointer_events_to_bubble
checkbox::tests::enter_and_space_each_emit_once
checkbox::tests::indeterminate_activation_becomes_checked
checkbox::tests::indicator_projects_state_styles_over_the_instance_layer
checkbox::tests::pointer_activation_emits_the_next_state_once
checkbox::tests::semantic_root_styles_follow_checkbox_priority
```

</details>

<details><summary>collapsible (1)</summary>

```text
collapsible::tests::content_is_only_rendered_while_open
```

</details>

<details><summary>color_picker (11)</summary>

```text
color_picker::tests::committing_hex_updates_the_value_and_closes
color_picker::tests::confirm_toggles_and_cancel_dismisses
color_picker::tests::default_value_reaches_the_hex_field_and_sliders
color_picker::tests::first_hex_edit_after_set_value_previews
color_picker::tests::formats_alpha_only_when_translucent
color_picker::tests::invalid_hex_leaves_preview_and_value_alone
color_picker::tests::open_and_active_panel_are_controlled
color_picker::tests::palette_selection_closes_but_a_slider_update_stays_open
color_picker::tests::parses_every_supported_hex_width
color_picker::tests::preview_does_not_change_the_committed_value
color_picker::tests::rejects_malformed_hex
```

</details>

<details><summary>combobox (2)</summary>

```text
combobox::tests::enter_confirms_without_dismissing_while_open
combobox::tests::escape_dismisses_then_closes_and_restores_trigger_focus
```

</details>

<details><summary>component_traits (2)</summary>

```text
component_traits::tests::focus_ring_api_carries_state_without_visuals
component_traits::tests::open_falls_back_to_selected_unless_overridden
```

</details>

<details><summary>dialog (7)</summary>

```text
dialog::tests::a_dialog_takes_an_accessible_name
dialog::tests::close_trigger_activates_once_and_respects_cancel_veto
dialog::tests::close_trigger_supplies_accessible_button
dialog::tests::pressing_the_popup_does_not_dismiss
dialog::tests::the_backdrop_fills_the_host
dialog::tests::the_popup_is_centered_by_default
dialog::tests::trigger_opens_shared_handle_and_reports_reason
```

</details>

<details><summary>dock (155)</summary>

```text
dock::active::tests::a_removed_panel_is_forgotten_rather_than_told_false
dock::active::tests::last_notified_reads_a_panels_state_for_handoff_to_another_tracker
dock::active::tests::no_panel_displayed_deactivates_the_previous_one
dock::active::tests::reselecting_the_displayed_panel_is_silent
dock::active::tests::seeding_a_moved_panel_prevents_a_spurious_reactivation
dock::active::tests::switching_reports_the_old_panel_false_then_the_new_panel_true
dock::active::tests::the_first_reconcile_announces_the_displayed_panel_only
dock::dock_area::tests::a_dock_carries_its_own_tree_and_survives_a_round_trip
dock::dock_area::tests::a_dumped_live_layout_has_no_zero_sizes
dock::dock_area::tests::a_dumped_split_writes_the_sizes_it_is_actually_drawn_at
dock::dock_area::tests::a_group_that_refuses_to_zoom_leaves_the_area_unzoomed
dock::dock_area::tests::a_groups_close_intent_reaches_the_tree
dock::dock_area::tests::a_layout_installs_and_dumps_back_to_the_same_state
dock::dock_area::tests::a_loaded_layout_round_trips_through_dump
dock::dock_area::tests::a_locked_area_seals_its_groups
dock::dock_area::tests::a_move_of_an_unowned_panel_is_ignored
dock::dock_area::tests::a_move_onto_an_unusable_target_leaves_no_stranded_panel
dock::dock_area::tests::a_moved_panel_is_not_told_it_was_removed
dock::dock_area::tests::a_panel_dropped_across_the_axis_still_takes_half
dock::dock_area::tests::a_panel_dropped_beside_a_dock_takes_half
dock::dock_area::tests::a_panel_dropped_beside_another_takes_half_the_split
dock::dock_area::tests::a_panel_dropped_into_a_populated_split_takes_an_even_share
dock::dock_area::tests::a_panel_moved_between_regions_keeps_its_active_state
dock::dock_area::tests::a_panel_moves_between_the_center_and_a_dock
dock::dock_area::tests::a_zoomed_group_is_drawn_whole_rather_than_as_its_bare_panel
dock::dock_area::tests::active_index_restore_notifies_that_panel_only
dock::dock_area::tests::add_panel_view_registers_the_handle_it_was_given
dock::dock_area::tests::an_all_hidden_container_reports_itself_invisible
dock::dock_area::tests::an_explicit_slot_size_survives_the_first_layout_pass
dock::dock_area::tests::an_unbuildable_panel_becomes_the_skins_placeholder
dock::dock_area::tests::an_unconstrained_slot_leaves_every_size_alone
dock::dock_area::tests::an_unregistered_panel_survives_a_load_and_save_round_trip
dock::dock_area::tests::an_unusable_container_or_total_leaves_every_size_alone
dock::dock_area::tests::background_add_is_silent_but_first_panel_is_not
dock::dock_area::tests::center_holding_a_tab_group_is_not_empty
dock::dock_area::tests::center_holding_only_hidden_panels_is_empty
dock::dock_area::tests::center_is_empty_again_once_every_panel_is_removed
dock::dock_area::tests::center_is_not_empty_after_adding_to_a_tab_group
dock::dock_area::tests::clearing_the_zoom_from_outside_puts_the_groups_own_flag_back
dock::dock_area::tests::closing_a_zoomed_panel_clears_the_zoom
dock::dock_area::tests::collapse_and_expand_notify_active_panel
dock::dock_area::tests::dock_size_change_emits_one_layout_event
dock::dock_area::tests::drag_active_panel_to_background_slot_deactivates_it
dock::dock_area::tests::drag_active_panel_to_other_group_stays_silent_for_it
dock::dock_area::tests::empty_center_round_trips_as_a_stack
dock::dock_area::tests::fresh_center_is_empty
dock::dock_area::tests::inserting_at_active_ix_swaps_notifications
dock::dock_area::tests::moving_a_panel_reuses_its_entity
dock::dock_area::tests::multi_tab_construction_notifies_only_displayed_panel
dock::dock_area::tests::reconciling_an_unchanged_tree_creates_no_entities
dock::dock_area::tests::removing_a_non_tail_child_shifts_the_split_sizes_with_it
dock::dock_area::tests::removing_a_panel_does_tell_it_it_was_removed
dock::dock_area::tests::removing_before_active_keeps_displayed_panel
dock::dock_area::tests::replacing_the_center_tells_the_panels_that_left
dock::dock_area::tests::reselecting_active_tab_stays_silent
dock::dock_area::tests::select_panel_displays_that_tab_where_it_sits
dock::dock_area::tests::select_panel_is_silent_for_the_displayed_or_an_unknown_panel
dock::dock_area::tests::set_split_sizes_restores_a_share_and_reports_it
dock::dock_area::tests::single_panel_group_receives_initial_active
dock::dock_area::tests::slot_sizes_are_re_expressed_as_shares_of_the_container
dock::dock_area::tests::switching_a_tab_keeps_a_restored_split_at_its_rescaled_share
dock::dock_area::tests::switching_a_tab_leaves_an_untouched_split_where_it_was_drawn
dock::dock_area::tests::switching_tabs_sends_false_then_true
dock::dock_area::tests::the_shipped_fixture_survives_a_load_dump_load_round_trip
dock::dock_placement::dock_tests::a_bottom_dock_measures_from_the_area_bottom
dock::dock_placement::dock_tests::a_dock_never_clamps_below_the_minimum
dock::dock_placement::dock_tests::a_dock_never_shrinks_below_the_minimum
dock::dock_placement::dock_tests::a_left_dock_cannot_squeeze_past_the_right_dock
dock::dock_placement::dock_tests::a_right_dock_measures_from_the_area_right_edge
dock::dock_placement::dock_tests::dock_state_defaults_to_open_and_collapsible
dock::dock_placement::dock_tests::the_center_placement_is_answered_rather_than_panicking
dock::drag::tests::drop_placeholder_bounds_cover_each_target_placement
dock::drag::tests::split_placement_boundaries_fall_into_the_centre
dock::drag::tests::split_placement_follows_the_cursor_zone
dock::drag::tests::split_placement_prefers_horizontal_in_the_corners
dock::layout::builder::tests::a_bare_tab_group_is_wrapped_for_a_split_root
dock::layout::builder::tests::a_described_split_lowers_to_a_split_of_tab_groups
dock::layout::builder::tests::an_active_index_selects_the_displayed_tab
dock::layout::builder::tests::split_with_sizes_adds_each_child_once
dock::layout::edit::tests::a_background_insert_leaves_the_active_panel_alone
dock::layout::edit::tests::a_no_op_edit_reports_no_change
dock::layout::edit::tests::every_edit_leaves_the_tree_normalized
dock::layout::edit::tests::inserting_into_a_tab_group_appends_and_can_activate
dock::layout::edit::tests::moving_a_panel_between_groups_preserves_its_identity
dock::layout::edit::tests::removing_the_last_panel_collapses_the_group_and_reports_it
dock::layout::edit::tests::set_sizes_ignores_a_mismatched_length_vector
dock::layout::edit::tests::set_sizes_replaces_a_matching_length_vector
dock::layout::edit::tests::splitting_across_the_parent_axis_nests_a_new_split
dock::layout::edit::tests::splitting_creates_a_sibling_group_on_the_requested_side
dock::layout::edit::tests::splitting_left_puts_the_new_group_first
dock::layout::edit::tests::splitting_top_across_the_parent_axis_puts_the_new_group_first
dock::layout::edit::tests::the_split_target_keeps_its_node_id_so_its_entity_survives
dock::layout::normalize::tests::a_collapsing_split_hands_its_slot_size_to_the_child
dock::layout::normalize::tests::a_same_axis_splice_with_one_unknown_inner_size_passes_them_through
dock::layout::normalize::tests::a_single_child_split_is_replaced_by_its_child_keeping_the_child_id
dock::layout::normalize::tests::a_split_root_survives_being_emptied
dock::layout::normalize::tests::active_index_is_clamped_to_the_panel_count
dock::layout::normalize::tests::empty_tab_groups_are_dropped
dock::layout::normalize::tests::normalize_converges_within_two_passes_on_an_adversarial_tree
dock::layout::normalize::tests::normalize_is_idempotent
dock::layout::normalize::tests::removing_a_middle_container_leaves_its_siblings_untouched
dock::layout::normalize::tests::same_axis_nesting_is_spliced_into_the_parent
dock::layout::normalize::tests::same_axis_splice_scales_inner_sizes_to_fill_the_outer_slot
dock::layout::tree::tests::a_fresh_split_root_tree_has_no_panels
dock::layout::tree::tests::node_ids_are_unique_and_resolvable
dock::panel::tests::a_panel_entity_answers_through_the_object_safe_view
dock::panel::tests::the_default_dump_records_only_the_panel_name
dock::state::tests::optional_docks_are_omitted_not_nulled
dock::state::tests::side_docks_mirror_in_rtl
dock::state::tests::the_serde_tags_are_frozen
dock::state::tests::the_shipped_fixture_still_deserializes
dock::state_convert::tests::a_bare_panel_leaf_is_wrapped_in_a_tab_group
dock::state_convert::tests::a_bare_tab_panel_root_is_not_wrapped_under_root_kind_any
dock::state_convert::tests::a_split_root_is_forced_even_when_the_state_is_a_tab_group
dock::state_convert::tests::a_split_serializes_as_a_stack_panel
dock::state_convert::tests::a_tab_panel_carrying_panel_info_is_read_as_an_empty_group
dock::state_convert::tests::a_tree_survives_a_round_trip_exactly
dock::state_convert::tests::a_zero_size_slot_round_trips_through_the_none_sentinel
dock::state_convert::tests::an_empty_center_still_serializes_as_a_stack_panel
dock::state_convert::tests::an_empty_stack_panel_saved_inside_a_tab_group_is_dropped
dock::state_convert::tests::an_empty_tab_group_serializes_as_tabs_not_as_a_panel
dock::state_convert::tests::an_unregistered_panel_keeps_its_payload_through_a_round_trip
dock::state_convert::tests::an_unresolved_slot_size_serializes_as_the_zero_sentinel
dock::state_convert::tests::canonicalization_reaches_a_fixpoint_in_one_pass
dock::state_convert::tests::nested_same_axis_splits_are_flattened_and_single_child_splits_collapse
dock::state_convert::tests::nested_tab_groups_are_flattened
dock::state_convert::tests::the_legacy_empty_stack_panel_is_read_as_an_empty_split
dock::state_convert::tests::the_legacy_empty_tab_group_is_rewritten_into_the_tabs_form
dock::tab_group::tests::a_drag_over_a_locked_group_resolves_nothing
dock::tab_group::tests::a_group_announces_its_first_panel_active
dock::tab_group::tests::a_group_the_container_sealed_shut_refuses_to_close
dock::tab_group::tests::a_hidden_displayed_panel_is_still_the_active_one
dock::tab_group::tests::a_host_drag_reports_the_group_and_the_edge_it_resolved
dock::tab_group::tests::a_hovering_split_turns_a_drop_into_a_split
dock::tab_group::tests::a_locked_group_can_be_neither_dragged_nor_dropped_into
dock::tab_group::tests::a_lone_panel_cannot_split_out_of_its_own_group
dock::tab_group::tests::a_panel_dropped_from_the_group_is_never_told_it_went_inactive
dock::tab_group::tests::a_panel_from_another_group_lands_as_one_move
dock::tab_group::tests::a_tab_slot_overrides_the_hovering_split
dock::tab_group::tests::a_zoomed_group_takes_no_drops
dock::tab_group::tests::an_empty_group_asks_the_renderer_for_its_empty_state
dock::tab_group::tests::closing_asks_the_container_rather_than_editing_the_group
dock::tab_group::tests::collapsing_deactivates_the_displayed_panel_and_expanding_restores_it
dock::tab_group::tests::dropping_a_panel_back_onto_its_own_group_is_ignored
dock::tab_group::tests::dropping_on_the_content_frame_reports_the_move
dock::tab_group::tests::selecting_a_tab_that_is_not_there_changes_nothing
dock::tab_group::tests::selecting_another_tab_deactivates_then_activates
dock::tab_group::tests::the_content_frame_is_what_a_drag_is_measured_against
dock::tab_group::tests::the_context_snapshots_the_group_state
dock::tab_group::tests::the_indicator_is_withheld_when_no_drag_is_in_flight
dock::tab_group::tests::the_only_groups_last_panel_is_not_closable
dock::tab_group::tests::the_only_groups_last_visible_panel_cannot_be_dragged_out
dock::tab_group::tests::the_placeholder_replays_only_when_the_target_moves
dock::tab_group::tests::the_renderer_composes_frame_then_tab_bar_then_content
dock::tab_group::tests::zooming_toggles_and_tells_the_displayed_panel
```

</details>

<details><summary>focus_trap (1)</summary>

```text
focus_trap::tests::trap_exports_inner_semantics_through_the_outer_native_hooks
```

</details>

<details><summary>global_state (5)</summary>

```text
global_state::tests::a_dropped_registration_closes_the_deferred_context
global_state::tests::initialization_is_idempotent_and_suppression_can_be_reset
global_state::tests::table_cell::a_drag_from_a_cell_is_clamped_to_it
global_state::tests::table_cell::a_drag_from_a_cell_selects_nothing_outside_it
global_state::tests::table_cell::a_drag_outside_a_cell_is_unchanged
```

</details>

<details><summary>grid_layout (27)</summary>

```text
grid_layout::grid_layout::tests::a_reflowed_grid_shows_a_copy_and_edits_nothing
grid_layout::grid_layout::tests::arrow_keys_move_the_clicked_item_and_tab_leaves_the_grid
grid_layout::grid_layout::tests::dragging_an_item_moves_it_and_commits_on_release
grid_layout::grid_layout::tests::dragging_the_corner_resizes_an_item
grid_layout::grid_layout::tests::escape_cancels_a_drag
grid_layout::grid_layout::tests::selecting_an_item_is_announced_once_per_change
grid_layout::grid_layout::tests::test_grid_layout_builder
grid_layout::layout::tests::a_move_is_clamped_to_the_columns
grid_layout::layout::tests::compaction_flows_around_locked_items
grid_layout::layout::tests::grid_area_json_is_a_stable_format
grid_layout::layout::tests::horizontal_compaction_floats_items_leading
grid_layout::layout::tests::locked_items_neither_move_nor_get_pushed
grid_layout::layout::tests::moves_and_resizes_never_leave_overlaps
grid_layout::layout::tests::moving_onto_an_item_pushes_it_down
grid_layout::layout::tests::moving_up_onto_an_item_swaps_places
grid_layout::layout::tests::normalize_applies_changed_size_limits
grid_layout::layout::tests::normalize_fits_items_to_the_columns_and_removes_overlaps
grid_layout::layout::tests::prevent_collision_refuses_overlapping_moves
grid_layout::layout::tests::reflowing_stacks_a_copy_in_reading_order
grid_layout::layout::tests::resize_respects_limits_and_pushes_neighbours
grid_layout::layout::tests::resize_stops_at_locked_items
grid_layout::layout::tests::test_grid_area_builder
grid_layout::layout::tests::vertical_compaction_floats_items_up
grid_layout::state::tests::keyboard_commands_act_on_the_selected_item
grid_layout::state::tests::metrics_share_the_width_between_columns_and_gaps
grid_layout::state::tests::programmatic_changes_emit_the_new_layout
grid_layout::state::tests::test_grid_layout_state_builder
```

</details>

<details><summary>history (10)</summary>

```text
history::tests::clear_removes_back_and_forward_entries
history::tests::lowering_max_entries_truncates_populated_entries_and_caps_forward_restores
history::tests::max_entries_evicts_the_oldest_entry
history::tests::navigation_moves_between_entries_without_backing_past_the_root
history::tests::pushing_after_back_truncates_the_forward_branch
history::tests::remove_current_preserves_forward_entries
history::tests::repeated_entries_preserve_every_navigation_step
history::tests::replace_current_updates_in_place_and_pushes_when_empty
history::tests::retain_filters_back_and_forward_entries_without_reordering
history::tests::zero_max_entries_retains_nothing
```

</details>

<details><summary>hover_card (3)</summary>

```text
hover_card::tests::public_hover_card_owns_delayed_open_and_close
hover_card::tests::public_hover_card_reports_each_open_change
hover_card::tests::tap_card_ignores_hover_and_toggles_and_dismisses
```

</details>

<details><summary>index_path (3)</summary>

```text
index_path::tests::test_display
index_path::tests::test_index_path
index_path::tests::test_into_element_id
```

</details>

<details><summary>input (545)</summary>

```text
input::a11y_text::tests::a_large_document_is_navigable_from_start_to_end
input::a11y_text::tests::a_long_line_continues_over_runs
input::a11y_text::tests::a_selection_across_lines_maps_both_ends
input::a11y_text::tests::a_single_line_is_one_run
input::a11y_text::tests::a_trailing_break_gets_an_empty_last_line
input::a11y_text::tests::an_empty_text_has_a_run_for_the_caret
input::a11y_text::tests::bounded_excerpt_preserves_unicode_and_clips_reversed_selection
input::a11y_text::tests::characters_are_grapheme_clusters
input::a11y_text::tests::each_line_is_a_run_keeping_its_break
input::a11y_text::tests::text_without_a_selection_has_no_caret
input::base::tests::frame_accepts_application_owned_content_and_style
input::base::tests::semantic_state_styles_override_the_normal_style
input::blink_cursor::tests::blurring_a_paused_cursor_leaves_the_next_focus_blinking
input::blink_cursor::tests::changing_the_interval_restarts_the_visible_phase_and_cancels_old_blinks
input::blink_cursor::tests::idle_timeout_includes_the_typing_pause
input::blink_cursor::tests::idle_timeout_stops_between_blinks_and_activity_restarts_it
input::blink_cursor::tests::initialization_preserves_an_application_policy
input::blink_cursor::tests::pausing_a_cursor_that_is_not_blinking_does_not_start_it
input::blink_cursor::tests::policy_changes_preserve_the_remaining_typing_pause
input::blink_cursor::tests::policy_changes_resume_idle_cursors_without_resetting_activity
input::blink_cursor::tests::repeated_pauses_keep_cursor_visible_until_idle
input::blink_cursor::tests::shortening_the_timeout_stops_a_hidden_cursor_immediately
input::blink_cursor::tests::starting_a_blinking_cursor_keeps_it_visible
input::blink_cursor::tests::steady_and_zero_durations_never_schedule_blinks
input::blink_cursor::tests::steady_policy_cancels_the_typing_pause
input::blink_cursor::tests::stopping_a_blinking_cursor_ends_the_blink_loop
input::blink_cursor::tests::stopping_a_paused_cursor_ends_the_blink_loop
input::blink_cursor::tests::test_cursor_blink_builder
input::blink_cursor::tests::unchanged_policy_preserves_the_phase_and_idle_deadline
input::blink_cursor::tests::unfocused_cursors_ignore_policy_changes
input::blink_cursor::tests::unrelated_theme_changes_preserve_the_blink_phase_and_idle_deadline
input::cursor::tests::merging_preserves_the_active_selection_direction
input::cursor::tests::selection_keeps_its_public_range_api
input::cursor::tests::test_cursor_offset_reversed
input::cursor::tests::test_line_column_from_to
input::cursor::tests::test_place_at
input::cursor::tests::test_selections_active_mut
input::cursor::tests::test_selections_merge_overlapping
input::cursor::tests::test_selections_never_empty
input::decorations::tests::collections_are_independent_and_ranges_are_clipped
input::decorations::tests::decoration_ranges_follow_text_edits
input::decorations::tests::geometric_collections_share_utf8_normalization_and_edit_affinity
input::decorations::tests::gutter_collections_keep_empty_ranges_as_line_boundaries
input::decorations::tests::gutter_queries_find_boundaries_inside_the_span
input::decorations::tests::gutter_query_keeps_index_order_after_inserting_at_mixed_ranges
input::decorations::tests::input_decorations_follow_edits_and_render
input::decorations::tests::interval_index_culls_large_collections_even_with_a_spanning_range
input::decorations::tests::interval_index_matches_linear_reference_for_overlaps_and_mutations
input::decorations::tests::textarea_decorations_follow_edits_and_render
input::decorations::tests::visible_query_preserves_layers_and_skips_folded_spans
input::diagnostics::tests::test_diagnostic
input::display_map::fold_map::tests::hidden_runs_match_the_dense_projection
input::display_map::fold_map::tests::merged_candidate_replaces_the_old_one_on_its_start_line
input::display_map::spacer_map::tests::a_line_with_spacers_on_both_sides_counts_both
input::display_map::spacer_map::tests::spacer_runs_match_the_dense_projection
input::display_map::spacer_map::tests::the_rows_below_a_line_come_before_the_rows_above_the_next
input::display_map::text_wrapper::char_widths::tests::a_batch_without_one_glyph_per_character_is_measured_character_by_character
input::display_map::text_wrapper::char_widths::tests::a_character_rejected_in_a_batch_leaves_the_others_measured
input::display_map::text_wrapper::char_widths::tests::a_character_whose_pair_width_differs_is_rejected
input::display_map::text_wrapper::char_widths::tests::a_failed_comparison_keeps_every_line_of_ascii_and_tabs_on_the_shaped_path
input::display_map::text_wrapper::char_widths::tests::a_line_that_differs_from_its_shaped_width_is_rejected_once
input::display_map::text_wrapper::char_widths::tests::a_passing_line_shapes_the_line_once_and_its_new_characters_in_one_call
input::display_map::text_wrapper::char_widths::tests::characters_that_combine_or_join_are_not_fast
input::display_map::text_wrapper::char_widths::tests::clear_forgets_characters_and_checked_lines
input::display_map::text_wrapper::char_widths::tests::fast_characters_cover_each_row_of_the_table
input::display_map::text_wrapper::char_widths::tests::lines_for_the_shaped_path_return_none
input::display_map::text_wrapper::char_widths::tests::lines_of_ascii_and_tabs_share_one_comparison_with_the_shaper
input::display_map::text_wrapper::char_widths::tests::new_characters_are_measured_sixteen_to_a_shaping_call
input::display_map::text_wrapper::char_widths::tests::release_excess_drops_only_oversized_buffers
input::display_map::text_wrapper::char_widths::tests::tabs_count_stops_from_the_start_of_the_range
input::display_map::text_wrapper::char_widths::tests::widths_of_random_ranges_equal_the_reference
input::display_map::text_wrapper::monospace::tests::a_monospace_font_is_detected_with_its_shaped_widths
input::display_map::text_wrapper::monospace::tests::kerned_pairs_are_rejected
input::display_map::text_wrapper::monospace::tests::line_widths_that_differ_from_glyph_positions_are_rejected
input::display_map::text_wrapper::monospace::tests::only_printable_ascii_is_measured_by_lookup
input::display_map::text_wrapper::monospace::tests::proportional_fonts_are_rejected
input::display_map::text_wrapper::monospace::tests::unusable_runs_are_rejected
input::display_map::text_wrapper::monospace::tests::width_changing_ligatures_are_rejected
input::display_map::text_wrapper::monospace::tests::widths_past_the_table_are_left_to_the_shaper
input::display_map::text_wrapper::tests::a_paragraph_starts_at_the_edge_it_reads_from
input::display_map::text_wrapper::tests::a_wrap_boundary_offset_resolves_to_the_row_the_caret_is_drawn_on
input::display_map::text_wrapper::tests::clicking_past_a_wrapped_row_keeps_the_caret_on_that_row
input::display_map::text_wrapper::tests::font_spans_follow_edits_like_decorations
input::display_map::text_wrapper::tests::measured_wrap_keeps_cjk_latin_boundary_stable_during_edits
input::display_map::text_wrapper::tests::measured_wrap_preserves_words_graphemes_and_indentation
input::display_map::text_wrapper::tests::rope_lines_walk_matches_line_lookups
input::display_map::text_wrapper::tests::test_edit_last_line_and_full_delete
input::display_map::text_wrapper::tests::test_line_layout
input::display_map::text_wrapper::tests::test_longest_row_after_shrink
input::display_map::text_wrapper::tests::test_offset_to_display_point
input::display_map::text_wrapper::tests::test_position_for_index_prefers_first_leading_empty_visual_line
input::display_map::text_wrapper::tests::test_update
input::display_map::text_wrapper::tests::test_wrap_indent_offsets_continuation_lines
input::display_map::text_wrapper::tests::test_wrap_row_buffer_line_boundaries
input::display_map::text_wrapper::tests::test_wrap_row_queries_after_incremental_splice
input::display_map::text_wrapper::tests::test_wrapping_indent_none_continuation_lines_wrapped_at_full_width
input::display_map::text_wrapper::tests::test_wrapping_indent_same_keeps_indent_reserved
input::display_map::text_wrapper::wrap_width::tests::a_second_pass_at_another_width_makes_no_shaping_call
input::display_map::text_wrapper::wrap_width::tests::a_width_change_rewraps_only_the_lines_it_breaks_differently
input::display_map::text_wrapper::wrap_width::tests::cached_resize_matches_cold_unicode_wrapping_at_fractional_thresholds
input::display_map::text_wrapper::wrap_width::tests::fast_resize_matches_cold_wrapping_at_fractional_thresholds
input::display_map::text_wrapper::wrap_width::tests::fast_wrap_keeps_the_measured_width_range_of_the_shaped_path
input::display_map::text_wrapper::wrap_width::tests::fast_wrap_matches_the_original_algorithm_for_tabs_and_wide_text
input::display_map::text_wrapper::wrap_width::tests::oversized_words_keep_measurement_work_local
input::display_map::text_wrapper::wrap_width::tests::printable_ascii_grapheme_ends_match_segmentation
input::display_map::text_wrapper::wrap_width::tests::production_wrapper_with_and_without_the_summed_width_path_agree
input::display_map::text_wrapper::wrap_width::tests::resize_reuses_measured_lines_and_invalidates_edits_fonts_indent_and_tokens
input::display_map::text_wrapper::wrap_width::tests::summed_and_shaped_paths_agree_on_tabs_after_text_that_ends_on_a_stop
input::display_map::text_wrapper::wrap_width::tests::table_resize_matches_cold_wrapping_at_fractional_thresholds
input::display_map::text_wrapper::wrap_width::tests::table_widths_wrap_like_the_original_algorithm
input::element::longest_line_reuse_tests::unchanged_candidate_reuses_shaping_but_discards_previous_visible_width
input::element::tests::a_click_lands_in_the_text_beside_a_gutter_on_either_side
input::element::tests::a_click_lands_on_the_fold_icon_or_the_line_number_in_every_gutter
input::element::tests::a_focused_input_reports_a_moved_caret_to_the_platform
input::element::tests::a_folded_line_shows_its_placeholder_right_after_the_text_and_unfolds_on_click
input::element::tests::a_gutter_on_the_right_leaves_the_text_at_the_left_edge
input::element::tests::a_gutter_order_lists_every_column_once
input::element::tests::a_right_click_on_the_gutter_tells_the_menu_its_row
input::element::tests::a_right_gutter_is_mirrored
input::element::tests::a_scrollbar_beside_the_gutter_stays_at_the_outer_edge
input::element::tests::a_spacer_background_stays_on_its_rows_when_scrolled
input::element::tests::a_tab_indicator_is_clipped_to_its_tab
input::element::tests::a_textarea_keeps_its_scroll_from_the_area_around_it
input::element::tests::active_line_follows_the_input_and_its_menu_focus
input::element::tests::aligned_horizontal_scroll_clamps_deferred_targets
input::element::tests::an_input_moved_by_its_parent_is_dirty_only_while_focused
input::element::tests::auto_grow_textarea_at_its_cap_does_not_scroll
input::element::tests::auto_grow_textarea_past_its_cap_still_scrolls
input::element::tests::bands_and_fold_icons_stand_on_text_rows_only
input::element::tests::ceil_to_device_pixel_never_shrinks
input::element::tests::custom_gutter_gaps_keep_reordered_columns_and_hit_testing_aligned
input::element::tests::decoration_color_is_stable_across_compositions
input::element::tests::default_decoration_collections_address_no_editor
input::element::tests::deferred_horizontal_scroll_moves_every_caret
input::element::tests::displayed_line_number_stays_within_nine_digits
input::element::tests::drawing_an_input_leaves_the_view_around_it_clean
input::element::tests::editor_line_number_gutter_resizes_with_document_lines
input::element::tests::empty_auto_grow_textarea_fits_its_line_at_fractional_scale
input::element::tests::fit_content_height_ignores_sub_device_pixel_excess
input::element::tests::focused_input_asks_its_scroll_container_to_reveal_it
input::element::tests::frame_outline_is_continuous_across_different_line_widths
input::element::tests::frame_outline_keeps_horizontal_space_between_the_stroke_and_text
input::element::tests::frame_outline_keeps_its_vertical_edges_inside_the_content_mask
input::element::tests::frame_outline_stroke_is_aligned_to_physical_pixels_at_each_scale_factor
input::element::tests::geometric_decorations_clip_scrolled_viewport_and_cull_offscreen_ranges
input::element::tests::geometric_decorations_include_crlf_boundaries
input::element::tests::geometric_decorations_project_folds_without_changing_tracked_ranges
input::element::tests::geometric_decorations_track_edits_history_replacement_and_owner_lifetime
input::element::tests::geometric_decorations_use_shaped_wrap_boundaries_and_newline_cells
input::element::tests::gutter_decorations_only_lay_out_the_visible_rows
input::element::tests::gutter_decorations_reserve_a_strip_and_mark_lines_and_boundaries
input::element::tests::gutter_decorations_starting_in_a_fold_mark_its_row_and_the_rest
input::element::tests::gutter_icons_have_a_column_left_of_the_line_numbers
input::element::tests::gutter_icons_keep_to_the_outer_edge_of_a_right_gutter
input::element::tests::gutter_icons_need_a_provider_that_has_them_and_the_line_numbers
input::element::tests::gutter_typography_updates_wrapping_scrollbars_and_pointer_coordinates
input::element::tests::hit_test_puts_a_spacer_row_beside_its_line
input::element::tests::hit_test_tells_the_gutter_from_the_text
input::element::tests::horizontal_scroll_extent_covers_the_widest_laid_out_line
input::element::tests::horizontal_scroll_extent_excludes_placeholder
input::element::tests::horizontal_scroll_is_clamped_before_text_and_caret_layout
input::element::tests::horizontal_scrollbar_does_not_claim_clicks_in_the_right_gutter
input::element::tests::indexed_runs_match_a_scan_from_the_first_run
input::element::tests::large_line_count_coordinates_stay_aligned_past_f32_cliff
input::element::tests::later_highlight_layer_wins_over_earlier_one
input::element::tests::line_backgrounds_are_painted_across_their_rows
input::element::tests::line_backgrounds_cover_the_bounds_of_their_rows
input::element::tests::line_decorations_are_asked_for_the_visible_rows_on_every_frame
input::element::tests::line_number_column_stays_at_three_digits_then_grows_up_to_nine
input::element::tests::multi_line_auto_grow_textarea_does_not_scroll_at_1_2
input::element::tests::overview_ruler_marks_follow_a_left_scrollbar
input::element::tests::overview_ruler_marks_follow_edits_folds_and_new_decorations
input::element::tests::overview_ruler_marks_follow_the_content_height_and_merge
input::element::tests::ranges_are_laid_out_on_text_rows_only
input::element::tests::row_bounds_cover_soft_wrapped_rows_that_are_laid_out
input::element::tests::row_reveal_contains_the_whole_row_and_has_a_stable_offset
input::element::tests::rows_below_a_multiline_inline_completion_are_bounded_where_painted
input::element::tests::scroll_bounce_keeps_the_scrollbar_viewport_fixed
input::element::tests::scrollbar_renderer_receives_the_editors_scroll_range
input::element::tests::selection_paths_follow_the_input_and_its_menu_focus
input::element::tests::set_scroll_offset_past_the_end_is_clamped
input::element::tests::set_scroll_offset_past_the_end_is_clamped_in_a_code_editor
input::element::tests::spacer_rows_are_display_rows_that_push_every_row_below_them
input::element::tests::spacers_are_asked_for_when_the_rows_move
input::element::tests::spacers_beside_a_right_gutter_and_a_left_scroll_bar
input::element::tests::test_align_runs_to_char_boundaries
input::element::tests::test_clip_styles_to_ranges
input::element::tests::test_decorations_override_syntax_highlights
input::element::tests::test_editor_gutter_covers_the_complete_fixed_column
input::element::tests::test_editor_scrollbar_layout_on_the_left_covers_the_gutter
input::element::tests::test_editor_scrollbar_layout_uses_current_scroll_size
input::element::tests::test_empty_bottom_height_code_editor_default
input::element::tests::test_empty_bottom_height_explicit_row_count
input::element::tests::test_empty_bottom_height_outside_code_editor
input::element::tests::test_first_decoration_collection_has_precedence
input::element::tests::test_masked_ime_underline_splits_on_mask_char_boundaries
input::element::tests::test_placeholder_line_runs
input::element::tests::test_plain_text_decorations_include_unstyled_gaps
input::element::tests::test_runs_for_range
input::element::tests::test_split_run_applies_ime_underline_without_highlighting
input::element::tests::test_split_runs_by_bg_segments
input::element::tests::test_split_runs_preserve_ime_underline_across_highlight_boundaries
input::element::tests::test_vertical_scroll_offset_is_clamped_to_current_viewport
input::element::tests::text_origin_offset_tracks_rendered_gutter_and_scrolling
input::element::tests::the_caret_and_a_click_never_stand_on_a_spacer_row
input::element::tests::the_caret_and_the_ime_bounds_follow_the_text_beside_a_right_gutter
input::element::tests::the_display_map_version_moves_with_the_wrap_width
input::element::tests::the_display_row_map_is_what_the_layout_draws
input::element::tests::the_gutter_decoration_strip_is_a_gutter_column
input::element::tests::the_gutter_order_counts_from_the_text
input::element::tests::the_text_is_clipped_to_its_side_of_the_gutter
input::element::tests::the_text_keeps_clear_of_a_scrollbar_on_the_left
input::element::tests::the_text_keeps_clear_of_the_whole_track_of_a_scrollbar_on_the_left
input::element::tests::undersized_row_reveal_aligns_the_start_without_oscillating
input::highlighting::tests::a_selection_stays_translucent_enough_to_read_through
input::highlighting::tests::an_unprojected_style_takes_its_ink_from_the_palette
input::highlighting::tests::projected_colours_are_kept_verbatim
input::highlighting::tests::resolution_never_consumes_its_own_output
input::indent::tests::test_tab_size
input::indent::tests::test_tab_size_indent_count
input::line_decorations::tests::a_decoration_is_built_from_its_parts
input::line_decorations::tests::a_dropped_editor_makes_its_collections_no_ops
input::line_decorations::tests::collections_are_independent_and_asked_in_creation_order
input::line_decorations::tests::line_decoration_collection_round_trips
input::lsp::completions::tests::characters_highlight_gaps_and_merge_adjacent_hits
input::lsp::completions::tests::contains_highlights_the_first_contiguous_match
input::lsp::completions::tests::prefix_does_not_split_a_character
input::lsp::completions::tests::prefix_uses_the_query_length_unless_filter_text_is_set
input::lsp::document_colors::tests::test_document_colors_for_range_ignores_empty_and_inverted_ranges
input::lsp::document_colors::tests::test_document_colors_from_response_enforces_limit
input::lsp::semantic_tokens::tests::test_decode_semantic_tokens_delta
input::lsp::semantic_tokens::tests::test_decode_skips_out_of_legend_index
input::lsp::semantic_tokens::tests::test_for_range_binary_search_window
input::lsp::semantic_tokens::tests::test_for_range_resolves_and_windows
input::lsp::tests::test_lsp_builder
input::mask_pattern::tests::test_is_match
input::mask_pattern::tests::test_is_valid_with_non_ascii_text
input::mask_pattern::tests::test_mask_none
input::mask_pattern::tests::test_mask_pattern1
input::mask_pattern::tests::test_mask_pattern2
input::mask_pattern::tests::test_normalize_number_input
input::mask_pattern::tests::test_number_leading_dot
input::mask_pattern::tests::test_number_with_fraction_digits
input::mask_pattern::tests::test_number_with_group_separator
input::mask_pattern::tests::test_signed_number_numbers
input::mode::tests::test_auto_grow
input::mode::tests::test_code_editor
input::mode::tests::test_plain
input::mode::tests::test_replacement_input_edit_backspace_at_end_uses_old_range
input::prepaint_reuse::tests::visible_row_reuse_borrows_contiguous_bytes_and_checks_segmented_tails
input::prepaint_reuse::tests::visible_row_reuse_tracks_text_and_the_shaped_soft_wrap_viewport
input::rope_ext::tests::test_char_at
input::rope_ext::tests::test_char_index_to_offset
input::rope_ext::tests::test_clip_offset
input::rope_ext::tests::test_eq
input::rope_ext::tests::test_grapheme_boundaries_match_unicode_segmentation
input::rope_ext::tests::test_iter_lines
input::rope_ext::tests::test_line_column
input::rope_ext::tests::test_line_start_end_offset
input::rope_ext::tests::test_lines
input::rope_ext::tests::test_lines_len
input::rope_ext::tests::test_offset_to_point
input::rope_ext::tests::test_offset_utf16_conversion
input::rope_ext::tests::test_point_to_offset
input::rope_ext::tests::test_replace
input::rope_ext::tests::test_slice_line
input::rope_ext::tests::test_word_at
input::search::tests::a_query_set_without_the_panel_keeps_the_session_active_until_closed
input::search::tests::finds_navigates_and_preserves_replacement_position
input::search::tests::identical_query_keeps_the_current_match
input::search::tests::next_wraps_to_start
input::search::tests::replacement_keeps_current_match_index_on_next_match
input::search::tests::update_matches_clamps_current_match_index_while_replacing
input::selection::tests::test_line_range
input::selection::tests::test_word_range
input::spelling::tests::misspelled_words_are_found_corrected_and_learned
input::state::tests::accessibility_actions_recheck_live_editability
input::state::tests::accessibility_set_value_cannot_replace_a_bounded_document
input::state::tests::accessibility_set_value_preserves_exact_editor_text
input::state::tests::character_index_for_point_finds_each_letter_where_it_is_drawn
input::state::tests::context_menu_handler_can_read_its_input
input::state::tests::context_menu_handler_can_read_the_offset_under_the_pointer
input::state::tests::context_menu_handler_is_deferred_and_respects_disabled
input::state::tests::input_edits_event_replays_after_cancelled_composition
input::state::tests::input_edits_event_replays_ime_commit
input::state::tests::input_edits_event_replays_mask_rewrite
input::state::tests::input_edits_events_preserve_queued_changes_and_undo
input::state::tests::only_a_multi_line_input_paints_scrollbars
input::state::tests::replacing_the_text_wraps_at_the_width_its_line_numbers_leave
input::state::tests::revealing_a_password_keeps_text_assistance_disabled
input::state::tests::selected_range_restores_unicode_direction_without_splitting_characters
input::state::tests::single_line_is_centered_in_a_taller_frame
input::state::tests::test_add_cursor_at_rejects_duplicates
input::state::tests::test_add_cursor_below_preserves_column
input::state::tests::test_add_selection
input::state::tests::test_add_selection_clears_inline_completion
input::state::tests::test_add_selection_merges_overlaps_before_copy_and_cut
input::state::tests::test_add_selection_preserves_crlf_boundaries
input::state::tests::test_adding_a_cursor_splits_the_typing_gesture
input::state::tests::test_alt_drag_extends_upward_from_an_existing_cursor
input::state::tests::test_alt_drag_over_a_short_row_keeps_the_block_width
input::state::tests::test_alt_drag_selects_a_block_and_replaces_each_row
input::state::tests::test_alt_mouse_release_outside_editor_ends_column_selection
input::state::tests::test_auto_close_before_is_language_configurable
input::state::tests::test_auto_close_closer_skips_at_string_end
input::state::tests::test_auto_close_is_atomic_at_history_limit
input::state::tests::test_auto_close_no_pair_inside_word
input::state::tests::test_auto_close_parens
input::state::tests::test_auto_close_quote_after_cjk
input::state::tests::test_auto_close_skip_over_closer
input::state::tests::test_auto_closed_pairs_fallback_and_explicit_disable
input::state::tests::test_backspace_deletes_empty_pair
input::state::tests::test_backspace_keeps_closer_with_content
input::state::tests::test_backspace_pair_with_cjk_prefix
input::state::tests::test_backspace_preserves_escaped_quote_terminator
input::state::tests::test_block_indent_outdent_with_selection
input::state::tests::test_block_indent_tracks_all_preceding_edits
input::state::tests::test_block_outdent_clamps_cursor_inside_indent
input::state::tests::test_blur_keeps_decorations
input::state::tests::test_build_columnar_selection
input::state::tests::test_closed_search_resyncs_matches_after_edits
input::state::tests::test_column_selection_stays_on_unicode_boundaries
input::state::tests::test_columnar_selection_keeps_width_over_short_rows
input::state::tests::test_comment_closer_is_inserted_literally
input::state::tests::test_comment_context_disables_pairing
input::state::tests::test_composition_cancel_via_unmark_does_not_leak
input::state::tests::test_configuration_preserves_compiled_regex_options
input::state::tests::test_consumed_keystrokes_keep_cursor_visible
input::state::tests::test_ctrl_delete_stops_at_whitespace
input::state::tests::test_cursor_layout_consumer_updates_after_selection
input::state::tests::test_cursor_moves_and_deletes_whole_graphemes
input::state::tests::test_cursor_round_trip_stops_typing_coalescing
input::state::tests::test_custom_language_config
input::state::tests::test_edit_after_composition_is_separate_undo
input::state::tests::test_edit_reveals_far_offscreen_caret
input::state::tests::test_editor_decorations_follow_typing
input::state::tests::test_editor_options_survive_configuration_replacement
input::state::tests::test_enter_smart_indent_after_brace
input::state::tests::test_enter_split_is_independent_of_auto_close
input::state::tests::test_enter_split_respects_smart_indent_off
input::state::tests::test_enter_splits_brackets
input::state::tests::test_escaped_quote_does_not_skip
input::state::tests::test_even_backslashes_still_skip
input::state::tests::test_explicit_range_skip_does_not_delete_existing_closer_on_undo
input::state::tests::test_fold_all_and_fold_at_level
input::state::tests::test_hover_reaches_bottom_of_scrolled_editor
input::state::tests::test_ime_candidate_bounds_fallback_before_repaint
input::state::tests::test_ime_candidate_bounds_multiline_line_end
input::state::tests::test_ime_composition_undoes_as_one_unit
input::state::tests::test_ime_restores_original_selection
input::state::tests::test_ime_selection_is_relative_to_replacement_start
input::state::tests::test_indent_patterns_are_applied_on_enter
input::state::tests::test_inline_outdent_only_removes_line_indentation
input::state::tests::test_inline_token_click_selects_it
input::state::tests::test_inline_token_edit_history_and_validation
input::state::tests::test_inline_token_geometry_and_reentrant_activation
input::state::tests::test_inline_token_hover_bounds_stay_single_row_at_wrap_boundary
input::state::tests::test_inline_token_hover_callback_edit_preserves_both_exits
input::state::tests::test_inline_token_hover_exit_delivered_when_token_removed
input::state::tests::test_inline_token_hover_exit_keeps_entry_utf16_after_edit
input::state::tests::test_inline_token_hover_late_exit_matches_replaced_token
input::state::tests::test_inline_token_hover_older_exit_keeps_newer_snapshot
input::state::tests::test_inline_token_hover_reports_presence_without_selecting
input::state::tests::test_inline_token_hover_same_offset_replacement_exits_predecessor
input::state::tests::test_inline_token_textarea_ime_and_modes
input::state::tests::test_inline_token_wrap_and_size_refresh
input::state::tests::test_input_does_not_invalidate_cached_parent_during_paint
input::state::tests::test_input_scroll_offset_notifies_only_on_change
input::state::tests::test_is_composing_lifecycle
input::state::tests::test_kind_does_not_follow_the_row_count
input::state::tests::test_language_config_applies_before_render_and_on_language_change
input::state::tests::test_language_config_updates_existing_editors
input::state::tests::test_language_service_replacement_updates_syntax_without_render
input::state::tests::test_last_input_edits_cleared_by_set_value
input::state::tests::test_last_input_edits_delete_and_paste
input::state::tests::test_last_input_edits_grouped_change
input::state::tests::test_last_input_edits_single_insert
input::state::tests::test_last_input_edits_without_a_highlighter
input::state::tests::test_lost_mouse_release_ends_selection_on_plain_motion
input::state::tests::test_mask_pattern_accepts_non_ascii_text
input::state::tests::test_masked_input_collapses_word_boundaries
input::state::tests::test_masked_input_disables_the_copy_context_menu_items
input::state::tests::test_masked_input_keeps_its_value_out_of_the_clipboard
input::state::tests::test_masked_input_redacts_ime_text
input::state::tests::test_merged_delete_undo_restores_all_carets
input::state::tests::test_mouse_down_shows_cursor_like_a_cursor_move
input::state::tests::test_multi_cursor_actions_reveal_hidden_carets
input::state::tests::test_multi_cursor_alt_click_dispatch
input::state::tests::test_multi_cursor_backspace_run_is_one_undo
input::state::tests::test_multi_cursor_delete_backward
input::state::tests::test_multi_cursor_delete_forward_merges
input::state::tests::test_multi_cursor_edit_preserves_the_active_cursor
input::state::tests::test_multi_cursor_escape_collapses
input::state::tests::test_multi_cursor_indent_is_one_undo
input::state::tests::test_multi_cursor_indent_then_outdent_roundtrips
input::state::tests::test_multi_cursor_insert_text
input::state::tests::test_multi_cursor_keyboard_dispatch
input::state::tests::test_multi_cursor_multiline_insert_and_delete
input::state::tests::test_multi_cursor_paste_distributes_lines
input::state::tests::test_multi_cursor_platform_word_selection_dispatch
input::state::tests::test_multi_cursor_replace_selection
input::state::tests::test_multi_cursor_selection_commands
input::state::tests::test_multi_cursor_undo_multiple_inserts
input::state::tests::test_multi_cursor_undo_redo_different_line_lengths
input::state::tests::test_multi_cursor_undo_redo_restores_selections
input::state::tests::test_multi_cursor_word_movement
input::state::tests::test_multichar_delimiters_insert_delete_and_skip
input::state::tests::test_multicursor_unicode_completion_uses_post_edit_start
input::state::tests::test_multiple_generated_pairs_retain_their_identity
input::state::tests::test_next_search_match_reveals_with_padding_after_manual_scroll
input::state::tests::test_noop_does_not_change_redo_selection
input::state::tests::test_noop_scroll_notifies_diagnostic_dismissal
input::state::tests::test_number_input_clamp_on_blur
input::state::tests::test_number_input_escape_invalid_text
input::state::tests::test_number_input_leading_dot_editable
input::state::tests::test_number_input_normalization
input::state::tests::test_number_input_normalization_with_separator
input::state::tests::test_number_input_undo_with_mask
input::state::tests::test_number_step
input::state::tests::test_ordinary_typing_does_not_query_syntax
input::state::tests::test_outdent_unindented_unicode_is_unchanged
input::state::tests::test_pair_context_restrictions_are_per_pair
input::state::tests::test_pair_enter_redo_restores_interior_cursor
input::state::tests::test_pair_insert_undo_removes_both
input::state::tests::test_pair_redo_restores_interior_cursor
input::state::tests::test_paste_reveals_caret_single_line
input::state::tests::test_paste_target_tracks_edits_and_selections
input::state::tests::test_paste_without_text_leaves_the_selection_alone
input::state::tests::test_previous_search_match_reveals_with_padding_after_manual_scroll
input::state::tests::test_prewrap_counts_wrapped_rows_before_the_first_paint
input::state::tests::test_prewrap_does_nothing_once_laid_out
input::state::tests::test_prewrap_uses_the_configured_tab_stops
input::state::tests::test_prewrap_wraps_with_the_wrapping_indent
input::state::tests::test_readonly_multi_cursor_commands_leave_state_unchanged
input::state::tests::test_readonly_rejects_user_edits_only
input::state::tests::test_replace_all_code_editor
input::state::tests::test_replace_all_multi_line
input::state::tests::test_replace_all_preserves_undo_history
input::state::tests::test_replace_all_single_line
input::state::tests::test_replace_text_in_ranges_drives_the_highlighter_once
input::state::tests::test_replace_text_in_ranges_multi_edit_transaction
input::state::tests::test_replace_text_in_ranges_single_edit
input::state::tests::test_replacing_generated_opener_invalidates_the_pair
input::state::tests::test_rtl_arrow_keys_move_visually
input::state::tests::test_scroll_bounce_follows_the_platform_by_default
input::state::tests::test_scroll_bounce_leaves_text_that_fits
input::state::tests::test_scroll_bounce_new_wheel_input_interrupts_the_return
input::state::tests::test_scroll_bounce_ordinary_mouse_wheel_does_not_stretch
input::state::tests::test_scroll_bounce_releases_when_the_end_packet_is_horizontal
input::state::tests::test_scroll_bounce_resets_when_replacement_text_fits
input::state::tests::test_scroll_bounce_stays_put_under_reduced_motion
input::state::tests::test_scroll_bounce_stretches_past_the_end_and_springs_back
input::state::tests::test_scroll_to_eob_does_not_overshoot_safe_range
input::state::tests::test_search_reveals_offscreen_wrapped_match
input::state::tests::test_search_shortcut_opens_the_panel_when_searchable
input::state::tests::test_search_shortcut_reaches_the_host_when_not_searchable
input::state::tests::test_set_auto_grow_keeps_rows_fitted
input::state::tests::test_set_line_number_notifies_only_on_change
input::state::tests::test_set_search_query_highlights_without_the_panel
input::state::tests::test_set_selected_range
input::state::tests::test_set_selected_range_clips_to_utf8_boundaries
input::state::tests::test_set_selected_text_range
input::state::tests::test_set_tokens_keeps_text_selection_and_history
input::state::tests::test_set_tokens_refreshes_the_token_layout
input::state::tests::test_set_tokens_rejects_a_token_through_any_cursor
input::state::tests::test_set_tokens_undo_redo_replays_edits_inside_and_before_a_token
input::state::tests::test_set_value_on_unfocused_input_stays_quiet
input::state::tests::test_set_value_single_line_caret_at_end_view_at_start
input::state::tests::test_set_value_waits_for_the_first_layout
input::state::tests::test_shift_end_respects_soft_wrap_end
input::state::tests::test_single_line_removes_newlines
input::state::tests::test_single_line_removes_tabs
input::state::tests::test_skip_records_no_history
input::state::tests::test_smart_indent_suppressed_in_strings
input::state::tests::test_soft_wrap_is_enabled_by_default
input::state::tests::test_split_suppressed_in_strings
input::state::tests::test_text_length_utf16
input::state::tests::test_textarea_prewrap_prepares_content_rows_before_layout
input::state::tests::test_textarea_prewrap_respects_soft_wrap_before_layout
input::state::tests::test_textarea_secondary_enter_does_not_insert_newline
input::state::tests::test_turning_scroll_bounce_off_drops_the_stretch
input::state::tests::test_undo_does_not_promote_literal_comment_delimiters
input::state::tests::test_undo_manager_atomic_paste_isolated_from_typing
input::state::tests::test_undo_manager_blur_commits_the_typing_session
input::state::tests::test_undo_manager_coalesces_adjacent_typing_transactions
input::state::tests::test_undo_manager_coalesces_directional_character_deletes
input::state::tests::test_undo_manager_coalesces_long_unicode_typing_without_a_timer
input::state::tests::test_undo_manager_composition_cancel_leaves_no_entry
input::state::tests::test_undo_manager_composition_is_one_undo_group
input::state::tests::test_undo_manager_composition_isolated_from_long_typing
input::state::tests::test_undo_manager_consecutive_compositions_are_separate_groups
input::state::tests::test_undo_manager_cursor_movement_splits_typing
input::state::tests::test_undo_manager_cut_and_repeated_pastes_are_distinct_transactions
input::state::tests::test_undo_manager_enter_is_atomic
input::state::tests::test_undo_manager_forward_delete_restores_cursor
input::state::tests::test_undo_manager_ime_rewrites_of_typed_char_are_one_group
input::state::tests::test_undo_manager_keeps_rapid_lines_in_distinct_transactions
input::state::tests::test_undo_manager_long_multiline_sequence_has_structural_boundaries
input::state::tests::test_undo_manager_masked_redo_restores_actual_cursor
input::state::tests::test_undo_manager_multiline_replacement_is_one_atomic_transaction
input::state::tests::test_undo_manager_noop_edit_breaks_coalescing_without_clearing_history
input::state::tests::test_undo_manager_noop_edit_preserves_redo
input::state::tests::test_undo_manager_programmatic_insert_is_atomic
input::state::tests::test_undo_manager_rewrite_after_cursor_movement_is_separate
input::state::tests::test_undo_manager_selected_replacement_is_atomic
input::state::tests::test_undo_manager_selection_movement_preserves_redo
input::state::tests::test_undo_manager_selection_restored_by_undo_and_redo
input::state::tests::test_undo_manager_selection_round_trip_splits_typing
input::state::tests::test_undo_manager_single_line_return_commits_the_typing_session
input::state::tests::test_undo_manager_splits_backward_and_forward_delete
input::state::tests::test_undo_manager_submit_on_enter_commits_the_textarea_session
input::state::tests::test_undo_manager_typing_after_composition_is_a_separate_group
input::state::tests::test_undo_manager_word_and_line_deletes_do_not_coalesce
input::state::tests::test_undo_open_composition_preserves_generated_pairs
input::state::tests::test_unfold_at
input::state::tests::test_unmark_text_notifies_when_clearing_marked_range
input::state::tests::test_word_delete_undo_restores_caret
input::state::tests::text_input_configuration_follows_the_input
input::state::tests::textarea_cursor_treats_crlf_as_one_newline
input::tab_stops::tests::a_tab_a_hair_short_of_a_stop_takes_a_whole_stop
input::tab_stops::tests::a_tab_after_text_only_fills_up_to_the_stop
input::tab_stops::tests::a_tab_on_a_stop_takes_a_whole_stop
input::tab_stops::tests::a_tab_one_column_before_a_stop_fills_only_that_column
input::tab_stops::tests::a_trailing_tab_widens_the_line
input::tab_stops::tests::expands_long_tab_separated_lines
input::tab_stops::tests::fractional_stops_keep_consecutive_tabs_advancing
input::tab_stops::tests::leaves_lines_without_tabs_alone
input::tab_stops::tests::shaper_widths_for_tabs_are_replaced
input::tab_stops::tests::tab_stops_cross_shaped_runs_and_multibyte_characters
input::tab_stops::tests::zero_width_tabs_reach_the_next_stop
input::touch::tests::double_tap_selects_word_with_handles_and_menu
input::touch::tests::dragging_a_handle_moves_that_end_only
input::touch::tests::dragging_one_handle_past_the_other_swaps_them
input::touch::tests::long_press_on_empty_input_places_caret_with_menu
input::touch::tests::long_press_selects_word_then_release_opens_menu
input::touch::tests::scrolling_closes_the_menu_and_keeps_the_handles
input::touch::tests::touch_selection_goes_away_when_something_else_moves_the_selection
input::undo_manager::tests::a_batch_does_not_coalesce_into_a_differently_shaped_one
input::undo_manager::tests::adjacent_typing_transactions_coalesce
input::undo_manager::tests::an_atomic_batch_never_coalesces
input::undo_manager::tests::batches_of_the_same_shape_and_intent_coalesce
input::undo_manager::tests::explicit_transaction_collects_multiple_changes
input::undo_manager::tests::limits_the_number_of_retained_transactions
input::undo_manager::tests::nested_transactions_commit_as_one_entry
input::undo_manager::tests::splits_a_coalesced_transaction_before_its_change_list_grows_too_large
```

</details>

<details><summary>layout_direction (4)</summary>

```text
layout_direction::tests::flex_justification_follows_row_direction
layout_direction::tests::locale_direction
layout_direction::tests::logical_edges_follow_global_direction
layout_direction::tests::text_alignment_follows_global_direction
```

</details>

<details><summary>link (8)</summary>

```text
link::tests::accessibility_exposes_link_role_label_and_action_surface
link::tests::disabled_link_is_inert_and_blocks_parent_activation
link::tests::disabled_style_applies_only_while_disabled_and_then_wins
link::tests::enter_and_space_each_activate_once
link::tests::href_without_strategy_never_opens_externally
link::tests::open_strategy_runs_before_activation_callback
link::tests::pointer_runs_injected_open_strategy_and_activation_once
link::tests::visual_state_styles_remain_application_owned
```

</details>

<details><summary>motion (58)</summary>

```text
motion::css_timing_tests::alternate_direction_reverses_odd_iterations
motion::css_timing_tests::css_keyword_easing_matches_published_reference_samples
motion::css_timing_tests::cubic_bezier_easing_keeps_anticipation_and_overshoot
motion::css_timing_tests::curves_built_without_stops_or_jumps_sample_linearly
motion::css_timing_tests::linear_stops_fill_omitted_positions_before_sampling
motion::css_timing_tests::negative_delay_starts_inside_the_active_interval
motion::css_timing_tests::step_easing_observes_css_jump_positions
motion::easing::error_tests::bezier_errors_name_the_invalid_control_point
motion::motion_track_tests::common_gpui_geometry_interpolates_channel_by_channel
motion::motion_track_tests::discrete_values_switch_only_at_the_requested_progress
motion::motion_track_tests::keyframes_validate_offsets_and_sample_each_segments_easing
motion::motion_track_tests::stagger_origins_produce_stable_delays_without_allocating_a_schedule
motion::tests::a_bouncy_spring_overshoots_its_target
motion::tests::a_change_to_a_step_not_being_played_does_not_restart_the_sequence
motion::tests::a_changed_step_target_restarts_the_sequence_from_the_sampled_value
motion::tests::a_changed_target_transitions_over_time
motion::tests::a_completed_transition_stops_requesting_frames
motion::tests::a_direct_reversal_shortens_the_return_transition
motion::tests::a_reversed_spring_keeps_its_momentum_before_turning_around
motion::tests::a_sequence_reports_finished_once_and_then_stops_requesting_frames
motion::tests::a_sequence_starts_its_next_step_where_the_previous_ended_not_at_the_frame
motion::tests::a_settled_spring_stops_requesting_frames
motion::tests::a_single_step_sequence_matches_a_plain_transition
motion::tests::a_spring_adopts_its_first_target_immediately
motion::tests::a_spring_that_is_not_travelling_adopts_its_target_on_the_spot
motion::tests::a_spring_travels_toward_its_target_over_time
motion::tests::a_zero_duration_target_change_is_immediate
motion::tests::a_zero_response_spring_resolves_instead_of_dividing_by_its_period
motion::tests::active_policy_is_retained_until_retarget
motion::tests::an_empty_sequence_idles_at_its_starting_value
motion::tests::current_reduced_motion_policy_and_zero_duration_take_effect
motion::tests::delay_holds_the_previous_value_before_interpolation
motion::tests::effects_opt_in_keeps_timing_under_reduced_motion
motion::tests::keyed_keyframes_follow_timing_and_stop_after_completion
motion::tests::negative_delay_samples_a_target_change_inside_its_interval
motion::tests::non_reversing_retarget_uses_full_duration
motion::tests::presence_enters_exits_and_only_unmounts_after_exit
motion::tests::presence_first_sampled_absent_is_absent_without_a_pending_frame
motion::tests::presence_reentry_reverses_from_the_exit_sample
motion::tests::reduced_motion_adopts_a_sequences_last_target_without_requesting_a_frame
motion::tests::reduced_motion_adopts_the_spring_target_without_requesting_a_frame
motion::tests::reduced_motion_adopts_the_target_without_requesting_a_frame
motion::tests::reduced_motion_resolves_presence_without_a_pending_frame
motion::tests::repeated_reversals_keep_the_logical_start
motion::tests::requested_animation_frames_resample_without_manual_refresh
motion::tests::reversal_keeps_positive_delay
motion::tests::reversal_scales_negative_delay
motion::tests::reversal_uses_absolute_shortening_for_anticipation
motion::tests::reversing_uses_the_current_sample_and_shortens_the_return
motion::tests::sequence_steps_advance_in_order_at_their_boundaries
motion::tests::spring_rejects_non_finite_or_negative_physical_parameters
motion::tests::spring_reports_its_unit_specific_settling_tolerance
motion::tests::status_transition_reports_delay_running_and_finished
motion::tests::transition_ids_accept_element_like_scalars_and_named_channels
motion::tests::transition_state_matches_keyed_transition_retarget_reverse_and_delay
motion::tests::transition_state_requests_frames_only_while_delayed_or_running
motion::tests::transition_state_survives_unmount_and_reverses_on_remount
motion::tests::zero_duration_steps_complete_within_the_frame_that_reaches_them
```

</details>

<details><summary>nav_stack (8)</summary>

```text
nav_stack::tests::a_new_operation_replaces_the_running_transition
nav_stack::tests::a_page_covered_before_it_is_drawn_is_dropped_at_once
nav_stack::tests::an_immediate_change_records_its_motion_and_supersedes_the_running_one
nav_stack::tests::pop_to_root_returns_everything_above_it
nav_stack::tests::popped_views_wait_for_forward_until_the_next_push
nav_stack::tests::push_and_pop_keep_the_root
nav_stack::tests::replace_swaps_the_top_and_pushes_into_an_empty_stack
nav_stack::tests::the_outgoing_view_is_dropped_once_its_exit_has_run
```

</details>

<details><summary>number_input (2)</summary>

```text
number_input::tests::pressing_a_step_button_never_takes_focus_off_the_editor
number_input::tests::stepping_preserves_precision_and_directional_bounds
```

</details>

<details><summary>observe (2)</summary>

```text
observe::tests::observation_preserves_identity_and_native_type_in_normal_builds
observe::tests::text_observation_keeps_builder_methods
```

</details>

<details><summary>otp_input (2)</summary>

```text
otp_input::tests::keyboard_editing_backspaces_and_stops_at_length
otp_input::tests::programmatic_values_remain_unfiltered_for_compatibility
```

</details>

<details><summary>overscroll (16)</summary>

```text
overscroll::tests::a_drag_back_off_a_far_edge_keeps_scrolling_the_text
overscroll::tests::a_flick_away_from_the_edges_leaves_the_next_drag_to_the_text
overscroll::tests::a_fling_throws_the_edge_as_far_as_nsscrollview_does
overscroll::tests::a_new_precise_gesture_takes_over_without_jumping
overscroll::tests::a_smooth_scrolling_wheel_stops_at_the_edge
overscroll::tests::a_still_release_returns_at_full_speed
overscroll::tests::a_stretch_follows_the_travel_as_nsscrollview_does
overscroll::tests::a_swipe_past_the_end_stretches_and_springs_back
overscroll::tests::a_swipe_that_leads_sideways_past_the_gap_still_bounces
overscroll::tests::a_swipe_that_touches_sideways_still_bounces
overscroll::tests::a_touch_that_lifts_without_moving_lets_go_of_the_edge
overscroll::tests::a_wheel_after_a_pause_stops_at_the_edge
overscroll::tests::after_a_pause_the_next_flick_throws_the_edge_again
overscroll::tests::momentum_back_into_the_text_scrolls_while_the_edge_returns
overscroll::tests::packets_handed_over_at_once_do_not_throw_the_edge_further
overscroll::tests::pulling_back_unstretches_before_scrolling_the_text
```

</details>

<details><summary>pagination (4)</summary>

```text
pagination::tests::clamps_controlled_values_and_navigation_boundaries
pagination::tests::creates_pages_and_navigable_ellipsis_ranges
pagination::tests::exposes_a_named_navigation_landmark
pagination::tests::validates_every_page_change_request
```

</details>

<details><summary>plot (68)</summary>

```text
plot::appear::tests::test_complete_appear
plot::appear::tests::test_new_generation_replays_the_appear
plot::appear::tests::test_plot_appears_once_over_the_theme_duration
plot::appear::tests::test_plot_without_a_generation_does_not_appear
plot::appear::tests::test_reduced_motion_skips_the_appear
plot::appear::tests::test_scope_forgets_when_it_goes
plot::appear::tests::test_scope_keeps_a_finished_appear_across_a_remount
plot::appear::tests::test_scope_replays_an_unfinished_appear
plot::appear::tests::test_staggered_marks_share_the_appear
plot::appear::tests::test_staggered_without_spread_moves_together
plot::appear::tests::test_without_a_scope_a_remount_replays
plot::axis::tests::axis_gutter_fits_default_labels
plot::axis::tests::builder_order_does_not_move_labels
plot::grid::tests::dashes_alternate_and_clip_at_the_end
plot::grid::tests::line_box_is_one_pixel_centred_on_the_coordinate
plot::grid::tests::odd_dash_array_repeats_like_svg
plot::grid::tests::solid_line_is_one_segment
plot::hover::tests::test_plot_hover_readers
plot::label::tests::a_label_is_shaped_at_its_own_weight
plot::path_cache::tests::builds_once_per_key_and_origin
plot::path_cache::tests::keys_follow_points_and_extras
plot::scale::band::tests::max_band_width_caps_the_width_but_not_the_ticks
plot::scale::band::tests::test_scale_band
plot::scale::band::tests::test_scale_band_count
plot::scale::band::tests::test_scale_band_dedup
plot::scale::band::tests::test_scale_band_range_start
plot::scale::band::tests::test_scale_band_step
plot::scale::band::tests::test_scale_band_zero
plot::scale::linear::tests::test_scale_linear
plot::scale::linear::tests::test_scale_linear_empty
plot::scale::linear::tests::test_scale_linear_f32
plot::scale::linear::tests::test_scale_linear_unordered_domain
plot::scale::ordinal::tests::test_scale_ordinal
plot::scale::ordinal::tests::test_scale_ordinal_colors
plot::scale::ordinal::tests::test_scale_ordinal_unknown
plot::scale::point::tests::test_nearest_index_basic
plot::scale::point::tests::test_nearest_index_empty
plot::scale::point::tests::test_nearest_index_empty_range
plot::scale::point::tests::test_nearest_index_single
plot::scale::point::tests::test_nearest_index_with_offset
plot::scale::point::tests::test_reversed_range
plot::scale::point::tests::test_scale_point
plot::scale::point::tests::test_scale_point_empty
plot::scale::point::tests::test_scale_point_range
plot::scale::point::tests::test_scale_point_single
plot::scale::point::tests::test_tick_at_matches_tick
plot::shape::arc::tests::test_arc_builder
plot::shape::arc::tests::test_arc_centroid
plot::shape::arc::tests::test_arc_contains
plot::shape::arc::tests::test_arc_default
plot::shape::line::tests::test_line_path
plot::shape::pie::tests::test_pie
plot::shape::pie::tests::test_pie_zero_values
plot::shape::radial_line::tests::test_radial_line_path
plot::shape::radial_line::tests::test_radial_line_points
plot::shape::sankey::tests::test_sankey_alignment
plot::shape::sankey::tests::test_sankey_builder
plot::shape::sankey::tests::test_sankey_circular_link
plot::shape::sankey::tests::test_sankey_degenerate
plot::shape::sankey::tests::test_sankey_imbalanced_link_widths
plot::shape::sankey::tests::test_sankey_layout_chain
plot::shape::sankey::tests::test_sankey_link_offsets
plot::shape::sankey::tests::test_sankey_sqrt_scale_fills_nodes
plot::shape::sankey::tests::test_sankey_stagger_flat_columns
plot::shape::sankey::tests::test_sankey_topology_large_chain
plot::shape::sankey::tests::test_sankey_value_conservation
plot::shape::sankey::tests::test_sankey_vertical_centering
plot::shape::stack::tests::test_basic_stack
```

</details>

<details><summary>popover (7)</summary>

```text
popover::tests::a_press_in_a_nested_popup_keeps_the_popover_open
popover::tests::a_state_dropped_while_open_closes_the_deferred_context
popover::tests::an_open_popover_tells_its_trigger_it_is_open_not_selected
popover::tests::default_open_renders_content_without_activation
popover::tests::keyboard_activation_opens_the_popover
popover::tests::open_state_registers_and_unregisters_deferred_context
popover::tests::unstyled_popover_owns_pointer_open_and_outside_dismiss
```

</details>

<details><summary>popup (5)</summary>

```text
popup::tests::a_closed_popup_asks_for_no_frame_and_opens_at_once
popup::tests::resolved_corner_preserves_existing_anchor_math
popup::tests::rtl_mirrors_the_horizontal_side_of_the_anchor
popup::tests::the_popup_surface_blocks_the_panel_it_covers
popup::tests::trigger_capture_enables_deferred_content_on_the_next_frame
```

</details>

<details><summary>positioner (18)</summary>

```text
positioner::tests::a_boundary_keeps_the_popup_inside_it
positioner::tests::a_boundary_past_the_window_edge_keeps_the_window_margin
positioner::tests::alignment_selects_the_leading_center_or_trailing_edge
positioner::tests::clamping_keeps_only_the_margin_on_a_tiled_edge
positioner::tests::clamps_into_the_viewport_while_keeping_the_flipped_side
positioner::tests::corner_position_can_be_updated_without_rebuilding_the_positioner
positioner::tests::corner_positioning_clamps_but_does_not_flip
positioner::tests::corner_positioning_places_the_named_corner_and_never_reports_a_side
positioner::tests::flips_and_clamps_on_each_axis
positioner::tests::flips_to_the_opposite_side_when_the_preferred_side_does_not_fit
positioner::tests::frame_insets_apply_the_client_inset_only_on_untiled_edges
positioner::tests::places_tooltip_to_the_right
positioner::tests::prefers_above_when_space_allows
positioner::tests::prefers_the_requested_side_when_it_fits
positioner::tests::right_placement_clamps_vertical_edges
positioner::tests::rtl_aligns_start_with_the_right_edge_of_the_trigger
positioner::tests::side_offset_adds_a_gap_between_trigger_and_popup
positioner::tests::uses_larger_side_when_neither_vertical_side_fits
```

</details>

<details><summary>progress (3)</summary>

```text
progress::tests::clamps_and_projects_numeric_accessibility
progress::tests::indeterminate_progress_omits_numeric_value
progress::tests::progress_projects_its_accessible_name
```

</details>

<details><summary>questionnaire (10)</summary>

```text
questionnaire::state::tests::a_rejected_choice_stays_on_its_item
questionnaire::state::tests::arrows_multiple_choices_and_typing_never_confirm
questionnaire::state::tests::choosing_a_single_answer_holds_it_then_confirms
questionnaire::state::tests::keeps_input_draft_separate_and_synchronizes_silent_setters_and_reset
questionnaire::state::tests::preserves_schema_order_and_temporarily_excludes_disabled_answers
questionnaire::state::tests::reduced_motion_confirms_without_the_hold
questionnaire::state::tests::schema_rejects_duplicate_names_and_invalid_single_defaults
questionnaire::state::tests::shortcuts_disabled_current_fallback_and_recompletion_are_deterministic
questionnaire::state::tests::validates_all_items_and_returns_to_the_first_invalid_item
questionnaire::state::tests::validates_navigates_skips_and_emits_completion_before_submit
```

</details>

<details><summary>radio (5)</summary>

```text
radio::tests::accessibility_exposes_role_state_and_action
radio::tests::checked_and_disabled_radios_are_inert
radio::tests::pointer_and_keyboard_activation_fire_once
radio::tests::semantic_root_styles_follow_radio_priority
radio::tests::semantic_state_styles_are_available_to_applications
```

</details>

<details><summary>radio_group (6)</summary>

```text
radio_group::tests::a_horizontal_group_uses_all_four_arrows
radio_group::tests::arrows_move_check_skip_disabled_radios_and_wrap
radio_group::tests::left_and_right_follow_the_global_rtl_direction
radio_group::tests::only_one_radio_is_a_tab_stop
radio_group::tests::tab_enters_on_the_checked_radio_and_leaves_with_one_press
radio_group::tests::without_a_checked_radio_the_first_enabled_radio_is_the_stop
```

</details>

<details><summary>reduce_motion (13)</summary>

```text
reduce_motion::tests::a_flag_the_application_set_before_the_first_reading_is_kept
reduce_motion::tests::a_system_preference_for_reduced_motion_sets_the_flag
reduce_motion::tests::an_explicit_same_value_override_survives_system_changes
reduce_motion::tests::an_override_before_the_first_reading_is_explicit_even_when_false
reduce_motion::tests::an_unknown_system_preference_leaves_the_flag_alone
reduce_motion::tests::clearing_an_override_restores_the_latest_system_reading
reduce_motion::tests::clearing_can_resume_after_a_legacy_direct_override
reduce_motion::tests::clearing_without_a_system_reading_keeps_the_flag_until_one_arrives
reduce_motion::tests::repeated_clears_and_later_readings_respect_the_current_owner
reduce_motion::tests::the_application_can_change_its_explicit_override_without_yielding_ownership
reduce_motion::tests::the_system_drives_the_flag_until_the_application_sets_it
reduce_motion::tests::the_test_scheduler_is_never_asked_for_the_platform_preference
reduce_motion::tests::unknown_readings_preserve_the_last_known_system_preference
```

</details>

<details><summary>resizable (29)</summary>

```text
resizable::resize_handle::tests::a_callers_listeners_reach_the_band
resizable::resize_handle::tests::a_hugging_handle_draws_its_line_on_the_seam
resizable::resize_handle::tests::a_hugging_handle_paints_beneath_a_popover_deferred_before_it
resizable::resize_handle::tests::a_listener_writes_its_progress_back_into_the_stored_state
resizable::resize_handle::tests::a_projected_handle_still_wins
resizable::resize_handle::tests::a_renderer_is_told_the_edge_a_handle_hugs
resizable::resize_handle::tests::an_unprojected_handle_resolves_from_the_theme_tokens
resizable::resize_handle::tests::only_a_held_handle_is_active
resizable::resize_handle::tests::resize_handle_focus_guard_respects_top_hitbox_and_adjacent_controls
resizable::resize_handle::tests::setting_the_state_it_already_has_asks_for_no_repaint
resizable::tests::a_covered_handle_stays_idle
resizable::tests::a_group_size_binds_the_cross_axis
resizable::tests::a_handle_reports_the_press_and_the_drag_to_its_renderer
resizable::tests::caller_owned_state_settles_on_the_same_frame
resizable::tests::cancelled_drag_does_not_reuse_the_painted_index
resizable::tests::clearing_mid_drag_stops_resizing
resizable::tests::dragging_before_the_next_paint_resizes_and_emits_once
resizable::tests::dragging_the_handle_resizes_and_emits_once
resizable::tests::dynamic_panel_lifecycle_is_owned_by_resizable_state
resizable::tests::fixed_panel_keeps_its_size_across_a_container_resize
resizable::tests::group_measures_panels_and_programmatic_resize_uses_drag_rules
resizable::tests::hiding_a_panel_preserves_its_slot_and_preferred_size
resizable::tests::initial_drag_move_resizes_horizontal_panel_immediately
resizable::tests::initial_drag_move_resizes_vertical_panel_immediately
resizable::tests::mixed_sizing_is_stable_between_resize_and_followup_frame
resizable::tests::panel_made_fixed_in_place_keeps_its_size_across_a_container_resize
resizable::tests::redrawing_panels_where_they_were_leaves_their_readers_retained
resizable::tests::resizing_uses_measured_sizes_and_respects_both_limits
resizable::tests::stopping_the_drag_ends_resizing
```

</details>

<details><summary>root (8)</summary>

```text
root::tests::focus_trap_search_ends_at_a_short_cycle_on_its_container
root::tests::focus_trap_without_tab_stops_keeps_its_container_focused
root::tests::focus_trap_wraps_backward_past_more_than_100_background_stops
root::tests::focus_trap_wraps_forward_past_more_than_100_background_stops
root::tests::inactive_focus_trap_does_not_capture_background_navigation
root::tests::nested_traps::nested_traps_keep_the_innermost_scope_across_close_and_reopen
root::tests::plugin_registration_is_idempotent_and_state_is_per_window
root::tests::size_full_view_fills_window_height
```

</details>

<details><summary>scroll_bounce (28)</summary>

```text
scroll_bounce::tests::a_disabled_inner_area_still_keeps_its_scroll
scroll_bounce::tests::a_gesture_from_rest_adopts_the_current_extent
scroll_bounce::tests::deliberate_drag_after_catching_momentum_can_fling
scroll_bounce::tests::diagonal_wobble_stays_with_the_stretch
scroll_bounce::tests::disabled_and_reduced_motion_leave_the_viewport_fixed
scroll_bounce::tests::fractional_wheel_input_keeps_scrolling_deep_in_a_long_list
scroll_bounce::tests::grabbing_the_spring_does_not_jump
scroll_bounce::tests::list_reverse_drag_preserves_events_before_the_next_frame
scroll_bounce::tests::list_stretches_only_the_distance_past_either_edge
scroll_bounce::tests::motion_builder_configures_tracking_and_response
scroll_bounce::tests::ordinary_mouse_wheel_keeps_the_shared_viewport_undisplaced
scroll_bounce::tests::phaseless_wheel_bounces_again_only_after_a_pause
scroll_bounce::tests::phaseless_wheel_scrolls_back_right_after_bouncing
scroll_bounce::tests::regrabbing_a_displaced_edge_keeps_its_extent
scroll_bounce::tests::resistance_and_reverse_preserve_unconsumed_distance
scroll_bounce::tests::response_scales_the_return_and_zero_snaps
scroll_bounce::tests::return_keeps_a_visible_tail_after_a_quarter_second
scroll_bounce::tests::reverse_drag_consumes_stretch_before_scrolling_content
scroll_bounce::tests::short_catch_release_still_stretches_past_the_edge
scroll_bounce::tests::spring_has_the_same_trajectory_at_60_and_120_hz
scroll_bounce::tests::spring_settles_without_crossing_the_boundary
scroll_bounce::tests::the_innermost_area_takes_the_whole_gesture
scroll_bounce::tests::tiny_drag_catching_momentum_does_not_start_a_reverse_fling
scroll_bounce::tests::touch_release_ignores_momentum_until_a_new_touch_takes_over
scroll_bounce::tests::tracking_scales_the_first_stretch
scroll_bounce::tests::trackpad_direction_change_between_frames_does_not_bounce_in_the_middle
scroll_bounce::tests::trackpad_release_between_frames_does_not_bounce_in_the_middle
scroll_bounce::tests::wheel_scrolling_interrupts_the_shared_return
```

</details>

<details><summary>scrollable_mask (21)</summary>

```text
scrollable_mask::tests::corner_notch_paths_build_for_every_corner
scrollable_mask::tests::horizontal_mask_keeps_axis_lock_within_a_gesture
scrollable_mask::tests::horizontal_mask_releases_axis_lock_on_a_strong_turn
scrollable_mask::tests::horizontal_scroll_area_claims_only_steps_that_move
scrollable_mask::tests::horizontal_scroll_area_covers_viewport_after_scrolled
scrollable_mask::tests::horizontal_scroll_area_ignores_vertical_wheel
scrollable_mask::tests::horizontal_scroll_area_ignores_wheel_when_occluded
scrollable_mask::tests::horizontal_scroll_area_in_list_bubbles_vertical_dominant_wheel
scrollable_mask::tests::horizontal_scroll_area_in_list_keeps_horizontal_dominant_wheel
scrollable_mask::tests::horizontal_scroll_area_that_fits_bubbles_horizontal_dominant_wheel
scrollable_mask::tests::horizontal_scroll_area_traps_wheel_at_edge
scrollable_mask::tests::horizontal_scroll_area_uses_horizontal_wheel
scrollable_mask::tests::vertical_mask_bubbles_when_no_overflow
scrollable_mask::tests::vertical_mask_chains_to_the_ancestor_at_the_edge
scrollable_mask::tests::vertical_mask_consumes_wheel_when_scrollable
scrollable_mask::tests::vertical_mask_contains_wheel_inside_the_list
scrollable_mask::tests::vertical_mask_hands_off_to_parent_at_edge
scrollable_mask::tests::vertical_mask_ignores_transient_overscroll
scrollable_mask::tests::vertical_mask_in_list_consumes_wheel_when_scrollable
scrollable_mask::tests::vertical_wheel_leaves_trackpads_and_horizontal_wheels_to_the_scroller
scrollable_mask::tests::vertical_wheel_scrolls_the_strip_and_then_the_parent
```

</details>

<details><summary>scrollbar (49)</summary>

```text
scrollbar::tests::a_press_on_an_element_over_the_track_is_left_to_it
scrollbar::tests::a_styled_thumb_still_beats_the_theme_derived_default
scrollbar::tests::a_zero_duration_settles_a_transition_already_in_flight
scrollbar::tests::active_visibility_adopts_a_changed_entrance_policy
scrollbar::tests::always_hover_drag_and_recent_scroll_request_visibility
scrollbar::tests::auto_hide_modes_use_a_six_pixel_resting_thumb
scrollbar::tests::base_ships_no_motion_of_its_own
scrollbar::tests::drag_notifications_are_throttled_and_deliver_the_latest_offset
scrollbar::tests::entrance_fades_linearly_while_position_eases_out
scrollbar::tests::every_mode_expands_only_for_thumb_hover
scrollbar::tests::explicit_viewport_bounds_override_handle_bounds
scrollbar::tests::fade_entrance_snaps_position_and_animates_opacity
scrollbar::tests::full_track_thumb_does_not_reset_the_scroll_offset
scrollbar::tests::hidden_hover_scrollbar_ignores_thumb_drag
scrollbar::tests::hidden_hover_scrollbar_ignores_track_click
scrollbar::tests::hidden_scrolling_mode_does_not_track_thumb_hover
scrollbar::tests::horizontal_track_click_updates_horizontal_offset
scrollbar::tests::horizontal_viewport_excludes_fixed_content_without_changing_scroll_extent
scrollbar::tests::hover_mode_slides_only_when_the_thumb_is_hovered
scrollbar::tests::hovering_an_element_over_a_hover_scrollbar_does_not_reveal_it
scrollbar::tests::hovering_reveals_scrollbar_for_track_interaction
scrollbar::tests::idle_boundary_starts_the_exit_without_a_jump
scrollbar::tests::instance_styles_override_theme_scrollbar_defaults
scrollbar::tests::layout_viewport_uses_current_element_bounds
scrollbar::tests::leaving_hover_starts_a_fresh_idle_hold
scrollbar::tests::left_placement_puts_the_vertical_track_and_thumb_on_the_left_edge
scrollbar::tests::left_placement_starts_the_horizontal_track_after_the_vertical_one
scrollbar::tests::motionless_base_snaps_every_transition
scrollbar::tests::no_overflow_has_no_interactive_track
scrollbar::tests::only_the_primary_button_drags_or_jumps
scrollbar::tests::reduced_motion_snaps_thumb_expansion
scrollbar::tests::repeated_touch_and_mouse_drags_keep_the_painted_grab_point
scrollbar::tests::the_full_width_is_the_track_or_an_active_thumb_reaching_further
scrollbar::tests::thumb_drag_notifies_handle_start_and_end
scrollbar::tests::thumb_drag_reaches_content_end_when_track_includes_padding
scrollbar::tests::thumb_expansion_animates_in_both_directions
scrollbar::tests::thumb_geometry_maps_content_viewport_to_padded_track
scrollbar::tests::thumb_radius_is_limited_by_its_actual_bounds
scrollbar::tests::top_left_placement_starts_the_horizontal_track_after_the_vertical_one
scrollbar::tests::top_placement_puts_the_horizontal_track_and_thumb_on_the_top_edge
scrollbar::tests::top_right_placement_ends_the_horizontal_track_before_the_vertical_one
scrollbar::tests::touch_thumb_drag_moves_down_and_cancel_releases_handle
scrollbar::tests::typed_styles_are_fluent_and_include_geometry
scrollbar::tests::unstyled_thumb_follows_the_theme_rather_than_a_fixed_colour
scrollbar::tests::vertical_track_click_updates_vertical_offset
scrollbar::tests::visibility_animation_reverses_from_current_progress
scrollbar::tests::visibility_animation_uses_direction_specific_curves_and_durations
scrollbar::tests::visibility_translation_moves_toward_the_nearest_edge
scrollbar::tests::visible_scrolling_mode_stays_visible_while_hovered
```

</details>

<details><summary>select (9)</summary>

```text
select::tests::arrows_open_and_transfer_focus_to_content
select::tests::confirm_is_consumed_when_opening_and_accepting
select::tests::confirm_opens_a_closed_select
select::tests::disabled_select_is_not_keyboard_interactive
select::tests::escape_closes_and_restores_trigger_focus
select::tests::every_close_dismisses_before_it_closes
select::tests::projects_application_owned_accessible_state
select::tests::space_in_a_select_search_input_remains_text
select::tests::space_opens_and_confirms_a_non_searchable_select
```

</details>

<details><summary>selectable_text (9)</summary>

```text
selectable_text::tests::a_drag_redraws_the_text_before_the_button_is_released
selectable_text::tests::a_press_on_an_element_marked_keep_text_selection_keeps_it
selectable_text::tests::explicit_handle_constructor_preserves_document_contract
selectable_text::tests::highlighted_text_selects_and_copies_as_plain_text
selectable_text::tests::local_handle_participates_in_window_selection
selectable_text::tests::paint_does_not_resolve_window_selected_text
selectable_text::tests::reveal_reports_the_wrapped_line_and_ignores_invalid_utf8
selectable_text::tests::reveal_runs_once_per_range
selectable_text::tests::wrapped_selection_paints_full_width_middle_lines
```

</details>

<details><summary>sheet (4)</summary>

```text
sheet::tests::escape_uses_the_same_close_order_and_registers_focus_trap
sheet::tests::non_closable_overlay_does_not_request_close
sheet::tests::overlay_close_requests_then_notifies
sheet::tests::pointer_above_the_dismiss_cutoff_is_ignored
```

</details>

<details><summary>slider (31)</summary>

```text
slider::tests::a_continuous_slider_reports_a_usable_step
slider::tests::a_continuous_slider_steps_by_a_hundredth_of_its_range
slider::tests::a_disabled_thumb_marks_its_node_disabled
slider::tests::a_drag_snaps_to_steps_counted_from_min
slider::tests::a_dropped_thumb_stands_at_its_value
slider::tests::a_focused_slider_steps_on_keys_and_reports_each_step
slider::tests::a_right_to_left_slider_grows_from_the_right
slider::tests::a_slider_takes_focus_on_its_own_node
slider::tests::a_zero_step_drags_continuously
slider::tests::accessibility_set_value_moves_the_reported_thumb
slider::tests::accessibility_steps_land_on_the_step_grid
slider::tests::accessibility_steps_move_only_the_stepped_thumb
slider::tests::an_accessibility_step_keeps_a_range
slider::tests::an_accessibility_step_leaves_an_invalid_value_alone
slider::tests::an_accessibility_step_reports_a_change_then_a_release
slider::tests::custom_mapping_clamps_its_inputs_and_outputs
slider::tests::custom_mapping_falls_back_from_non_finite_results
slider::tests::custom_mapping_round_trips_a_value_and_its_position
slider::tests::custom_mapping_tolerates_builder_bounds_in_any_order
slider::tests::dragging_snaps_from_min
slider::tests::keys_map_to_steps
slider::tests::legacy_linear_state_keeps_percentage_and_range_ordering
slider::tests::legacy_logarithmic_state_keeps_mapping
slider::tests::legacy_logarithmic_validation_is_preserved
slider::tests::legacy_value_conversions_and_clamping_are_preserved
slider::tests::logarithmic_mapping_validation_is_preserved
slider::tests::min_can_be_set_above_the_default_max_before_max
slider::tests::pointer_keyboard_and_accessibility_share_the_minimum_step_origin
slider::tests::retained::drawing_a_slider_again_leaves_its_readers_retained
slider::tests::scale_and_mapping_set_the_same_value_mapping
slider::tests::stepping_leaves_an_invalid_value_or_range_alone
```

</details>

<details><summary>state_style (4)</summary>

```text
state_style::tests::an_active_state_overrides_the_instance_style
state_style::tests::instance_style_is_the_baseline_when_no_state_is_active
state_style::tests::later_states_override_earlier_states
state_style::tests::states_only_override_the_fields_they_set
```

</details>

<details><summary>styled (1)</summary>

```text
styled::tests::h_flex_centers_and_v_flex_stretches_on_the_cross_axis
```

</details>

<details><summary>switch (9)</summary>

```text
switch::tests::accessibility_exposes_switch_role_label_and_toggled_state
switch::tests::application_owned_state_styles_are_available
switch::tests::disabled_switch_is_inert_and_blocks_parent_activation
switch::tests::enter_and_space_report_one_native_keyboard_activation_each
switch::tests::pointer_reports_the_next_value_once
switch::tests::semantic_root_styles_follow_switch_priority
switch::tests::thumb_projects_checked_disabled_and_instance_style_priority
switch::tests::track_identity_is_scoped_to_its_switch
switch::tests::track_projects_checked_disabled_and_instance_style_priority
```

</details>

<details><summary>table (3)</summary>

```text
table::tests::row_and_cells_project_accessibility_indices
table::tests::table_forwards_children_instance_style_and_pointer_interaction
table::tests::table_projects_its_accessible_name
```

</details>

<details><summary>tabs (12)</summary>

```text
tabs::tests::exposes_tab_accessibility_state
tabs::tests::fixed_height_tab_centers_ordinary_child_geometry
tabs::tests::keyboard::a_vertical_list_roves_with_up_and_down
tabs::tests::keyboard::arrows_move_focus_skip_disabled_tabs_and_wrap
tabs::tests::keyboard::home_and_end_reach_the_outer_enabled_tabs
tabs::tests::keyboard::horizontal_arrows_follow_the_global_rtl_direction
tabs::tests::keyboard::space_activates_and_focus_survives_the_selection_rerender
tabs::tests::keyboard::tab_enters_on_the_selected_tab_and_leaves_with_one_press
tabs::tests::keyboard::without_a_selection_the_first_enabled_tab_is_the_stop
tabs::tests::pointer_activation_and_disabled_gating_match_tabs
tabs::tests::semantic_styles_preserve_the_legacy_state_priority
tabs::tests::tabs_expose_tab_list_role_and_orientation
```

</details>

<details><summary>text (465)</summary>

```text
text::block_surface_tests::a_new_container_needs_no_new_parse
text::block_surface_tests::a_registered_marker_alone_on_the_first_line_makes_a_surface
text::block_surface_tests::a_surface_writes_markdown_as_its_marker_and_quoted_blocks
text::block_surface_tests::anything_else_parses_as_it_does_without_a_registration
text::block_surface_tests::registered_surfaces_are_part_of_the_parser_configuration
text::document::tests::flow_position_reports_the_previous_heading_or_rule
text::document::tests::flow_position_skips_blocks_that_render_nothing
text::editor_host::tests::atom_decorations_are_painted_for_custom_nodes_and_images
text::editor_host::tests::collect_leaf_geometry_nests_and_restores_on_panic
text::editor_host::tests::decorated_leaves_still_report_geometry
text::editor_host::tests::decorations_are_requested_per_keyed_leaf
text::editor_host::tests::empty_keyed_leaf_has_a_line_box_and_empty_unkeyed_leaf_stays_empty
text::editor_host::tests::geometry_is_an_immutable_snapshot
text::editor_host::tests::image_only_leaf_reports_its_box
text::editor_host::tests::keyed_leaves_report_geometry_and_unkeyed_leaves_do_not
text::editor_host::tests::mixed_flow_hits_land_on_grapheme_boundaries
text::editor_host::tests::mixed_flow_keeps_empty_lines_and_trailing_breaks
text::editor_host::tests::mixed_text_and_atoms_report_boxes
text::editor_host::tests::parse_markdown_matches_text_view_parse
text::editor_host::tests::parse_markdown_reads_what_an_editor_round_trips
text::editor_host::tests::rekeying_cloned_leaves_preserves_each_identity
text::editor_host::tests::render_local_foregrounds_keep_reused_leaf_geometry
text::editor_host::tests::table_and_paragraph_builders_read_back
text::editor_host::tests::wrapped_leaf_maps_indices_and_positions
text::editor_host::tests::wrapped_mixed_leaf_carets_keep_their_line
text::editor_host::tests::wrapped_whole_leaf_carets_keep_their_line
text::editor_seam::tests::with_sink_restores_on_panic
text::format::html5minify::tests::test_omit_tags
text::format::html5minify::tests::test_write_collapse_whitespace
text::format::html::tests::test_br_breaks_the_line_where_it_stands
text::format::html::tests::test_br_that_ends_inline_markup
text::format::html::tests::test_cleanup_html
text::format::html::tests::test_image
text::format::html::tests::test_keep_spaces
text::format::html::tests::test_literal_trailing_line_feeds_are_preserved
text::format::html::tests::test_mark
text::format::html::tests::test_pre_is_a_code_block
text::format::html::tests::test_pre_keeps_whitespace_in_nested_elements
text::format::html::tests::test_pre_lang
text::format::html::tests::test_pre_text_stays_text
text::format::html::tests::test_trailing_breaks_at_text_block_boundaries
text::format::html::tests::test_trim_text
text::format::html::tests::test_value_to_length
text::format::markdown::tests::block_math_parses_as_a_block_and_falls_back_to_a_code_block
text::format::markdown::tests::claimed_inline_math_survives_prose_flattening
text::format::markdown::tests::custom_block_parser_converts_ticker_syntax_to_custom_node
text::format::markdown::tests::custom_block_plugin_registers_parser_and_renderer
text::format::markdown::tests::fenced_yaml_remains_a_code_block
text::format::markdown::tests::inline_extensions_preserve_nodes_inside_marks_and_global_source_ranges
text::format::markdown::tests::inline_html_formatting_tags_pair_across_siblings
text::format::markdown::tests::inline_html_mark_applies_highlight_colors
text::format::markdown::tests::inline_math_is_enabled_by_default_and_respects_code_and_escapes
text::format::markdown::tests::inline_object_markdown_roundtrip_preserves_nested_emphasis
text::format::markdown::tests::inline_parser_without_metadata_falls_back_to_original_source
text::format::markdown::tests::non_mapping_yaml_frontmatter_falls_back_to_code_block
text::format::markdown::tests::parser_panic_falls_back_to_plain_text
text::format::markdown::tests::raw_html_off_keeps_html_as_text
text::format::markdown::tests::selected_source_range_crosses_style_boundaries
text::format::markdown::tests::selected_source_range_does_not_borrow_an_escape_from_the_previous_node
text::format::markdown::tests::selected_source_range_does_not_shift_a_hard_break_after_an_escape
text::format::markdown::tests::selected_source_range_drops_the_space_after_a_break
text::format::markdown::tests::selected_source_range_excludes_an_unreached_inline_image
text::format::markdown::tests::selected_source_range_excludes_closing_fence_candidate
text::format::markdown::tests::selected_source_range_includes_a_leading_inline_image
text::format::markdown::tests::selected_source_range_includes_a_trailing_inline_image
text::format::markdown::tests::selected_source_range_includes_an_enclosed_inline_image
text::format::markdown::tests::selected_source_range_includes_consecutive_inline_images
text::format::markdown::tests::selected_source_range_keeps_inline_code_escapes_literal
text::format::markdown::tests::selected_source_range_maps_after_an_escaped_backslash
text::format::markdown::tests::selected_source_range_maps_around_named_and_numeric_entities
text::format::markdown::tests::selected_source_range_maps_cjk_joined_across_a_soft_break
text::format::markdown::tests::selected_source_range_maps_decoded_entity_to_its_source_syntax
text::format::markdown::tests::selected_source_range_maps_each_literal_backslash_in_fenced_code
text::format::markdown::tests::selected_source_range_maps_fenced_code_body_after_matching_info_string
text::format::markdown::tests::selected_source_range_maps_fenced_code_nested_in_a_blockquote
text::format::markdown::tests::selected_source_range_maps_fenced_code_nested_in_a_list
text::format::markdown::tests::selected_source_range_maps_fenced_code_with_blank_lines_and_repeated_text
text::format::markdown::tests::selected_source_range_maps_footnote_reference_syntax
text::format::markdown::tests::selected_source_range_maps_indented_code_content
text::format::markdown::tests::selected_source_range_maps_inline_code_delimiters_and_boundaries
text::format::markdown::tests::selected_source_range_maps_inline_code_in_merged_styled_node
text::format::markdown::tests::selected_source_range_maps_literal_backslashes_in_indented_code
text::format::markdown::tests::selected_source_range_maps_literal_backslashes_in_nested_fences
text::format::markdown::tests::selected_source_range_maps_math_block_body
text::format::markdown::tests::selected_source_range_maps_mdx_flow_expression_body
text::format::markdown::tests::selected_source_range_maps_mdx_text_expression_body
text::format::markdown::tests::selected_source_range_maps_multiline_indented_code
text::format::markdown::tests::selected_source_range_maps_partial_styled_text
text::format::markdown::tests::selected_source_range_maps_soft_breaks_with_source_prefixes
text::format::markdown::tests::selected_source_range_maps_soft_breaks_with_trailing_spaces_and_crlf
text::format::markdown::tests::selected_source_range_maps_text_after_an_escape_character_for_character
text::format::markdown::tests::selected_source_range_maps_the_whole_markdown_escape
text::format::markdown::tests::selected_source_range_rejects_mapped_block_plus_unmappable_entity
text::format::markdown::tests::selected_source_range_survives_a_dropped_comment
text::format::markdown::tests::selected_source_range_survives_a_folded_space_run
text::format::markdown::tests::selected_source_range_uses_the_selected_identical_styled_occurrence
text::format::markdown::tests::soft_break_between_cjk_characters_joins_without_a_space
text::format::markdown::tests::source_alignment_compacts_long_whitespace_runs
text::format::markdown::tests::source_alignment_keeps_soft_breaks_and_entities_atomic
text::format::markdown::tests::source_alignment_parses_long_text_and_code_without_selection
text::format::markdown::tests::source_alignment_preserves_multiline_code_and_final_newline
text::format::markdown::tests::source_alignment_resumes_after_unmapped_characters
text::format::markdown::tests::source_segments_compact_contiguous_one_to_one_mappings
text::format::markdown::tests::source_segments_keep_an_entity_as_long_as_its_characters_atomic
text::format::markdown::tests::source_segments_keep_non_linear_mappings_atomic
text::format::markdown::tests::sparse_table_cell_count_tracks_source_cells
text::format::markdown::tests::table_rows_keep_missing_cells_implicit
text::format::markdown::tests::task_marker_is_the_bracketed_check_wherever_the_item_text_starts
text::format::markdown::tests::test_hard_break_renders_newline
text::format::markdown::tests::test_inline_html_image_stays_in_markdown_paragraph
text::format::markdown::tests::test_inline_html_image_without_size_stays_in_markdown_paragraph
text::format::markdown::tests::test_nested_emphasis_merges_text_marks
text::format::markdown::tests::test_reference_image_definition_lookup
text::format::markdown::tests::test_reference_images
text::format::markdown::tests::test_soft_break_reflows_to_space
text::format::markdown::tests::test_soft_break_reflows_while_hard_break_survives
text::format::markdown::tests::unclaimed_inline_math_keeps_its_literal_source
text::format::markdown::tests::unclaimed_inline_math_parses_its_span_as_prose
text::format::markdown::tests::white_space_folds_do_not_reach_into_a_code_span
text::format::markdown::tests::white_space_folds_like_html
text::format::markdown::tests::yaml_frontmatter_is_disabled_by_default
text::inline::fade_highlights_tests::fades_explicit_decoration_colors_with_the_text
text::inline::fade_highlights_tests::fades_inline_code_style_background_and_border
text::inline::fade_highlights_tests::fades_text_and_background_only_inside_the_range
text::inline::fade_highlights_tests::no_fades_leave_highlights_untouched
text::inline::line_bounds_tests::row_walk_matches_the_character_walk
text::inline::link_hover_tests::a_changed_hover_asks_for_a_new_layout_once
text::inline::link_hover_tests::only_the_hovered_link_takes_the_hover_color
text::inline::range_highlight_tests::a_highlight_starting_a_wrapped_row_paints_only_that_row
text::inline::range_highlight_tests::highlights_after_a_hard_line_break_start_on_its_row
text::inline::range_highlight_tests::highlights_follow_centered_and_right_aligned_rows
text::inline::range_highlight_tests::selection_preserves_spaces_and_skips_empty_rows
text::inline::range_highlight_tests::text_rows_extent_matches_the_character_walk
text::inline::retained_layout_tests::a_background_drop_releases_layouts_without_another_hand_over
text::inline::retained_layout_tests::a_sweep_on_another_thread_leaves_this_threads_dead_layouts_to_it
text::inline::retained_layout_tests::closing_the_last_text_view_releases_its_layouts
text::inline::retained_layout_tests::dropping_a_text_view_releases_its_layouts
text::inline::retained_layout_tests::inline_flow_fragments_keep_their_layouts_across_frames
text::inline::retained_layout_tests::live_layouts_above_the_old_threshold_do_not_trigger_sweeps
text::inline::retained_layout_tests::shortening_an_inline_flow_releases_obsolete_fragment_layouts
text::inline::retained_layout_tests::the_same_paragraph_rendered_twice_in_a_frame_keeps_one_layout_and_paints_both
text::inline::row_selection_tests::dragging_across_a_row_selects_its_first_character
text::inline::tests::combine_highlights_cuts_a_bold_span_at_the_code_boundary
text::inline::tests::range_boxes_cover_a_glyph_drawing_part_of_the_range
text::inline::tests::range_boxes_follow_right_to_left_glyphs
text::inline::tests::range_boxes_join_the_glyphs_of_a_range_on_each_row
text::inline::tests::rows_align_the_way_gpui_paints_them
text::inline::tests::test_point_in_text_selection
text::inline::tests::test_point_in_text_selection_reversed_drag_direction
text::inline::tests::test_point_in_text_selection_same_visual_line_with_different_y
text::inline::tests::test_point_in_text_selection_same_visual_line_with_reversed_y
text::inline::tests::text_runs_shape_a_code_highlight_in_its_font_family
text::inline_flow::tests::a_flow_keeps_the_widths_it_used_last
text::inline_flow::tests::a_line_cut_short_for_the_wrapper_breaks_where_the_whole_rest_does
text::inline_flow::tests::a_paragraph_with_an_object_wraps_like_plain_text_when_kerned
text::inline_flow::tests::a_period_or_space_after_inline_code_as_wide_as_the_line_stays_on_it
text::inline_flow::tests::a_word_that_fits_once_kerned_stays_on_the_line
text::inline_flow::tests::a_wrapped_line_costs_what_is_on_it
text::inline_flow::tests::atomic_objects_wrap_and_share_a_baseline_at_multiple_font_sizes
text::inline_flow::tests::frames::a_flow_is_laid_out_again_at_another_width
text::inline_flow::tests::frames::a_flow_is_laid_out_again_when_its_text_changes
text::inline_flow::tests::frames::a_flow_shown_twice_is_not_laid_out_again
text::inline_flow::tests::frames::a_flow_that_shrinks_to_its_text_is_not_laid_out_again
text::inline_flow::tests::frames::an_unchanged_flow_is_not_laid_out_again
text::inline_flow::tests::inline_code_line_is_as_tall_as_a_plain_line_when_glyphs_overflow_it
text::inline_flow::tests::inline_code_near_the_wrap_width_does_not_overflow_the_flow
text::inline_flow::tests::inline_code_size_is_relative_and_uses_the_native_body_baseline
text::inline_flow::tests::inline_code_style_keeps_equal_size_prose_separate_and_measures_its_box
text::inline_flow::tests::inline_image_before_it_loads_keeps_a_compact_square
text::inline_flow::tests::inline_image_wider_than_the_wrap_is_narrowed_to_it
text::inline_flow::tests::inline_image_without_explicit_size_is_drawn_at_its_intrinsic_size
text::inline_flow::tests::long_inline_code_word_fills_each_line
text::inline_flow::tests::long_inline_code_wraps_in_mixed_flow
text::inline_object::tests::atomic_wrapper_does_not_mislabel_native_controls_as_images
text::inline_object::tests::invalid_baseline_uses_text_fallback_and_zero_width_remains_finite
text::inline_object::tests::native_padding_and_fixed_size_are_measured_without_fake_scaling
text::inline_virtual_tests::inline_virtual_font_and_rem_zoom_remeasure_offscreen_blocks
text::inline_virtual_tests::inline_virtual_resource_growth_remeasures_all_blocks_and_preserves_copy
text::node::tests::a_new_highlighter_replaces_styles_instead_of_reusing_the_cache
text::node::tests::a_paragraph_of_several_images_is_an_inline_flow
text::node::tests::a_selection_in_one_table_cell_copies_only_that_cell
text::node::tests::block_plugin_empty_endpoint_suppresses_virtualized_copy_fallback
text::node::tests::block_plugin_geometry_selects_whole_blocks_in_both_drag_directions
text::node::tests::block_plugin_selection_copies_both_formats_and_clears_synchronously
text::node::tests::block_surface_typography_reaches_nested_table_measurement
text::node::tests::blockquote_selected_source_prefixes_gt
text::node::tests::blockquote_typography_reaches_nested_table_measurement
text::node::tests::cloned_table_keeps_cached_table_data
text::node::tests::code_block_equality_includes_code_content
text::node::tests::code_block_highlights_are_cached_by_highlighter_identity
text::node::tests::code_block_selected_source_without_lang
text::node::tests::code_block_selected_source_wraps_in_fence_with_lang
text::node::tests::consecutive_inline_objects_copy_atomically_without_neighboring_text
text::node::tests::custom_inline_inherits_marks_and_resolves_link_references
text::node::tests::document_selected_source_drops_unenclosed_image
text::node::tests::document_selected_source_includes_enclosed_image
text::node::tests::document_selected_source_joins_blocks_with_blank_line
text::node::tests::document_selected_source_slices_covered_blocks_from_the_source
text::node::tests::heading_selected_source_prefixes_hashes
text::node::tests::host_foregrounds_follow_the_render_context_without_entering_the_paragraph_cache
text::node::tests::host_foregrounds_override_mixed_links_and_preserve_atom_byte_coordinates
text::node::tests::inline_flow_cache_follows_style_theme_and_links
text::node::tests::inline_flow_items_share_the_cached_highlights_and_links
text::node::tests::inline_flow_text_is_kept_between_frames_and_layered_per_frame
text::node::tests::link_hook_replaces_or_drops_links_and_the_cache_follows_it
text::node::tests::mark_sets_a_readable_text_color_with_its_background
text::node::tests::marks_round_trip_through_reconstruction
text::node::tests::nested_list_selected_source_indents_sublists
text::node::tests::ordered_list_selected_source_preserves_nested_starts_and_continuations
text::node::tests::ordered_list_selected_source_preserves_start
text::node::tests::paragraph_highlight_builders_merge_each_mark_once
text::node::tests::paragraph_highlights_preserve_overlaps_and_utf8_boundaries
text::node::tests::paragraph_selected_source_maps_partial_selection_across_runs
text::node::tests::paragraph_selected_source_matches_text_when_no_marks
text::node::tests::reconstruct_markdown_emits_unmarked_text_verbatim
text::node::tests::reconstruct_markdown_handles_code_italic_strike_link
text::node::tests::reconstruct_markdown_nested_bold_italic
text::node::tests::reconstruct_markdown_wraps_marked_runs
text::node::tests::selected_inline_object_interleaves_runs_and_preserves_enclosing_mark
text::node::tests::selected_inline_objects_coalesce_surrounding_emphasis
text::node::tests::source_across_styles_copies_plain_text_within_one_style
text::node::tests::source_across_styles_drops_the_markup_of_a_single_block
text::node::tests::source_across_styles_drops_the_url_of_a_link_selected_alone
text::node::tests::source_across_styles_keeps_the_source_across_blocks
text::node::tests::source_across_styles_keeps_the_source_of_an_inline_object
text::node::tests::table_column_of_an_image_cell_fits_the_image_width
text::node::tests::table_column_of_inline_code_cells_fits_the_mono_width
text::node::tests::table_column_uses_prepared_inline_metrics_after_resource_update
text::node::tests::table_columns_cache_is_rebuilt_for_reparsed_tables
text::node::tests::table_columns_cache_preserves_plain_widths_and_clones
text::node::tests::table_columns_cache_tracks_typography
text::node::tests::table_data_handles_tables_without_rows
text::node::tests::table_data_snapshots_plain_cells_and_markdown
text::node::tests::table_selected_source_pipes_cells_with_alignment_row
text::node::tests::table_to_markdown_escapes_pipes_and_keeps_inline_marks
text::node::tests::table_to_markdown_keeps_outer_pipes_for_a_single_column
text::node::tests::table_to_markdown_pipes_cells_with_alignment_row
text::node::tests::task_list_selected_source_restores_checkboxes
text::node::tests::test_image_node_source
text::node::tests::translucent_mark_cache_tracks_theme_background
text::node::tests::unordered_list_selected_source_prefixes_dash
text::range_highlight::tests::a_character_converts_when_any_of_its_source_is_in_the_range
text::range_highlight::tests::a_decoded_entity_converts_only_as_a_whole
text::range_highlight::tests::a_position_in_an_inline_object_moves_onto_text
text::range_highlight::tests::a_range_across_blocks_holds_the_separators_between_them
text::range_highlight::tests::an_image_between_texts_keeps_the_range_contiguous
text::range_highlight::tests::append_remapping_does_not_build_a_table_row_index
text::range_highlight::tests::code_blocks_convert_their_body
text::range_highlight::tests::custom_blocks_convert_whole
text::range_highlight::tests::delimiters_in_a_range_add_nothing
text::range_highlight::tests::fenced_code_backslashes_convert_individually
text::range_highlight::tests::html_text_converts_nothing
text::range_highlight::tests::literal_code_escapes_convert_individually
text::range_highlight::tests::long_and_wide_tables_remap_highlights_by_whole_rows
text::range_highlight::tests::multibyte_text_converts_on_character_boundaries
text::range_highlight::tests::range_highlight_requires_a_background
text::range_highlight::tests::ranges_that_are_not_ranges_of_the_source_convert_to_none
text::range_highlight::tests::repeated_text_converts_to_the_occurrence_addressed
text::range_highlight::tests::selections_round_trip_through_source_ranges
text::range_highlight::tests::source_rendering_nothing_converts_to_none
text::range_highlight::tests::table_row_index_finds_nested_tables_without_crossing_between_them
text::range_highlight::tests::table_row_index_keeps_empty_cells_in_their_row
text::selection::tests::test_char_type_from_char
text::selection::tests::test_word_range_at
text::state::tests::a_parse_from_before_a_replacement_is_discarded
text::state::tests::accessibility_text_follows_the_rendered_text
text::state::tests::append_merged_into_async_replace_remains_a_replacement
text::state::tests::async_full_replace_then_push_str_preserves_complete_source
text::state::tests::element_text_of_the_same_string_is_not_compared_again
text::state::tests::full_parse_coalesced_with_append_preserves_new_select_all
text::state::tests::html_push_str_keeps_earlier_blocks
text::state::tests::inline_source_ranges_follow_streamed_tail_reparsing
text::state::tests::large_markdown_and_html_full_replacements_wait_for_background_executor
text::state::tests::parse_ack::acknowledging_a_parse_leaves_its_readers_retained
text::state::tests::parser_revision_reparses_same_name_inline_configuration
text::state::tests::range_highlights::a_background_parse_converts_once_it_lands
text::state::tests::range_highlights::a_dragged_selection_highlights_through_its_source_range
text::state::tests::range_highlights::a_full_parse_merged_with_an_append_compares_every_block
text::state::tests::range_highlights::a_full_update_before_an_append_drops_replaced_highlights
text::state::tests::range_highlights::a_highlight_follows_its_block_past_an_earlier_edit
text::state::tests::range_highlights::a_later_highlight_paints_over_an_earlier_one
text::state::tests::range_highlights::a_match_across_marks_paints_in_its_paragraph
text::state::tests::range_highlights::a_range_across_blocks_skips_the_separator
text::state::tests::range_highlights::a_snapshot_converts_against_its_own_source
text::state::tests::range_highlights::an_append_after_a_full_update_compares_every_block
text::state::tests::range_highlights::an_edit_in_an_earlier_block_keeps_later_highlights
text::state::tests::range_highlights::appended_blocks_convert_at_their_place_in_the_whole_source
text::state::tests::range_highlights::appending_a_copy_of_the_last_block_keeps_the_highlight_on_it
text::state::tests::range_highlights::clear_range_highlights_removes_them
text::state::tests::range_highlights::deleting_a_table_row_drops_highlights_in_the_rows_it_moves
text::state::tests::range_highlights::highlights_paint_across_inline_code_tables_and_code_blocks
text::state::tests::range_highlights::html_text_is_unsupported
text::state::tests::range_highlights::html_views_convert_no_source
text::state::tests::range_highlights::inline_objects_are_skipped
text::state::tests::range_highlights::inline_objects_convert_whole_and_stay_unpainted
text::state::tests::range_highlights::invalid_ranges_reject_the_whole_set
text::state::tests::range_highlights::push_str_drops_highlights_of_a_leaf_that_is_gone
text::state::tests::range_highlights::push_str_keeps_a_block_whose_text_is_unchanged
text::state::tests::range_highlights::push_str_keeps_earlier_blocks_and_clips_the_changed_tail
text::state::tests::range_highlights::rendered_text_is_the_plain_copy_text
text::state::tests::range_highlights::reparsing_unchanged_text_keeps_highlights
text::state::tests::range_highlights::repeated_text_maps_to_the_occurrence_addressed
text::state::tests::range_highlights::replacing_text_drops_highlights_only_where_it_changed
text::state::tests::range_highlights::select_all_converts_to_every_rendered_character
text::state::tests::range_highlights::source_ranges_highlight_the_text_rendered_from_them
text::state::tests::range_highlights::streaming_table_rows_keeps_the_highlights_of_earlier_rows
text::state::tests::range_highlights::streaming_through_set_text_keeps_highlights
text::state::tests::range_highlights::table_cells_and_code_blocks_are_leaves
text::state::tests::range_highlights::text_outside_every_block_is_left_unpainted
text::state::tests::reveal_range::a_clamped_view_does_not_reveal
text::state::tests::reveal_range::a_line_of_an_inline_flow_counts_as_shown_once_scrolled_to
text::state::tests::reveal_range::a_position_after_the_last_character_reveals_its_line
text::state::tests::reveal_range::a_range_starting_on_a_line_break_in_an_inline_flow_reveals_the_next_line
text::state::tests::reveal_range::a_range_starting_on_a_line_break_reveals_the_next_line
text::state::tests::reveal_range::a_reveal_follows_its_text_past_an_edit_before_it
text::state::tests::reveal_range::a_reveal_is_dropped_when_its_text_before_it_changes
text::state::tests::reveal_range::a_reveal_not_carried_out_in_time_is_dropped
text::state::tests::reveal_range::a_reveal_that_cannot_be_shown_gives_up
text::state::tests::reveal_range::a_scrollable_view_scrolls_to_a_line_inside_a_long_paragraph
text::state::tests::reveal_range::a_scrollable_view_scrolls_to_an_offscreen_block
text::state::tests::reveal_range::an_append_adding_blocks_keeps_the_scroll_position
text::state::tests::reveal_range::an_empty_range_reveals_its_line
text::state::tests::reveal_range::an_empty_view_has_nothing_to_reveal
text::state::tests::reveal_range::an_enclosing_list_scrolls_to_a_line_of_a_fit_content_view
text::state::tests::reveal_range::malformed_ranges_and_html_views_are_rejected
text::state::tests::reveal_range::on_reveal_scrolls_a_container_that_ignores_scroll_requests
text::state::tests::reveal_range::revealing_a_visible_block_does_not_scroll
text::state::tests::reveal_range::revealing_a_visible_line_does_not_scroll
text::state::tests::reveal_range::text_outside_every_block_reveals_its_block
text::state::tests::reveal_range::the_end_of_a_block_above_reveals_its_last_line
text::state::tests::reveal_range::the_end_of_the_text_and_its_separators_reveal_the_last_line
text::state::tests::select_all_in_source_format_returns_source
text::state::tests::select_all_returns_rendered_text
text::state::tests::selected_source_range_keeps_global_offsets_after_incremental_tail_parse
text::state::tests::selected_source_range_returns_full_markdown_source_for_select_all
text::state::tests::selected_source_range_returns_none_for_html
text::state::tests::set_markdown_extensions_reparses_existing_text
text::state::tests::set_text_extending_after_a_parse_error_parses_it_again
text::state::tests::set_text_extending_html_parses_it_again
text::state::tests::set_text_extending_markdown_appends_and_keeps_selection
text::state::tests::set_text_streaming_markdown_matches_a_full_parse
text::state::tests::set_text_then_push_str_appends_to_replaced_content
text::state::tests::small_full_replace_parses_before_background_executor_runs
text::state::tests::stream_commits_a_parse_that_a_newer_chunk_overtook
text::state::tests::stream_fade::a_fade_repaints_on_a_timer_until_nothing_fades
text::state::tests::stream_fade::a_new_paragraph_fades_as_a_whole
text::state::tests::stream_fade::code_block_text_fades_by_block
text::state::tests::stream_fade::completed_markup_refades_from_the_divergence
text::state::tests::stream_fade::overtaken_parse_preserves_a_remaining_blocks_fade
text::state::tests::stream_fade::overtaken_parse_preserves_the_remaining_chunks_fade
text::state::tests::stream_fade::push_str_fades_only_the_appended_text
text::state::tests::stream_fade::reduced_motion_drops_the_fade
text::state::tests::stream_fade::set_text_extending_the_text_fades_like_push_str
text::state::tests::stream_fade::set_text_replacing_the_text_shows_it_at_once
text::state::tests::stream_fade::table_cells_fade_by_ordinal
text::state::tests::stream_fade::without_stagger_an_update_fades_as_one_chunk
text::state::tests::stream_fade::words_of_one_update_start_one_after_another
text::state::tests::stream_fade::zero_duration_records_nothing
text::state::tests::streamed_ordered_list_continuation_preserves_start
text::state::tests::update_future_yields_before_coalescing_all_queued_updates
text::state::tests::update_options_merge_keeps_latest_full_text
text::stream_fade::tests::an_update_too_large_to_light_up_in_one_fade_fades_as_one_chunk
text::stream_fade::tests::common_prefix_spans_chunk_boundaries
text::stream_fade::tests::fade_units_are_words_with_their_trailing_space
text::stream_fade::tests::fade_units_split_cjk_by_character
text::stream_fade::tests::prefix_never_splits_a_character
text::stream_fade::tests::stagger_holds_while_the_update_lights_up_within_one_fade
text::style::tests::a_hovered_link_keeps_the_link_color_until_given_its_own
text::style::tests::default_style_is_readable_without_an_application_theme
text::style::tests::from_theme_maps_base_semantic_tokens
text::style::tests::heading_equality_skips_shared_callbacks_and_compares_distinct_ones
text::style::tests::heading_refinement_defaults_empty_and_resolves_by_level
text::style::tests::inline_code_falls_back_to_the_code_background
text::style::tests::inline_code_refinements_remain_explicit_on_an_inverted_surface
text::style::tests::list_and_blockquote_refinements_remain_explicit_on_an_inverted_surface
text::style::tests::selection_layout_fingerprint_covers_callback_table_and_theme_fields
text::style::tests::text_color_of_a_matching_surface_only_replaces_the_body_text
text::style::tests::text_color_of_an_inverted_surface_derives_every_color_from_it
text::text_view::tests::a_line_taller_than_the_budget_keeps_the_part_that_fits
text::text_view::tests::clipped_markdown_cannot_start_selection
text::text_view::tests::clipped_markdown_link_does_not_open
text::text_view::tests::copy_before_paint::a_blank_gesture_does_not_reuse_the_previous_range
text::text_view::tests::copy_before_paint::a_new_range_copies_before_its_first_selection_paint
text::text_view::tests::copy_before_paint::an_established_range_extends_and_retracts_without_paint
text::text_view::tests::copy_before_paint::custom_inline_and_block_copy_project_with_the_text
text::text_view::tests::copy_before_paint::offscreen_remeasurement_is_not_a_copy_projection
text::text_view::tests::copy_before_paint::replacing_source_cannot_reproject_old_content
text::text_view::tests::copy_before_paint::scrolling_before_paint_keeps_the_completed_frame_coordinates
text::text_view::tests::copy_before_paint::source_copy_projects_the_current_range_without_paint
text::text_view::tests::copy_before_paint::unicode_180_paragraph_copy_extends_and_retracts_before_paint
text::text_view::tests::copy_before_paint::virtualized_flow_retains_its_source_owned_partial_anchor
text::text_view::tests::cursor_on_text_view_replaces_hover_ibeam
text::text_view::tests::double_click_on_formula_selects_only_that_object
text::text_view::tests::double_click_selects_word
text::text_view::tests::fitted_lists_include_their_body_width
text::text_view::tests::fitted_lists_wrap_their_body_within_the_available_width
text::text_view::tests::heading_refinement_changes_rendered_heading_geometry
text::text_view::tests::inline_code_fragment_does_not_paint_past_its_reserved_row
text::text_view::tests::inline_code_heading_reserves_painted_wrapped_lines_and_list_baseline
text::text_view::tests::inline_code_line_is_as_tall_as_a_plain_line
text::text_view::tests::inline_code_list_body_paint_origin_matches_plain_list_item
text::text_view::tests::inline_code_view_refinement_keeps_unspecified_style_properties
text::text_view::tests::inline_hover_card_is_lazy_and_retains_atomic_copy
text::text_view::tests::inline_html_image_after_newline_does_not_panic
text::text_view::tests::inline_image_keeps_surrounding_text_on_same_line
text::text_view::tests::inline_image_wider_than_the_view_wraps_the_text_after_it
text::text_view::tests::inline_image_without_size_is_drawn_at_its_intrinsic_size
text::text_view::tests::inline_object_inherits_bold_and_link_clicks_without_opening_on_drag
text::text_view::tests::inline_plugin_reuses_render_and_preserves_native_child_events
text::text_view::tests::inline_plugins_drag_and_copy_across_formulas_in_both_directions
text::text_view::tests::inline_resource_size_update_reflows_without_changing_selection
text::text_view::tests::link_handler_receives_button_and_modifiers
text::text_view::tests::link_tooltip_follows_the_pointer_and_clears_on_exit
text::text_view::tests::link_tooltip_shows_on_one_of_two_renderings_of_a_document
text::text_view::tests::linked_image_handler_receives_left_middle_and_right_clicks
text::text_view::tests::list_and_blockquote_view_refinements_keep_unspecified_style_properties
text::text_view::tests::list_item_renders_fenced_code_block_at_document_width
text::text_view::tests::long_press_release_keeps_handles_which_drag_the_selection
text::text_view::tests::long_press_selects_word_then_drag_extends_selection
text::text_view::tests::markdown_data_url_image_is_decoded_inline
text::text_view::tests::markdown_link_opens_url_without_handler
text::text_view::tests::max_lines_clamps_overflowing_content
text::text_view::tests::max_lines_disables_links_hidden_by_the_clamp
text::text_view::tests::max_lines_leaves_short_content_unclamped
text::text_view::tests::max_lines_measures_overflow_inside_a_sized_page
text::text_view::tests::multi_click_drag::double_click_drag_extends_the_selection_by_words
text::text_view::tests::multi_click_drag::multi_click_drag_snaps_across_inline_code
text::text_view::tests::multi_click_drag::shift_click_after_a_double_click_extends_by_words
text::text_view::tests::multi_click_drag::triple_click_drag_and_shift_click_keep_hard_break_paragraphs_whole
text::text_view::tests::multi_click_drag::triple_click_drag_extends_the_selection_by_paragraphs
text::text_view::tests::ordered_markdown_list_start_reaches_layout_marker
text::text_view::tests::outer_list_content_total_stable_while_scrolling
text::text_view::tests::plugin_accepts_text_view_plugins_beyond_markdown
text::text_view::tests::replacing_a_document_with_an_equal_block_count_remeasures
text::text_view::tests::right_click_does_not_open_url_without_handler
text::text_view::tests::scaled_inline_code_keeps_links_and_drag_selection
text::text_view::tests::scrolling_code_block_keeps_wheel_from_the_list
text::text_view::tests::selection_band_beyond_clip_copies_offscreen_text
text::text_view::tests::stateless_markdown_with_rebuilt_parser_settles
text::text_view::tests::syntax_highlighting_is_opt_in
text::text_view::tests::table_actions_render_below_the_table
text::text_view::tests::table_body_row_under_the_pointer_takes_the_hover_background
text::text_view::tests::table_cell_copy_excludes_following_blocks_in_a_scrollable_view
text::text_view::tests::table_cell_selection_does_not_leak_into_another_window
text::text_view::tests::table_cell_touch_select_all_includes_every_cell
text::text_view::tests::table_drag_from_a_cell_stays_in_that_cell
text::text_view::tests::table_drag_selection_settles_without_requesting_idle_frames
text::text_view::tests::table_drag_selects_aligned_cell_text_where_it_is_painted
text::text_view::tests::table_keeps_narrow_columns_on_one_line_while_wide_ones_wrap
text::text_view::tests::table_row_backgrounds_follow_the_frame_corner_radius
text::text_view::tests::task_checkbox_click_reports_its_new_state_item_and_marker
text::text_view::tests::task_checkboxes_without_a_handler_are_not_interactive
text::text_view::tests::text_view_constructors_are_selectable_by_default
text::text_view::tests::text_view_follows_the_text_color_of_its_container
text::text_view::tests::the_clip_does_not_stop_on_a_row_of_border_and_padding
text::text_view::tests::the_clip_only_moves_for_a_straddling_glyph_line
text::text_view::tests::triple_click_on_formula_selects_its_entire_mixed_line
text::text_view::tests::triple_click_selects_a_wrapped_paragraph_with_inline_code
text::text_view::tests::triple_click_selects_a_wrapped_paragraph_with_several_inline_nodes
text::text_view::tests::triple_click_selects_a_wrapped_plain_paragraph
text::text_view::tests::triple_click_selects_paragraph
text::text_view::tests::unstyled_text_view_uses_base_tokens_for_link_and_input_selection
text::utils::tests::test_alphabetic_list_item_prefix
text::utils::tests::test_data_url_image
text::utils::tests::test_list_item_prefix
```

</details>

<details><summary>text_selection (61)</summary>

```text
text_selection::tests::a_press_without_a_release_does_not_keep_a_stale_selection
text_selection::tests::active_dnd_does_not_move_a_text_selection_cursor
text_selection::tests::active_selection_frame_publication_visits_participants_linearly
text_selection::tests::active_selection_keeps_unrelated_text_views_retained
text_selection::tests::ancestor_scrolling_keeps_unrelated_text_views_retained
text_selection::tests::begin_update_and_end_publish_a_cross_participant_selection
text_selection::tests::blank_only_drag_never_publishes_or_copies_selection
text_selection::tests::changing_scope_clears_the_previous_scope_selection
text_selection::tests::clear_or_unmount_stops_auto_scroll_before_discarding_the_anchor
text_selection::tests::content_key_resolver_runs_outside_the_window_state_lease
text_selection::tests::copy_callback_can_reenter_window_and_handle_selection
text_selection::tests::cross_participant_selection_excludes_participants_outside_its_document_interval
text_selection::tests::dead_participants_are_pruned_and_empty_selection_falls_back_safely
text_selection::tests::double_click_drag_extends_the_selection_by_words
text_selection::tests::double_click_expands_a_plain_run_to_the_input_word_boundary
text_selection::tests::drag_auto_scroll_starts_at_the_edge_that_hides_text
text_selection::tests::drag_auto_scroll_stops_when_the_content_mask_collapses
text_selection::tests::duplicate_selection_elements_gate_real_pointer_gestures_and_reentrant_clear
text_selection::tests::equal_area_hovered_participants_break_ties_by_document_order
text_selection::tests::frame_sweep_keeps_a_participant_registered_before_the_selection_element_paints
text_selection::tests::lazy_registration_does_not_enable_queries_without_the_element
text_selection::tests::mounted_selection_element_does_not_keep_an_idle_frame_queue_alive
text_selection::tests::multi_click_uses_text_layout_window_coordinates_at_a_nonzero_origin
text_selection::tests::plain_projection_caches_multiple_participant_copies_in_document_order
text_selection::tests::plain_projection_invalidates_cached_copy_when_the_snapshot_changes
text_selection::tests::plain_projection_orders_cached_runs_by_frame_order_not_input_order
text_selection::tests::plain_projection_preserves_forward_reversed_and_unicode_ranges
text_selection::tests::plain_projection_safely_rejects_a_text_layout_length_mismatch
text_selection::tests::plain_projection_spans_multiple_runs_and_leaves_empty_gutters_unselected
text_selection::tests::pointer_moves_after_a_click_do_not_auto_scroll
text_selection::tests::proxy_endpoints_break_equal_position_ties_by_document_order
text_selection::tests::public_selection_data_uses_builders_and_readers
text_selection::tests::redrawing_selectable_text_leaves_its_readers_retained
text_selection::tests::reentrant_scope_from_one_window_does_not_pollute_another
text_selection::tests::removing_an_unselected_participant_preserves_the_current_selection
text_selection::tests::removing_either_range_endpoint_discards_the_shared_selection
text_selection::tests::retained_selection_state_releases_and_does_not_resurrect_selection
text_selection::tests::retained_text_order_survives_partial_frames_insertion_and_reordering
text_selection::tests::scope_and_suppression_prevent_unrelated_participants_from_participating
text_selection::tests::scope_stack_is_cleaned_after_panicking_subtree
text_selection::tests::scrolling_selected_text_does_not_rebuild_unrelated_document_order
text_selection::tests::selection_callback_can_reenter_its_selection_state
text_selection::tests::selection_element_initializes_suppression_and_respects_bubble_suppression
text_selection::tests::selection_events_preserve_snapshot_then_clear_order
text_selection::tests::selection_handle_can_subscribe_its_window_to_refresh
text_selection::tests::selection_handle_is_the_public_adapter_seam
text_selection::tests::selection_layer_ends_a_mouse_gesture_when_the_release_is_lost
text_selection::tests::selection_layer_handles_real_double_and_triple_click_events
text_selection::tests::selection_layer_ignores_presses_on_the_native_window_frame
text_selection::tests::shift_click_after_a_double_click_extends_by_words
text_selection::tests::shift_extension_falls_back_when_the_anchor_participant_was_swept
text_selection::tests::shift_extension_keeps_its_original_anchor_when_reversed
text_selection::tests::text_selection_namespace_is_a_safe_no_op_until_the_element_is_rendered
text_selection::tests::text_selection_namespace_reports_copies_ends_and_clears_selection
text_selection::tests::triple_click_beside_a_short_line_selects_that_line
text_selection::tests::triple_click_drag_extends_the_selection_by_lines
text_selection::tests::triple_click_expands_to_the_input_logical_line_not_the_visual_row
text_selection::tests::two_selection_elements_schedule_only_one_post_frame_sweep
text_selection::tests::two_windows_isolate_selection_copy_clear_and_release_ownership
text_selection::tests::unit_selection_element_supports_scope_and_registration_on_the_first_frame
text_selection::tests::unmounted_selection_does_not_revive_when_the_participant_returns
```

</details>

<details><summary>theme (1)</summary>

```text
theme::tests::scrollbar_theme_supports_builder_construction
```

</details>

<details><summary>theme_tokens (1)</summary>

```text
theme_tokens::tests::default_colors_are_the_light_palette_and_both_palettes_are_readable
```

</details>

<details><summary>time_field (11)</summary>

```text
time_field::tests::a_digit_that_cannot_start_two_digits_completes_the_segment
time_field::tests::an_out_of_range_pair_restarts_from_the_second_digit
time_field::tests::clearing_resets_only_the_selected_segment
time_field::tests::precision_truncates_seconds
time_field::tests::segment_movement_stops_at_the_ends
time_field::tests::stepping_wraps_without_carry
time_field::tests::the_separator_is_a_colon_unless_set
time_field::tests::twelve_hour_labels_map_midnight_and_noon_to_twelve
time_field::tests::twelve_hour_stepping_wraps_within_the_period
time_field::tests::twelve_hour_typing_keeps_the_period_until_it_is_typed
time_field::tests::typing_fills_segments_and_advances
```

</details>

<details><summary>toast (11)</summary>

```text
toast::tests::bottom_stack_reflow_moves_up_without_an_opposite_direction_jump
toast::tests::keyed_stack_reflow_moves_from_the_current_visual_position
toast::tests::manager_limit_keeps_ending_toasts_mounted
toast::tests::manager_pauses_timeout_and_removes_only_after_exit
toast::tests::manager_replaces_duplicate_ids_as_the_newest_toast
toast::tests::manager_resets_clock_when_reused_after_becoming_empty
toast::tests::newly_pushed_toast_does_not_inherit_existing_entry_clock
toast::tests::stack_bootstraps_measurement_without_zero_height_clipping
toast::tests::stack_expands_for_hover_and_focus
toast::tests::stack_geometry_anchors_newest_item_and_supports_variable_heights
toast::tests::toast_exposes_alert_semantics
```

</details>

<details><summary>toggle (7)</summary>

```text
toggle::tests::accessibility_exposes_button_role_toggled_state_and_action
toggle::tests::disabled_toggle_is_inert
toggle::tests::enter_and_space_use_one_native_keyboard_click_each
toggle::tests::fixed_height_toggle_centers_ordinary_child_geometry
toggle::tests::pointer_requests_inverse_controlled_state_once
toggle::tests::semantic_root_styles_follow_toggle_priority
toggle::tests::state_styling_and_children_are_application_owned
```

</details>

<details><summary>toolbar (15)</summary>

```text
toolbar::tests::behavior::a_vertical_toolbar_roves_with_up_and_down
toolbar::tests::behavior::arrow_keys_follow_global_rtl_direction
toolbar::tests::behavior::arrow_keys_keep_focus_when_no_other_item_is_a_tab_stop
toolbar::tests::behavior::arrow_keys_pass_over_stops_ordered_between_the_items
toolbar::tests::behavior::arrow_keys_rove_focus_across_items
toolbar::tests::behavior::arrow_keys_wrap_across_more_than_a_hundred_items
toolbar::tests::behavior::arrow_keys_wrap_inside_the_toolbar_among_many_page_stops
toolbar::tests::behavior::clicking_blank_toolbar_space_keeps_focus_outside
toolbar::tests::behavior::disabled_toolbar_ignores_arrow_keys
toolbar::tests::behavior::group_exposes_group_role_and_accessible_name
toolbar::tests::behavior::snapshot_reports_the_toolbar_role_label_and_focus
toolbar::tests::behavior::toolbar_with_a_single_item_keeps_focus_on_it
toolbar::tests::test_toolbar_builder
toolbar::tests::test_toolbar_defaults
toolbar::tests::test_toolbar_group_builder
```

</details>

<details><summary>tooltip (5)</summary>

```text
tooltip::tests::disabled_provider_ignores_delayed_and_immediate_requests
tooltip::tests::provider_owns_grace_switch_and_dismiss
tooltip::tests::request_offset_reaches_popup_layout_and_preserves_edge_placement
tooltip::tests::show_delay_follows_defaults_and_request_override
tooltip::tests::tooltip_priority_exceeds_popup_layer
```

</details>

<details><summary>touch_selection (3)</summary>

```text
touch_selection::tests::a_scrolled_away_end_keeps_its_geometry_but_no_handle
touch_selection::tests::edge_drag_keeps_the_finger_offset
touch_selection::tests::snapshot_reports_bounds_and_edges
```

</details>

<details><summary>tree (12)</summary>

```text
tree::tests::arrow_keys_expand_toward_the_end_edge
tree::tests::clicking_a_disabled_entry_does_nothing
tree::tests::clones_share_state_and_ancestors_keep_nearest_first_order
tree::tests::dragging_an_entry_with_on_drag_does_not_select_or_toggle_it
tree::tests::entries_select_and_toggle_on_click_not_mouse_down
tree::tests::expansion_events_preserve_ids_and_set_items_stays_silent
tree::tests::revealing_item_under_later_root_keeps_other_subtrees
tree::tests::right_click_neither_selects_nor_toggles
tree::tests::selecting_hidden_item_expands_its_ancestors
tree::tests::state_flattens_expanded_items_and_resets_selection
tree::tests::the_focus_handle_tells_whether_the_tree_has_focus
tree::tests::toggling_folder_rebuilds_visible_entries
```

</details>

<details><summary>undo_history (14)</summary>

```text
undo_history::tests::a_new_push_clears_redo
undo_history::tests::clear_clears_both_directions
undo_history::tests::explicit_grouping_still_appends_after_undo
undo_history::tests::explicit_grouping_undoes_newest_first_and_redoes_oldest_first
undo_history::tests::group_interval_combines_immediate_pushes
undo_history::tests::ignoring_drops_pushes
undo_history::tests::lowering_max_undos_evicts_oldest_populated_transactions_immediately
undo_history::tests::max_undos_evicts_the_oldest_transaction
undo_history::tests::redo_after_lowering_max_undos_preserves_the_cap
undo_history::tests::redo_at_zero_max_undos_keeps_the_transaction_available
undo_history::tests::redo_breaks_timed_grouping_across_the_branch_boundary
undo_history::tests::undo_breaks_timed_grouping_across_the_branch_boundary
undo_history::tests::ungrouped_pushes_form_separate_transactions
undo_history::tests::zero_max_undos_retains_no_transactions
```

</details>

<details><summary>virtual_list (10)</summary>

```text
virtual_list::tests::a_horizontal_list_infers_its_height_from_its_items
virtual_list::tests::changing_the_axis_moves_the_items
virtual_list::tests::changing_the_gap_moves_the_items
virtual_list::tests::empty_list_draws_without_requesting_items
virtual_list::tests::horizontal_visible_range_and_deferred_scroll_are_preserved
virtual_list::tests::vertical_visible_range_and_deferred_scroll_are_preserved
virtual_list::tests::visible_range_handles_uneven_sizes
virtual_list::tests::visible_range_is_empty_without_items_or_past_the_content
virtual_list::tests::visible_range_overdraws_one_item_past_the_viewport_but_not_past_the_end
virtual_list::tests::visible_range_starts_at_the_first_item_crossing_the_viewport
```

</details>

## Integration targets

The excluded package also declares five independent integration binaries. All 17 IDs passed on the first pushed candidate. Use `--integrations` to select them alongside the library filters.

### block_surface

```text
a_registered_marker_draws_its_blockquote_in_a_panel
a_selection_copies_as_text_across_and_inside
a_source_copy_quotes_the_selection_under_the_marker
a_select_all_copies_the_source_verbatim
highlights_and_source_positions_go_inside_and_across_the_edges
a_reveal_reaches_a_line_inside_a_surface
a_reveal_shows_a_custom_block_inside_a_surface_and_settles
a_surface_measures_as_its_blocks_and_its_container
a_surface_wraps_to_the_view_and_remeasures_at_a_new_width
a_stream_builds_what_a_whole_parse_does
```

### element_ext

```text
prepaint_callback_observes_the_parent_bounds
```

### html_paragraph_ids

```text
html_paragraphs_paint_their_own_text
```

### selection_focus

```text
disabling_focused_toggle_preserves_tab_exit
disabling_focused_checkbox_preserves_tab_exit
disabling_focused_radio_preserves_tab_exit
disabling_focused_switch_preserves_tab_exit
```

### text_host

```text
external_host_uses_local_rendering_services
```
