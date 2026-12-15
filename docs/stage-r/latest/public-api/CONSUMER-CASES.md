# External consumer cases for LEDGER-3

Build the consumer against the public RustUI dependency with the shipping feature set. Run the GPUI testing cases in the explicit test-support configuration documented in [CONFIGURATIONS.md](CONFIGURATIONS.md). The cases below are requirements. The [external-consumer pilot](#external-consumer-pilot) identifies the three runtime checks run so far. Group paths in shared fixtures where useful and assert the expected result for each covered ID. See [REEXPORT-USES.md](REEXPORT-USES.md) for the rest of the source locations.

## Paths

| ID | Path | Consumer case |
| --- | --- | --- |
| PATH-001 | `rustui::gpui::AnyElement` | Use the named type or variant in a typed expression. Source `apps/rustui-playground/src/f0_frame_capture.rs:123`. |
| PATH-002 | `rustui::gpui::AnyWindowHandle` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/scripted.rs:29`. |
| PATH-003 | `rustui::gpui::App` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:330`. |
| PATH-004 | `rustui::gpui::AppContext` | Resolve the trait in a bound and exercise its method in the source fixture. Source `apps/rustui-lab/src/g0.rs:6`. |
| PATH-005 | `rustui::gpui::BackgroundExecutor` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/scripted.rs:19`. |
| PATH-006 | `rustui::gpui::Bounds` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/idle_fixture.rs:2`. |
| PATH-007 | `rustui::gpui::Bounds::new` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:764`. |
| PATH-008 | `rustui::gpui::ContentMask` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/audit.rs:263`. |
| PATH-009 | `rustui::gpui::Context` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:6`. |
| PATH-010 | `rustui::gpui::Element` | Use the named type or variant in a typed expression. Source `apps/rustui-playground/src/f0_frame_capture.rs:131`. |
| PATH-011 | `rustui::gpui::Entity` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:126`. |
| PATH-012 | `rustui::gpui::Focusable` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/idle_fixture.rs:2`. |
| PATH-013 | `rustui::gpui::Hsla` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:176`. |
| PATH-014 | `rustui::gpui::InteractiveElement` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:6`. |
| PATH-015 | `rustui::gpui::IntoElement` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:6`. |
| PATH-016 | `rustui::gpui::Keystroke` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/real_typing.rs:69`. |
| PATH-017 | `rustui::gpui::Keystroke::parse` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:412`. |
| PATH-018 | `rustui::gpui::Modifiers::default` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/benches/relative_f0.rs:134`. |
| PATH-019 | `rustui::gpui::MouseButton` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/scripted.rs:3`. |
| PATH-020 | `rustui::gpui::MouseButton::Left` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:462`. |
| PATH-021 | `rustui::gpui::MouseDownEvent` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:581`. |
| PATH-022 | `rustui::gpui::MouseMoveEvent` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:429`. |
| PATH-023 | `rustui::gpui::MouseUpEvent` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:692`. |
| PATH-024 | `rustui::gpui::ParentElement` | Resolve the trait in a bound and exercise its method in the source fixture. Source `apps/rustui-lab/src/g0.rs:7`. |
| PATH-025 | `rustui::gpui::Pixels` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:176`. |
| PATH-026 | `rustui::gpui::PlatformInput` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/scripted.rs:3`. |
| PATH-027 | `rustui::gpui::PlatformInput::MouseDown` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:581`. |
| PATH-028 | `rustui::gpui::PlatformInput::MouseMove` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:429`. |
| PATH-029 | `rustui::gpui::PlatformInput::MouseUp` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:692`. |
| PATH-030 | `rustui::gpui::PlatformInput::Scroll` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:455`. |
| PATH-031 | `rustui::gpui::Point` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:181`. |
| PATH-032 | `rustui::gpui::Quad` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/audit.rs:261`. |
| PATH-033 | `rustui::gpui::Quad::default` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/audit.rs:266`. |
| PATH-034 | `rustui::gpui::Render` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:154`. |
| PATH-035 | `rustui::gpui::ScaledPixels` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/audit.rs:9`. |
| PATH-036 | `rustui::gpui::Scene` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/audit.rs:4`. |
| PATH-037 | `rustui::gpui::Scene::default` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/audit.rs:259`. |
| PATH-038 | `rustui::gpui::ScrollDelta` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/scripted.rs:3`. |
| PATH-039 | `rustui::gpui::ScrollDelta::Pixels` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/benches/relative_f0.rs:97`. |
| PATH-040 | `rustui::gpui::ScrollEvent` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/benches/relative_f0.rs:95`. |
| PATH-041 | `rustui::gpui::ScrollStrategy::Bottom` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:552`. |
| PATH-042 | `rustui::gpui::ScrollStrategy::Top` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:546`. |
| PATH-043 | `rustui::gpui::ScrollWheelEvent` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:442`. |
| PATH-044 | `rustui::gpui::SharedString` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:125`. |
| PATH-045 | `rustui::gpui::Size` | Use the named type or variant in a typed expression. Source `apps/rustui-playground/src/f0_frame_capture.rs:22`. |
| PATH-046 | `rustui::gpui::Styled` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:7`. |
| PATH-047 | `rustui::gpui::TestAppContext` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/benches/relative_f0.rs:122`. |
| PATH-048 | `rustui::gpui::TextStyle` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:176`. |
| PATH-049 | `rustui::gpui::TouchPhase` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/scripted.rs:4`. |
| PATH-050 | `rustui::gpui::TouchPhase::Ended` | Use the named type or variant in a typed expression. Source `apps/rustui-playground/src/f0_frame_capture.rs:80`. |
| PATH-051 | `rustui::gpui::TouchPhase::Moved` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:451`. |
| PATH-052 | `rustui::gpui::TouchPhase::Started` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:449`. |
| PATH-053 | `rustui::gpui::UniformListScrollHandle` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:180`. |
| PATH-054 | `rustui::gpui::VisualTestContext` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/benches/relative_f0.rs:33`. |
| PATH-055 | `rustui::gpui::VisualTestContext::from_window` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:855`. |
| PATH-056 | `rustui::gpui::Window` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:369`. |
| PATH-057 | `rustui::gpui::WindowBounds::Fullscreen` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:769`. |
| PATH-058 | `rustui::gpui::WindowOptions` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:768`. |
| PATH-059 | `rustui::gpui::div` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-playground/src/stories/theme_reload_tests.rs:6`. |
| PATH-060 | `rustui::gpui::fast_coalesce_enabled` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/motion.rs:45`. |
| PATH-061 | `rustui::gpui::fast_g5_profile_enabled` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/motion.rs:44`. |
| PATH-062 | `rustui::gpui::fast_latency_tick` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:608`. |
| PATH-063 | `rustui::gpui::p2_work::Snapshot` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/audit.rs:89`. |
| PATH-064 | `rustui::gpui::p2_work::snapshot` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/audit.rs:260`. |
| PATH-065 | `rustui::gpui::point` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/benches/relative_f0.rs:133`. |
| PATH-066 | `rustui::gpui::px` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/benches/relative_f0.rs:133`. |
| PATH-067 | `rustui::gpui::rgb` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/motion.rs:163`. |
| PATH-068 | `rustui::gpui::size` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:766`. |
| PATH-069 | `rustui::gpui::test` | Expand in the macro case below. Source `apps/rustui-lab/benches/relative_f0.rs:121`. |
| PATH-070 | `rustui::gpui_component::ActiveTheme` | Resolve the trait in a bound and exercise its method in the source fixture. Source `apps/rustui-lab/src/g0.rs:111`. |
| PATH-071 | `rustui::gpui_component::Root` | Use the named type or variant in a typed expression. Source `apps/rustui-playground/src/stories/theme_reload_tests.rs:8`. |
| PATH-072 | `rustui::gpui_component::Root::new` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:853`. |
| PATH-073 | `rustui::gpui_component::init` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/benches/relative_f0.rs:23`. |
| PATH-074 | `rustui::gpui_component::input::EditorState` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/scripted.rs:40`. |
| PATH-075 | `rustui::gpui_component::input::IndentationRules` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/headless_enter.rs:147`. |
| PATH-076 | `rustui::gpui_component::input::IndentationRules::new` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/headless_enter.rs:152`. |
| PATH-077 | `rustui::gpui_component::input::InputState` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/idle_fixture.rs:18`. |
| PATH-078 | `rustui::gpui_component::input::Position` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/headless_enter.rs:193`. |
| PATH-079 | `rustui::gpui_component::input::Position::new` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/headless_edits.rs:142`. |
| PATH-080 | `rustui::gpui_component::input::language_config::LanguageConfig` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/headless_enter.rs:147`. |
| PATH-081 | `rustui::gpui_component::input::language_config::LanguageConfig::default` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/headless_enter.rs:155`. |
| PATH-082 | `rustui::gpui_component::input::set_language_config` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/headless_enter.rs:147`. |
| PATH-083 | `rustui::gpui_component::input::start_syntax_context_probe` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/headless_enter.rs:178`. |
| PATH-084 | `rustui::gpui_component::input::take_syntax_context_probe` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/headless_enter.rs:180`. |

## Type compatibility

| ID | Source | Consumer case |
| --- | --- | --- |
| TYPE-001 | `examples/external-consumer/src/main.rs:32` | Assign Kit init to fn(&mut rustui::gpui::App). Invoke through the typed pointer in a GPUI test app. |
| TYPE-002 | `apps/rustui-lab/benches/relative_f0.rs:23` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. |
| TYPE-003 | `apps/rustui-lab/measurements/p2_minimal.rs:153` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. |
| TYPE-004 | `apps/rustui-lab/src/g0/motion.rs:113` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. |
| TYPE-005 | `apps/rustui-lab/src/g0/scripted.rs:82` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. |
| TYPE-006 | `apps/rustui-lab/src/g0.rs:839` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. |
| TYPE-007 | `apps/rustui-lab/src/g0.rs:883` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. |
| TYPE-008 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:197` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. |
| TYPE-009 | `apps/rustui-playground/src/story_smoke_tests.rs:10` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. |
| TYPE-010 | `apps/rustui-playground/src/story_smoke_tests.rs:350` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. |
| TYPE-011 | `apps/rustui-lab/src/g0/motion.rs:120` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. |
| TYPE-012 | `apps/rustui-lab/src/g0/scripted.rs:108` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. |
| TYPE-013 | `apps/rustui-lab/src/g0.rs:853` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. |
| TYPE-014 | `apps/rustui-lab/src/g0.rs:891` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. |
| TYPE-015 | `apps/rustui-lab/src/g0.rs:906` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. |
| TYPE-016 | `apps/rustui-lab/src/g0.rs:926` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. |
| TYPE-017 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:219` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. |
| TYPE-018 | `apps/rustui-playground/src/story_smoke_tests.rs:24` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. |
| TYPE-019 | `apps/rustui-playground/src/story_smoke_tests.rs:367` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. |
| TYPE-020 | `apps/rustui-playground/src/story_smoke_tests.rs:389` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. |
| TYPE-021 | `apps/rustui-lab/src/g0.rs:768` | Use RustUI WindowOptions with GPUI Bounds and fullscreen variant. Recreate the call with its concrete consumer types. |
| TYPE-022 | `apps/rustui-lab/src/g0/headless_edits.rs:142` | Use Kit editor coordinates in the RustUI Lab fixture and observe the editor entity in GPUI. Recreate the call with its concrete consumer types. |
| TYPE-023 | `apps/rustui-lab/src/g0/headless_enter.rs:9` | Use Kit editor coordinates in the RustUI Lab fixture and observe the editor entity in GPUI. Recreate the call with its concrete consumer types. |
| TYPE-024 | `apps/rustui-lab/src/g0/scripted.rs:89` | Use Kit editor coordinates in the RustUI Lab fixture and observe the editor entity in GPUI. Recreate the call with its concrete consumer types. |
| TYPE-025 | `apps/rustui-lab/src/g0/scripted.rs:128` | Use Kit editor coordinates in the RustUI Lab fixture and observe the editor entity in GPUI. Recreate the call with its concrete consumer types. |
| TYPE-026 | `apps/rustui-lab/benches/relative_f0.rs:90` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. |
| TYPE-027 | `apps/rustui-lab/benches/relative_f0.rs:128` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. |
| TYPE-028 | `apps/rustui-lab/benches/relative_f0.rs:174` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. |
| TYPE-029 | `apps/rustui-lab/benches/relative_f0.rs:189` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. |
| TYPE-030 | `apps/rustui-lab/measurements/p2_minimal.rs:155` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. |
| TYPE-031 | `apps/rustui-lab/src/g0.rs:351` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. |
| TYPE-032 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:203` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. |
| TYPE-033 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:212` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. |
| TYPE-034 | `apps/rustui-playground/src/story_smoke_tests.rs:23` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. |
| TYPE-035 | `apps/rustui-playground/src/story_smoke_tests.rs:366` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. |
| TYPE-036 | `apps/rustui-playground/src/story_smoke_tests.rs:388` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. |
| TYPE-037 | `apps/rustui-lab/src/g0/idle_fixture.rs:18` | Read and focus Kit InputState using a GPUI App and Window. Recreate the call with its concrete consumer types. |
| TYPE-038 | `apps/rustui-lab/src/g0/idle_fixture.rs:27` | Read and focus Kit InputState using a GPUI App and Window. Recreate the call with its concrete consumer types. |
| TYPE-039 | `apps/rustui-lab/src/g0/idle_fixture.rs:28` | Read and focus Kit InputState using a GPUI App and Window. Recreate the call with its concrete consumer types. |
| TYPE-040 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:97` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. |
| TYPE-041 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:117` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. |
| TYPE-042 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:223` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. |
| TYPE-043 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:238` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. |
| TYPE-044 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:246` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. |
| TYPE-045 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:265` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. |
| TYPE-046 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:275` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. |
| TYPE-047 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:306` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. |
| TYPE-048 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:344` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. |
| TYPE-049 | `apps/rustui-playground/src/story_smoke_tests.rs:218` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. |


## Re-exported macros

| ID | Macro | Consumer case |
| --- | --- | --- |
| MACRO-001 | `rustui::gpui::test` | Enable rustui/test-support. Expand the attribute on a test taking a `rustui::gpui::TestAppContext`, mount a RustUI view and verify the resulting element. |
| MACRO-002 | `rustui::component` | Expand on a consumer-owned state type and dispatch a generated action. Use the external-consumer example at examples/external-consumer/src/main.rs:6. |
| MACRO-003 | `rustui::VStack!` | Expand a nested stack with conditional children and verify the resulting view composition. See crates/rustui/examples/view_composition.rs:20. |
| MACRO-004 | `rustui::HStack!` | Expand the nested horizontal stack and verify the resulting view order. See crates/rustui/examples/view_composition.rs:22. |

The first case covers the whole-crate macro used in the inventory. The remaining cases cover macros re-exported directly by RustUI. There are no derive cases from the scanned whole-crate paths.

## External-consumer pilot

15 Dec 2026 · LOCAL on macOS arm64 · Rust 1.100.1 · foundation `c38467b0` plus these harness tests. The [typed App control](../../../../examples/external-consumer/src/main.rs#L32) (PATH-003) passed before any edit. It counts only as compilation. The pilot adds three runtime checks out of the 136 other requirements. **133 remain unverified.**

| Case | Feature selection | Local result and observed behavior |
|---|---|---|
| [PATH-007](../../../../examples/external-consumer/src/main.rs#L51) | Default | PASS. `Bounds::new` preserved both coordinates and both dimensions for the 1200 × 800 fullscreen input and a second, asymmetric origin. |
| [MACRO-001](../../../../examples/external-consumer/tests/mounted_view.rs#L6) | `rustui/test-support` | PASS. The external `#[rustui::gpui::test]` expansion supplied a test app. Drawing a mounted RustUI `Text` produced the expected label in the test window’s accessibility tree. |
| [MACRO-002](../../../../examples/external-consumer/src/main.rs#L62) | Default | PASS. Dispatching the example counter’s generated action changed the public count from 0 to 1 and requested notification. This uses the callable, doc-hidden [dispatch method](../../../../crates/rustui-core/src/actions.rs#L43). It does not simulate a button click. |

From the checkout root, run the control, then the two default tests together and the mounted case separately.

```sh
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo check --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline -- --test-threads=1
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --features rustui/test-support --test mounted_view -- --test-threads=1
```

Before adding assertions, the unchanged binary test target built for each case. The default command below ran separately for PATH-007 and MACRO-002.

```sh
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --bin rustui-external-consumer-example --no-run
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --bin rustui-external-consumer-example --features rustui/test-support --no-run
```

Both default tests and the mounted test passed, with zero ignored and zero filtered. A fresh workspace from `create-local.py` also passed both selections using its copied lock. All three checks use shared native APIs on macOS, Linux and Windows. Only macOS ran. No CI job runs these assertions. The harness is a [separate workspace](../../../../examples/external-consumer/Cargo.toml#L1) outside [check.sh’s selection](../../../../scripts/check.sh#L31). The [release consumer step](../../../../scripts/verify-release.sh#L133) runs `cargo check`.

### Pilot conclusion

One external workspace can verify construction, generated action dispatch and a mounted element through RustUI re-exports. Headless mounting needs an initialized test app, a theme and explicit test support. A forwarding feature in a disposable manifest required a lock update under `--locked`. The [test target](../../../../examples/external-consumer/Cargo.toml#L36) instead requires the dependency feature directly. No selected case needed a lock or vendor change. Native window events, physical rendering and other platform backends need their own observations. Kit initialization here is setup only. No other inventory IDs receive credit.
