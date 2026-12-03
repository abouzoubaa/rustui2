# R-LATEST-1 macOS checkpoint

The workspace check exits 101 with 36 errors for the RustUI library and 71 for its test build. These counts overlap. Workspace tests have not run on this checkpoint, so their failure count is unknown. Release-source verification exits 1 because the dependency notices refer to the previous lockfile. Their collector requires a successful native build. The public API gate and reference report await compilation.

## OWNER-DECISION — slider accessibility (L-0046)

On v0.6.0, `slider_accessibility_handlers_update_bound_value_and_respect_range_step` passes. It asserts that an AccessKit SetValue request of 37 produces 40 for a slider with minimum 5, maximum 95 and step 10. Kit 0.12.0’s `SliderState::handle_accessibility_set_value` calls `thumb_value_at`, which snaps from the minimum. Running the imported `snap_to_step(37., 5., 95., 10.)` with the pinned compiler returned 35. Substituting the upstream handler would change the value announced to assistive technology and delivered to the binding. Baseline and upstream disagree about the position of the step grid. The migration stopped under the AGENTS.md tested-behaviour conflict rule. The public chrono/jiff decision remains with the owner for R-LATEST-6a.

## Compiler diagnostics

Repeated locations with the same compiler message appear once. These entries are compilation blockers; the runtime test inventory starts when the workspace builds.

| Location | Code | Diagnostic |
| --- | --- | --- |
| `crates/rustui/src/components/advanced/code_editor.rs:329:24` | E0425 | cannot find function `fast_draw_first_enabled` in crate `gpui` |
| `crates/rustui/src/runtime/component_host.rs:434:55` | E0425 | cannot find function `fast_wake_cause` in crate `gpui` |
| `crates/rustui/src/runtime/owner_projection.rs:89:11` | E0425 | cannot find function `fast_draw_first_enabled` in crate `gpui` |
| `crates/rustui/src/runtime/owner_projection.rs:112:15` | E0425 | cannot find function `fast_draw_first_enabled` in crate `gpui` |
| `crates/rustui/src/runtime/owner_projection.rs:134:15` | E0425 | cannot find function `fast_draw_first_enabled` in crate `gpui` |
| `crates/rustui/src/components/advanced/canvas.rs:244:10` | E0107 | struct takes 0 generic arguments but 1 generic argument was supplied |
| `crates/rustui/src/animation/transition.rs:270:10` | E0599 | no method named `set_focus_scope_inert` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/animation/transition.rs:318:28` | E0599 | no method named `set_focus_scope_inert` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/components/advanced/canvas.rs:295:38` | E0599 | no associated function or constant named `new` found for struct `gpui::Path` in the current scope |
| `crates/rustui/src/components/advanced/code_editor.rs:243:36` | E0599 | no method named `fast_current_text_was_painted` found for reference `&InputBaseState<EditorMode>` in the current scope |
| `crates/rustui/src/components/data/editable_data_grid.rs:594:20` | E0599 | no method named `set_focus_scope_inert` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/components/data/editable_data_grid.rs:607:20` | E0599 | no method named `set_focus_scope_inert` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/components/data/editable_data_grid.rs:1285:14` | E0599 | no method named `delegate_accessibility` found for struct `TableState<D>` in the current scope |
| `crates/rustui/src/components/data/keyed_list.rs:216:24` | E0599 | no method named `set_focus_scope_inert` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/components/data/keyed_list.rs:252:28` | E0599 | no method named `set_focus_scope_inert` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/components/data/keyed_list.rs:306:28` | E0599 | no method named `set_focus_scope_inert` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/components/data/tree.rs:984:22` | E0599 | no method named `accessibility_label` found for struct `gpui_component::tree::Tree` in the current scope |
| `crates/rustui/src/components/overlay/focus_recovery_tests.rs:696:9` | E0432 | unresolved import `gpui_component::TrackedDialogExt` |
| `crates/rustui/src/components/input/combo_box.rs:394:14` | E0599 | no method named `right_to_left` found for struct `gpui_component::select::Select<D>` in the current scope |
| `crates/rustui/src/components/input/date_picker.rs:262:53` | E0308 | mismatched types |
| `crates/rustui/src/components/input/date_picker.rs:277:38` | E0599 | no method named `week_start` found for reference `&DatePickerState` in the current scope |
| `crates/rustui/src/components/input/date_picker.rs:279:23` | E0599 | no method named `set_week_start` found for mutable reference `&mut DatePickerState` in the current scope |
| `crates/rustui/src/components/input/date_picker.rs:286:24` | E0308 | mismatched types |
| `crates/rustui/src/components/input/date_picker.rs:288:53` | E0308 | mismatched types |
| `crates/rustui/src/components/input/date_picker.rs:312:29` | E0308 | mismatched types |
| `crates/rustui/src/components/input/date_picker.rs:331:14` | E0599 | no method named `right_to_left` found for struct `gpui_component::date_picker::DatePicker` in the current scope |
| `crates/rustui/src/components/input/picker.rs:363:14` | E0599 | no method named `auto_fit_menu` found for struct `gpui_component::select::Select<D>` in the current scope |
| `crates/rustui/src/components/advanced/code_editor_draw_first_tests.rs:104:15` | E0425 | cannot find function `fast_draw_first_enabled` in crate `gpui` |
| `crates/rustui/src/components/input/text_field.rs:672:27` | E0599 | no method named `aria_description` found for struct `gpui_component::input::Input` in the current scope |
| `crates/rustui/src/components/input/text_field.rs:767:45` | E0599 | no method named `placeholder_color` found for struct `gpui_component::input::Input` in the current scope |
| `crates/rustui/src/components/navigation/toolbar.rs:164:14` | E0599 | no method named `right_to_left` found for struct `gpui_component::toolbar::Toolbar` in the current scope |
| `crates/rustui/src/components/overlay/menu.rs:374:14` | E0599 | no method named `refresh_on_render` found for struct `gpui_component::menu::dropdown_menu::DropdownMenuPopover<T>` in the current scope |
| `crates/rustui/src/components/overlay/sheet.rs:293:35` | E0599 | no method named `close_accessibility_label` found for struct `gpui_component::sheet::Sheet` in the current scope |
| `crates/rustui/src/layout/split_view.rs:361:27` | E0599 | no method named `finish_without_final_resize` found for struct `ResizablePanelGroup` in the current scope |
| `crates/rustui/src/runtime/component_host.rs:413:27` | E0599 | no method named `fast_owner_projection_allowed` found for mutable reference `&mut gpui::Context<'_, ComponentHost<V>>` in the current scope |
| `crates/rustui/src/runtime/window.rs:111:24` | E0599 | no method named `set_anchored_popup_anchor_rect` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/runtime/window.rs:309:62` | E0599 | no method named `set_anchored_popup_anchor_rect` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/runtime/window.rs:315:63` | E0599 | no method named `set_anchored_popup_anchor_rect` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/components/input/date_picker.rs:575:50` | E0599 | no method named `right_to_left` found for struct `gpui_component::date_picker::DatePicker` in the current scope |
| `crates/rustui/src/components/input/date_picker.rs:953:40` | E0308 | mismatched types |
| `crates/rustui/src/components/navigation/toolbar.rs:316:22` | E0599 | no method named `right_to_left` found for struct `gpui_base::Toolbar` in the current scope |
| `crates/rustui/src/animation/transition.rs:806:20` | E0599 | no method named `set_focus_scope_inert` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/animation/transition.rs:814:20` | E0599 | no method named `set_focus_scope_inert` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/components/input/date_picker.rs:277:38` | E0599 | no method named `week_start` found for reference `&gpui_component::date_picker::DatePickerState` in the current scope |
| `crates/rustui/src/components/input/date_picker.rs:279:23` | E0599 | no method named `set_week_start` found for mutable reference `&mut gpui_component::date_picker::DatePickerState` in the current scope |
| `crates/rustui/src/components/input/date_picker.rs:414:74` | E0308 | mismatched types |
| `crates/rustui/src/components/input/date_picker.rs:417:21` | E0308 | mismatched types |
| `crates/rustui/src/components/input/date_picker.rs:431:21` | E0308 | mismatched types |
| `crates/rustui/src/components/input/date_picker.rs:593:74` | E0308 | mismatched types |
| `crates/rustui/src/components/input/date_picker.rs:595:57` | E0277 | the trait bound `gpui_base::Date: From<chrono::NaiveDate>` is not satisfied |
| `crates/rustui/src/components/input/date_picker.rs:616:43` | E0308 | mismatched types |
| `crates/rustui/src/components/input/date_picker.rs:628:38` | E0308 | mismatched types |
| `crates/rustui/src/components/input/date_picker.rs:646:48` | E0308 | mismatched types |
| `crates/rustui/src/components/input/date_picker.rs:646:61` | E0308 | mismatched types |
| `crates/rustui/src/components/input/date_picker.rs:687:17` | E0308 | arguments to this enum variant are incorrect |
| `crates/rustui/src/components/input/date_picker.rs:722:62` | E0277 | the trait bound `gpui_component::date_picker::DateTime: From<NaiveDateTime>` is not satisfied |
| `crates/rustui/src/components/input/date_picker.rs:743:39` | E0308 | mismatched types |
| `crates/rustui/src/components/input/date_picker.rs:805:31` | E0599 | no method named `set_right_to_left` found for mutable reference `&mut CalendarState` in the current scope |
| `crates/rustui/src/components/input/date_picker.rs:969:57` | E0308 | mismatched types |
| `crates/rustui/src/components/input/date_picker.rs:979:80` | E0308 | mismatched types |
| `crates/rustui/src/components/input/slider.rs:1631:35` | E0599 | no method named `set_accessibility_value` found for mutable reference `&mut SliderState` in the current scope |
| `crates/rustui/src/components/input/text_field.rs:855:13` | E0560 | struct `InputEditorStyle` has no field named `placeholder_foreground` |
| `crates/rustui/src/components/input/text_field.rs:858:44` | E0609 | no field `placeholder_foreground` on type `InputEditorStyle` |
| `crates/rustui/src/components/input/text_field.rs:862:18` | E0609 | no field `placeholder_foreground` on type `InputEditorStyle` |
| `crates/rustui/src/runtime/component_host.rs:413:27` | E0599 | no method named `fast_owner_projection_allowed` found for mutable reference `&mut gpui::Context<'_, runtime::component_host::ComponentHost<V>>` in the current scope |
| `crates/rustui/src/runtime/window.rs:566:16` | E0599 | no method named `anchored_popup_anchor_rect` found for mutable reference `&mut gpui::TestAppContext` in the current scope |
| `crates/rustui/src/runtime/window.rs:601:16` | E0599 | no method named `anchored_popup_anchor_rect` found for mutable reference `&mut gpui::TestAppContext` in the current scope |
| `crates/rustui/src/components/overlay/focus_recovery_tests.rs:702:16` | E0599 | no method named `open_dialog_tracked` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/components/overlay/focus_recovery_tests.rs:706:16` | E0599 | no method named `open_dialog_tracked` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/components/overlay/focus_recovery_tests.rs:711:24` | E0599 | no method named `close_dialog_by_id` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/components/overlay/focus_recovery_tests.rs:712:25` | E0599 | no method named `has_dialog_id` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/components/overlay/focus_recovery_tests.rs:713:24` | E0599 | no method named `has_dialog_id` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/components/overlay/focus_recovery_tests.rs:715:25` | E0599 | no method named `close_dialog_by_id` found for mutable reference `&mut gpui::Window` in the current scope |
| `crates/rustui/src/components/overlay/focus_recovery_tests.rs:719:24` | E0599 | no method named `close_dialog_by_id` found for mutable reference `&mut gpui::Window` in the current scope |
