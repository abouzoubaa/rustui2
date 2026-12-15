# External consumer cases for LEDGER-3

Build the consumer against the public RustUI dependency with the shipping feature set. Run the GPUI testing cases in the explicit test-support configuration documented in [CONFIGURATIONS.md](CONFIGURATIONS.md). The cases below are requirements. The [pilot](#external-consumer-pilot), [first batch](#batch-1-results), [second batch](#batch-2-results), [third batch](#batch-3-results), [fourth batch](#batch-4-results) and [fifth batch](#batch-5-results) record the local runtime evidence. Group paths in shared fixtures where useful and assert the expected result for each covered ID. See [REEXPORT-USES.md](REEXPORT-USES.md) for the rest of the source locations.

## Batch 1 planning

The last three columns below classify the **133 open cases at b2c76af8**. Planning allocates each ID once and conveys no test result. The pilot cases and the compile control are excluded. Source coordinates refer to the inventory at `22220b90d` where lines have moved.

| Primary plan | Cases |
|---|---:|
| HARNESS-RUNTIME | 45 |
| HARNESS-COMPILE-ONLY | 50 |
| NEEDS-NATIVE-WINDOW | 3 |
| NEEDS-RENDERING | 0 |
| NEEDS-PLATFORM | 0 |
| NEEDS-OTHER | 35 |

**67 cases** have at least one secondary need. In the 133 planning rows a dash under secondary needs means the default harness suffices for the planned check. Test windows and simulated events are headless. The native focus cases retain the [live idle-window setup](../../../../apps/rustui-lab/src/g0/idle_fixture.rs#L1). No requirement explicitly calls for a GPU readback or Linux- or Windows-only behavior. The [swatch assertion](../../../../apps/rustui-playground/src/stories/theme_reload_tests.rs#L109) inspects quads.

For TYPE cases requiring concrete app owners, a generic substitute gets no credit. The harness depends only on RustUI. Examples of missing fixtures are the [Lab owner](../../../../apps/rustui-lab/src/g0.rs#L163), [scripted editor](../../../../apps/rustui-lab/src/g0/scripted.rs#L34), [reload harness](../../../../apps/rustui-playground/src/stories/theme_reload_tests.rs#L69) and [Playground](../../../../apps/rustui-playground/src/lib.rs#L49). The [minimal host](../../../../apps/rustui-lab/measurements/p2_minimal.rs#L153) also lacks the theme and root steps specified by TYPE-003 and TYPE-030. PATH-063/064 require [p2-counters](../../../../crates/rustui-gpui-fast/src/gpui.rs#L49) beyond the two pilot configurations.

## Paths

| ID | Path | Consumer case | Primary plan | Secondary needs | Reason |
| --- | --- | --- | --- | --- | --- |
| PATH-001 | `rustui::gpui::AnyElement` | Use the named type or variant in a typed expression. Source `apps/rustui-playground/src/f0_frame_capture.rs:123`. | HARNESS-COMPILE-ONLY | — | A typed `AnyElement` expression satisfies the contract. |
| PATH-002 | `rustui::gpui::AnyWindowHandle` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/scripted.rs:29`. | HARNESS-COMPILE-ONLY | — | A typed `AnyWindowHandle` expression satisfies the contract. |
| PATH-003 | `rustui::gpui::App` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:330`. | — | — | Compile control, excluded from planning. |
| PATH-004 | `rustui::gpui::AppContext` | Resolve the trait in a bound and exercise its method in the source fixture. Source `apps/rustui-lab/src/g0.rs:6`. | HARNESS-RUNTIME | test-support | Create an entity through the bound and read its value. |
| PATH-005 | `rustui::gpui::BackgroundExecutor` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/scripted.rs:19`. | HARNESS-COMPILE-ONLY | — | A typed `BackgroundExecutor` expression satisfies the contract. |
| PATH-006 | `rustui::gpui::Bounds` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/idle_fixture.rs:2`. | HARNESS-COMPILE-ONLY | — | A typed `Bounds` expression satisfies the contract. |
| PATH-007 | `rustui::gpui::Bounds::new` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:764`. | — | — | Pilot pass, excluded from planning. |
| PATH-008 | `rustui::gpui::ContentMask` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/audit.rs:263`. | HARNESS-COMPILE-ONLY | — | A typed `ContentMask` expression satisfies the contract. |
| PATH-009 | `rustui::gpui::Context` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:6`. | HARNESS-COMPILE-ONLY | — | A typed `Context` expression satisfies the contract. |
| PATH-010 | `rustui::gpui::Element` | Use the named type or variant in a typed expression. Source `apps/rustui-playground/src/f0_frame_capture.rs:131`. | HARNESS-COMPILE-ONLY | — | A generic bound exercises the `Element` trait name. |
| PATH-011 | `rustui::gpui::Entity` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:126`. | HARNESS-COMPILE-ONLY | — | A typed `Entity` expression satisfies the contract. |
| PATH-012 | `rustui::gpui::Focusable` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/idle_fixture.rs:2`. | HARNESS-COMPILE-ONLY | — | A generic bound exercises the `Focusable` trait name. |
| PATH-013 | `rustui::gpui::Hsla` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:176`. | HARNESS-COMPILE-ONLY | — | A typed `Hsla` expression satisfies the contract. |
| PATH-014 | `rustui::gpui::InteractiveElement` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:6`. | HARNESS-COMPILE-ONLY | — | A generic bound exercises the `InteractiveElement` trait name. |
| PATH-015 | `rustui::gpui::IntoElement` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:6`. | HARNESS-COMPILE-ONLY | — | A generic bound exercises the `IntoElement` trait name. |
| PATH-016 | `rustui::gpui::Keystroke` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/real_typing.rs:69`. | HARNESS-COMPILE-ONLY | — | A typed `Keystroke` expression satisfies the contract. |
| PATH-017 | `rustui::gpui::Keystroke::parse` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:412`. | HARNESS-RUNTIME | — | Inspect parsed keys and modifiers without dispatch. |
| PATH-018 | `rustui::gpui::Modifiers::default` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/benches/relative_f0.rs:134`. | HARNESS-RUNTIME | — | Read each modifier flag on the default value. |
| PATH-019 | `rustui::gpui::MouseButton` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/scripted.rs:3`. | HARNESS-COMPILE-ONLY | — | A typed `MouseButton` expression satisfies the contract. |
| PATH-020 | `rustui::gpui::MouseButton::Left` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:462`. | HARNESS-COMPILE-ONLY | — | Bind the `MouseButton::Left` variant to its enum type. |
| PATH-021 | `rustui::gpui::MouseDownEvent` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:581`. | HARNESS-COMPILE-ONLY | — | A typed `MouseDownEvent` expression satisfies the contract. |
| PATH-022 | `rustui::gpui::MouseMoveEvent` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:429`. | HARNESS-COMPILE-ONLY | — | A typed `MouseMoveEvent` expression satisfies the contract. |
| PATH-023 | `rustui::gpui::MouseUpEvent` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:692`. | HARNESS-COMPILE-ONLY | — | A typed `MouseUpEvent` expression satisfies the contract. |
| PATH-024 | `rustui::gpui::ParentElement` | Resolve the trait in a bound and exercise its method in the source fixture. Source `apps/rustui-lab/src/g0.rs:7`. | HARNESS-RUNTIME | test-support, headless draw | Attach a child through the bound and locate its label. |
| PATH-025 | `rustui::gpui::Pixels` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:176`. | HARNESS-COMPILE-ONLY | — | A typed `Pixels` expression satisfies the contract. |
| PATH-026 | `rustui::gpui::PlatformInput` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/scripted.rs:3`. | HARNESS-COMPILE-ONLY | — | A typed `PlatformInput` expression satisfies the contract. |
| PATH-027 | `rustui::gpui::PlatformInput::MouseDown` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:581`. | HARNESS-RUNTIME | — | Match the down variant and its button and position. |
| PATH-028 | `rustui::gpui::PlatformInput::MouseMove` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:429`. | HARNESS-RUNTIME | — | Match the move variant and inspect the drag position. |
| PATH-029 | `rustui::gpui::PlatformInput::MouseUp` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:692`. | HARNESS-RUNTIME | — | Match the up variant and inspect the released button. |
| PATH-030 | `rustui::gpui::PlatformInput::Scroll` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:455`. | HARNESS-RUNTIME | — | Unwrap the scroll payload and check phase and delta. |
| PATH-031 | `rustui::gpui::Point` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:181`. | HARNESS-COMPILE-ONLY | — | A typed `Point` expression satisfies the contract. |
| PATH-032 | `rustui::gpui::Quad` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/audit.rs:261`. | HARNESS-COMPILE-ONLY | — | A typed `Quad` expression satisfies the contract. |
| PATH-033 | `rustui::gpui::Quad::default` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/audit.rs:266`. | HARNESS-RUNTIME | — | Inspect default quad fields before any paint. |
| PATH-034 | `rustui::gpui::Render` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:154`. | HARNESS-COMPILE-ONLY | — | A generic bound exercises the `Render` trait name. |
| PATH-035 | `rustui::gpui::ScaledPixels` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/audit.rs:9`. | HARNESS-COMPILE-ONLY | — | A typed `ScaledPixels` expression satisfies the contract. |
| PATH-036 | `rustui::gpui::Scene` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/audit.rs:4`. | HARNESS-COMPILE-ONLY | — | A typed `Scene` expression satisfies the contract. |
| PATH-037 | `rustui::gpui::Scene::default` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/audit.rs:259`. | HARNESS-RUNTIME | — | Check that a fresh scene has empty primitive lists. |
| PATH-038 | `rustui::gpui::ScrollDelta` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/scripted.rs:3`. | HARNESS-COMPILE-ONLY | — | A typed `ScrollDelta` expression satisfies the contract. |
| PATH-039 | `rustui::gpui::ScrollDelta::Pixels` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/benches/relative_f0.rs:97`. | HARNESS-RUNTIME | — | Destructure the pixel delta and check its signed axes. |
| PATH-040 | `rustui::gpui::ScrollEvent` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/benches/relative_f0.rs:95`. | HARNESS-COMPILE-ONLY | — | A typed `ScrollEvent` expression satisfies the contract. |
| PATH-041 | `rustui::gpui::ScrollStrategy::Bottom` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:552`. | HARNESS-COMPILE-ONLY | — | Bind the `ScrollStrategy::Bottom` variant to its enum type. |
| PATH-042 | `rustui::gpui::ScrollStrategy::Top` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:546`. | HARNESS-COMPILE-ONLY | — | Bind the `ScrollStrategy::Top` variant to its enum type. |
| PATH-043 | `rustui::gpui::ScrollWheelEvent` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:442`. | HARNESS-COMPILE-ONLY | — | Compile the deprecated alias as a ScrollEvent. |
| PATH-044 | `rustui::gpui::SharedString` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:125`. | HARNESS-COMPILE-ONLY | — | A typed `SharedString` expression satisfies the contract. |
| PATH-045 | `rustui::gpui::Size` | Use the named type or variant in a typed expression. Source `apps/rustui-playground/src/f0_frame_capture.rs:22`. | HARNESS-COMPILE-ONLY | — | A typed `Size` expression satisfies the contract. |
| PATH-046 | `rustui::gpui::Styled` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:7`. | HARNESS-COMPILE-ONLY | — | A generic bound exercises the `Styled` trait name. |
| PATH-047 | `rustui::gpui::TestAppContext` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/benches/relative_f0.rs:122`. | HARNESS-COMPILE-ONLY | test-support | A typed `TestAppContext` expression satisfies the contract. |
| PATH-048 | `rustui::gpui::TextStyle` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:176`. | HARNESS-COMPILE-ONLY | — | A typed `TextStyle` expression satisfies the contract. |
| PATH-049 | `rustui::gpui::TouchPhase` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/scripted.rs:4`. | HARNESS-COMPILE-ONLY | — | A typed `TouchPhase` expression satisfies the contract. |
| PATH-050 | `rustui::gpui::TouchPhase::Ended` | Use the named type or variant in a typed expression. Source `apps/rustui-playground/src/f0_frame_capture.rs:80`. | HARNESS-COMPILE-ONLY | — | Bind the `TouchPhase::Ended` variant to its enum type. |
| PATH-051 | `rustui::gpui::TouchPhase::Moved` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:451`. | HARNESS-COMPILE-ONLY | — | Bind the `TouchPhase::Moved` variant to its enum type. |
| PATH-052 | `rustui::gpui::TouchPhase::Started` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:449`. | HARNESS-COMPILE-ONLY | — | Bind the `TouchPhase::Started` variant to its enum type. |
| PATH-053 | `rustui::gpui::UniformListScrollHandle` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:180`. | HARNESS-COMPILE-ONLY | — | A typed `UniformListScrollHandle` expression satisfies the contract. |
| PATH-054 | `rustui::gpui::VisualTestContext` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/benches/relative_f0.rs:33`. | HARNESS-COMPILE-ONLY | test-support | A typed `VisualTestContext` expression satisfies the contract. |
| PATH-055 | `rustui::gpui::VisualTestContext::from_window` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:855`. | HARNESS-RUNTIME | test-support, test windows | Check that two contexts update their own windows. |
| PATH-056 | `rustui::gpui::Window` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:369`. | HARNESS-COMPILE-ONLY | — | A typed `Window` expression satisfies the contract. |
| PATH-057 | `rustui::gpui::WindowBounds::Fullscreen` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:769`. | HARNESS-RUNTIME | — | Match Fullscreen and compare its contained bounds. |
| PATH-058 | `rustui::gpui::WindowOptions` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0.rs:768`. | HARNESS-COMPILE-ONLY | — | A typed `WindowOptions` expression satisfies the contract. |
| PATH-059 | `rustui::gpui::div` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-playground/src/stories/theme_reload_tests.rs:6`. | HARNESS-RUNTIME | test-support, headless draw | Observe the child of a constructed div in a test view. |
| PATH-060 | `rustui::gpui::fast_coalesce_enabled` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/motion.rs:45`. | HARNESS-RUNTIME | isolated environment | Compare the flag with a known immediate/coalescing configuration. |
| PATH-061 | `rustui::gpui::fast_g5_profile_enabled` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/motion.rs:44`. | HARNESS-RUNTIME | isolated environment | Check the macOS profile default and opt-out in fresh processes. |
| PATH-062 | `rustui::gpui::fast_latency_tick` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:608`. | HARNESS-RUNTIME | — | Compare successive clock values for nondecreasing order. |
| PATH-063 | `rustui::gpui::p2_work::Snapshot` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/audit.rs:89`. | NEEDS-OTHER | p2-counters | The snapshot type is behind the Fast counter feature. |
| PATH-064 | `rustui::gpui::p2_work::snapshot` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/audit.rs:260`. | NEEDS-OTHER | p2-counters | Reading a counter delta requires the gated counter module. |
| PATH-065 | `rustui::gpui::point` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/benches/relative_f0.rs:133`. | HARNESS-RUNTIME | — | Compare both point coordinates independently. |
| PATH-066 | `rustui::gpui::px` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/benches/relative_f0.rs:133`. | HARNESS-RUNTIME | — | Round-trip signed and fractional pixel values. |
| PATH-067 | `rustui::gpui::rgb` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/motion.rs:163`. | HARNESS-RUNTIME | — | Inspect the normalized channels and opacity. |
| PATH-068 | `rustui::gpui::size` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:766`. | HARNESS-RUNTIME | — | Check unequal width and height independently. |
| PATH-069 | `rustui::gpui::test` | Expand in the macro case below. Source `apps/rustui-lab/benches/relative_f0.rs:121`. | HARNESS-RUNTIME | test-support, headless draw | Check the test context supplied to a mounted macro fixture. |
| PATH-070 | `rustui::gpui_component::ActiveTheme` | Resolve the trait in a bound and exercise its method in the source fixture. Source `apps/rustui-lab/src/g0.rs:111`. | HARNESS-RUNTIME | test-support, theme | Read the active theme through the bound after startup. |
| PATH-071 | `rustui::gpui_component::Root` | Use the named type or variant in a typed expression. Source `apps/rustui-playground/src/stories/theme_reload_tests.rs:8`. | HARNESS-COMPILE-ONLY | — | A typed `Root` expression satisfies the contract. |
| PATH-072 | `rustui::gpui_component::Root::new` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0.rs:853`. | HARNESS-RUNTIME | test-support, test window, theme | Compare the root content ID with the supplied host entity. |
| PATH-073 | `rustui::gpui_component::init` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/benches/relative_f0.rs:23`. | HARNESS-RUNTIME | test-support | Observe Kit global registration on an initially empty app. |
| PATH-074 | `rustui::gpui_component::input::EditorState` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/scripted.rs:40`. | HARNESS-COMPILE-ONLY | — | A typed `input::EditorState` expression satisfies the contract. |
| PATH-075 | `rustui::gpui_component::input::IndentationRules` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/headless_enter.rs:147`. | HARNESS-COMPILE-ONLY | — | A typed `input::IndentationRules` expression satisfies the contract. |
| PATH-076 | `rustui::gpui_component::input::IndentationRules::new` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/headless_enter.rs:152`. | HARNESS-RUNTIME | — | Infer regex types via parse and check the two patterns. |
| PATH-077 | `rustui::gpui_component::input::InputState` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/idle_fixture.rs:18`. | HARNESS-COMPILE-ONLY | — | A typed `input::InputState` expression satisfies the contract. |
| PATH-078 | `rustui::gpui_component::input::Position` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/headless_enter.rs:193`. | HARNESS-COMPILE-ONLY | — | A typed `input::Position` expression satisfies the contract. |
| PATH-079 | `rustui::gpui_component::input::Position::new` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/headless_edits.rs:142`. | HARNESS-RUNTIME | — | Read line and character back as distinct coordinates. |
| PATH-080 | `rustui::gpui_component::input::language_config::LanguageConfig` | Use the named type or variant in a typed expression. Source `apps/rustui-lab/src/g0/headless_enter.rs:147`. | HARNESS-COMPILE-ONLY | — | A typed `input::language_config::LanguageConfig` expression satisfies the contract. |
| PATH-081 | `rustui::gpui_component::input::language_config::LanguageConfig::default` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/headless_enter.rs:155`. | HARNESS-RUNTIME | — | Inspect default bracket pairs and absent indentation rules. |
| PATH-082 | `rustui::gpui_component::input::set_language_config` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/headless_enter.rs:147`. | HARNESS-RUNTIME | test-support, editor | Check the effect of a registered rule on an editor edit. |
| PATH-083 | `rustui::gpui_component::input::start_syntax_context_probe` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/headless_enter.rs:178`. | HARNESS-RUNTIME | test-support, syntax fixture | Start counting on the editor thread and trigger a syntax lookup. |
| PATH-084 | `rustui::gpui_component::input::take_syntax_context_probe` | Call with the argument types at the source site and assert the returned value or effect. Source `apps/rustui-lab/src/g0/headless_enter.rs:180`. | HARNESS-RUNTIME | test-support, syntax fixture | Read nonzero lookup counts and verify that taking resets them. |

## Type compatibility

| ID | Source | Consumer case | Primary plan | Secondary needs | Reason |
| --- | --- | --- | --- | --- | --- |
| TYPE-001 | `examples/external-consumer/src/main.rs:32` | Assign Kit init to fn(&mut rustui::gpui::App). Invoke through the typed pointer in a GPUI test app. | HARNESS-RUNTIME | test-support | Call the typed initializer and check app globals. |
| TYPE-002 | `apps/rustui-lab/benches/relative_f0.rs:23` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. | HARNESS-RUNTIME | test-support, theme | Check dark theme activation in the same relative F0 app as Kit init. |
| TYPE-003 | `apps/rustui-lab/measurements/p2_minimal.rs:153` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. | NEEDS-OTHER | native app, theme | The minimal host initializes Kit but omits the required RustUI theme call. Clarify the fixture. |
| TYPE-004 | `apps/rustui-lab/src/g0/motion.rs:113` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. | HARNESS-RUNTIME | test-support, theme | Check dark theme activation in the same motion app as Kit init. |
| TYPE-005 | `apps/rustui-lab/src/g0/scripted.rs:82` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. | HARNESS-RUNTIME | test-support, theme | Check dark theme activation in the same scripted input app as Kit init. |
| TYPE-006 | `apps/rustui-lab/src/g0.rs:839` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. | HARNESS-RUNTIME | test-support, theme | Check dark theme activation in the same matched typing app as Kit init. |
| TYPE-007 | `apps/rustui-lab/src/g0.rs:883` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. | HARNESS-RUNTIME | test-support, theme | Check dark theme activation in the same normal input app as Kit init. |
| TYPE-008 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:197` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. | HARNESS-RUNTIME | test-support, theme | Check light theme activation in the same reload app as Kit init. |
| TYPE-009 | `apps/rustui-playground/src/story_smoke_tests.rs:10` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. | HARNESS-RUNTIME | test-support, theme | Check dark theme activation in the same acceptance gallery app as Kit init. |
| TYPE-010 | `apps/rustui-playground/src/story_smoke_tests.rs:350` | Kit init and RustUI theme startup share the same mutable App. Recreate the call with its concrete consumer types. | HARNESS-RUNTIME | test-support, theme | Check dark theme activation in the same story smoke app as Kit init. |
| TYPE-011 | `apps/rustui-lab/src/g0/motion.rs:120` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Mount the Lab Benchmark owner in Root for motion. The concrete fixture is outside the SDK. |
| TYPE-012 | `apps/rustui-lab/src/g0/scripted.rs:108` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Mount the Lab Benchmark owner in Root for scripted input. The concrete fixture is outside the SDK. |
| TYPE-013 | `apps/rustui-lab/src/g0.rs:853` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Mount the Lab Benchmark owner in Root for matched typing. The concrete fixture is outside the SDK. |
| TYPE-014 | `apps/rustui-lab/src/g0.rs:891` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Mount the Lab Benchmark owner in Root for idle. The concrete fixture is outside the SDK. |
| TYPE-015 | `apps/rustui-lab/src/g0.rs:906` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Mount the Lab Benchmark owner in Root for typing. The concrete fixture is outside the SDK. |
| TYPE-016 | `apps/rustui-lab/src/g0.rs:926` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Mount the Lab Benchmark owner in Root for drag. The concrete fixture is outside the SDK. |
| TYPE-017 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:219` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Mount the reload Harness entity in Root. The concrete fixture is outside the SDK. |
| TYPE-018 | `apps/rustui-playground/src/story_smoke_tests.rs:24` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Mount the gallery Playground entity in Root. The concrete fixture is outside the SDK. |
| TYPE-019 | `apps/rustui-playground/src/story_smoke_tests.rs:367` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Mount the story-list Playground entity in Root. The concrete fixture is outside the SDK. |
| TYPE-020 | `apps/rustui-playground/src/story_smoke_tests.rs:389` | RustUI owner entities and the GPUI window and context pass to the Kit Root constructor. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Mount the individual StoryHost entity in Root. The concrete fixture is outside the SDK. |
| TYPE-021 | `apps/rustui-lab/src/g0.rs:768` | Use RustUI WindowOptions with GPUI Bounds and fullscreen variant. Recreate the call with its concrete consumer types. | HARNESS-COMPILE-ONLY | — | The builder must accept fullscreen GPUI options. The contract ends at the call. |
| TYPE-022 | `apps/rustui-lab/src/g0/headless_edits.rs:142` | Use Kit editor coordinates in the RustUI Lab fixture and observe the editor entity in GPUI. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, editor | Use the Lab edit position in the Lab-only ScriptedFixture. An external equivalent is needed. |
| TYPE-023 | `apps/rustui-lab/src/g0/headless_enter.rs:9` | Use Kit editor coordinates in the RustUI Lab fixture and observe the editor entity in GPUI. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, editor | Use the Lab Enter position in the Lab-only ScriptedFixture. An external equivalent is needed. |
| TYPE-024 | `apps/rustui-lab/src/g0/scripted.rs:89` | Use Kit editor coordinates in the RustUI Lab fixture and observe the editor entity in GPUI. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, editor | Observe creation of the editor in the Lab-only ScriptedFixture. An external equivalent is needed. |
| TYPE-025 | `apps/rustui-lab/src/g0/scripted.rs:128` | Use Kit editor coordinates in the RustUI Lab fixture and observe the editor entity in GPUI. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, editor | Set the scripted cursor in the Lab-only ScriptedFixture. An external equivalent is needed. |
| TYPE-026 | `apps/rustui-lab/benches/relative_f0.rs:90` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Read the bench-local Rows host through a Kit root. The concrete fixture is outside the SDK. |
| TYPE-027 | `apps/rustui-lab/benches/relative_f0.rs:128` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Read the bench-local Editor host through a Kit root. The concrete fixture is outside the SDK. |
| TYPE-028 | `apps/rustui-lab/benches/relative_f0.rs:174` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Read the bench-local idle Panels host through a Kit root. The concrete fixture is outside the SDK. |
| TYPE-029 | `apps/rustui-lab/benches/relative_f0.rs:189` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Read the bench-local forced Panels host through a Kit root. The concrete fixture is outside the SDK. |
| TYPE-030 | `apps/rustui-lab/measurements/p2_minimal.rs:155` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. | NEEDS-OTHER | native window | Read the minimal Quad host through Root. The cited arm opens a bare host. The concrete fixture is outside the SDK. |
| TYPE-031 | `apps/rustui-lab/src/g0.rs:351` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Read the Lab Benchmark component through Root. The concrete fixture is outside the SDK. |
| TYPE-032 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:203` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Read the reload Swatch component through Root. The concrete fixture is outside the SDK. |
| TYPE-033 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:212` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Read the FoundationAdditions watcher component through Root. The concrete fixture is outside the SDK. |
| TYPE-034 | `apps/rustui-playground/src/story_smoke_tests.rs:23` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Read the gallery Playground component through Root. The concrete fixture is outside the SDK. |
| TYPE-035 | `apps/rustui-playground/src/story_smoke_tests.rs:366` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Read the story-list Playground component through Root. The concrete fixture is outside the SDK. |
| TYPE-036 | `apps/rustui-playground/src/story_smoke_tests.rs:388` | Install RustUI component hosts into GPUI entities and read them across the Kit root. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, test window | Read the individual StoryHost component through Root. The concrete fixture is outside the SDK. |
| TYPE-037 | `apps/rustui-lab/src/g0/idle_fixture.rs:18` | Read and focus Kit InputState using a GPUI App and Window. Recreate the call with its concrete consumer types. | NEEDS-NATIVE-WINDOW | Kit InputState, focus | Observe the native idle field entity and focus it. |
| TYPE-038 | `apps/rustui-lab/src/g0/idle_fixture.rs:27` | Read and focus Kit InputState using a GPUI App and Window. Recreate the call with its concrete consumer types. | NEEDS-NATIVE-WINDOW | Kit InputState, focus | Obtain the idle field handle and check focus in the live window. |
| TYPE-039 | `apps/rustui-lab/src/g0/idle_fixture.rs:28` | Read and focus Kit InputState using a GPUI App and Window. Recreate the call with its concrete consumer types. | NEEDS-NATIVE-WINDOW | Kit InputState, focus | Request idle window focus and verify the current target. |
| TYPE-040 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:97` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. | HARNESS-RUNTIME | test-support, theme | Read light mode, revision and background from the active theme. |
| TYPE-041 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:117` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. | HARNESS-RUNTIME | test-support, headless draw | Compare scaled quad geometry and solid color in the painted scene. |
| TYPE-042 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:223` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, headless draw, theme file | Inspect the swatch on initial paint. The concrete watcher is private to Playground. |
| TYPE-043 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:238` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, headless draw, theme file | Inspect the swatch before polling. The concrete watcher is private to Playground. |
| TYPE-044 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:246` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, headless draw, theme file | Inspect the swatch after reload. The concrete watcher is private to Playground. |
| TYPE-045 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:265` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, headless draw, theme file | Inspect the swatch after stopping. The concrete watcher is private to Playground. |
| TYPE-046 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:275` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, headless draw, theme file | Inspect the swatch after invalid JSON. The concrete watcher is private to Playground. |
| TYPE-047 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:306` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, headless draw, theme file | Inspect the swatch after recovery. The concrete watcher is private to Playground. |
| TYPE-048 | `apps/rustui-playground/src/stories/theme_reload_tests.rs:344` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. | NEEDS-OTHER | test-support, headless draw, theme file | Inspect the swatch after unmount. The concrete watcher is private to Playground. |
| TYPE-049 | `apps/rustui-playground/src/story_smoke_tests.rs:218` | Pass GPUI-derived colors or paint geometry to RustUI rendering or theme assertions. Recreate the call with its concrete consumer types. | HARNESS-RUNTIME | test-support, simulated input | Check the active mode after a simulated theme selection. |


## Re-exported macros

| ID | Macro | Consumer case | Primary plan | Secondary needs | Reason |
| --- | --- | --- | --- | --- | --- |
| MACRO-001 | `rustui::gpui::test` | Enable rustui/test-support. Expand the attribute on a test taking a `rustui::gpui::TestAppContext`, mount a RustUI view and verify the resulting element. | — | — | Pilot pass, excluded from planning. |
| MACRO-002 | `rustui::component` | Expand on a consumer-owned state type and dispatch a generated action. Use the external-consumer example at examples/external-consumer/src/main.rs:6. | — | — | Pilot pass, excluded from planning. |
| MACRO-003 | `rustui::VStack!` | Expand a nested stack with conditional children and verify the resulting view composition. See crates/rustui/examples/view_composition.rs:20. | HARNESS-RUNTIME | test-support, headless draw | Toggle a conditional child and compare the mounted stack labels. |
| MACRO-004 | `rustui::HStack!` | Expand the nested horizontal stack and verify the resulting view order. See crates/rustui/examples/view_composition.rs:22. | HARNESS-RUNTIME | test-support, headless draw | Check the child order of the nested horizontal stack. |

The first case covers the whole-crate macro used in the inventory. The remaining cases cover macros re-exported directly by RustUI. There are no derive cases from the scanned whole-crate paths.

## External-consumer pilot

15 Dec 2026 · LOCAL on macOS arm64 · Rust 1.100.1 · foundation `c38467b0` plus these harness tests. The [typed App control](../../../../examples/external-consumer/src/main.rs#L32) (PATH-003) passed before any edit. It counts only as compilation. The pilot added three runtime checks out of the 136 other requirements. At that checkpoint 133 remained unverified.

| Case | Feature selection | Local result and observed behavior |
|---|---|---|
| [PATH-007](../../../../examples/external-consumer/src/main.rs#L51) | Default | PASS. `Bounds::new` preserved both coordinates and both dimensions for the 1200 × 800 fullscreen input and a second, asymmetric origin. |
| [MACRO-001](../../../../examples/external-consumer/tests/mounted_view.rs#L16) | `rustui/test-support` | PASS. The external `#[rustui::gpui::test]` expansion supplied a test app. Drawing a mounted RustUI `Text` produced the expected label in the test window’s accessibility tree. |
| [MACRO-002](../../../../examples/external-consumer/src/main.rs#L62) | Default | PASS. Dispatching the example counter’s generated action changed the public count from 0 to 1 and requested notification. The consumer directly calls the doc-hidden [`Action::dispatch`](../../../../crates/rustui-core/src/actions.rs#L43). Notification delivery, button-event routing and Kit initialization remain outside this assertion. |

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

## Batch 1 results

**Local runtime coverage went from 3/136 to 13/136.** At that checkpoint 123 remained unverified, including 35 more runtime candidates. PATH-003 is a separate compile control. R-LATEST-V remains open.

All ten tests exercise shared macOS, Linux and Windows APIs. Only macOS arm64 ran, with Rust 1.100.1. The selection uses the [re-export inventory](REEXPORT-USES.md) reference counts, including imports. The eight most referenced runtime paths were selected first. Among paths with four references, key parsing and RGB conversion exercise different value contracts. Each ID links to its own assertion. PATH-069 checks the macro-supplied context independently of the pilot.

| ID | References and selection reason | Features | Command | Result | Observed | Outside this check |
|---|---|---|---|---|---|---|
| [PATH-017](../../../../examples/external-consumer/src/main.rs#L76) | 4 · typing and shortcuts | Default | A | PASS | Parsed x, backspace and Ctrl-Shift-X, rejected an invalid prefix | Keyboard delivery, IME |
| [PATH-018](../../../../examples/external-consumer/src/main.rs#L89) | 6 · unmodified clicks | Default | A | PASS | All five modifier flags default to false | OS modifier mapping |
| [PATH-055](../../../../examples/external-consumer/tests/mounted_view.rs#L34) | 6 · test window selection | `rustui/test-support` | B | PASS | Two contexts target the supplied handles and keep titles separate | Native title bars or focus |
| [PATH-065](../../../../examples/external-consumer/src/main.rs#L99) | 20 · click coordinates | Default | A | PASS | Point retains x = 100 and y = 30 | Hit testing |
| [PATH-066](../../../../examples/external-consumer/src/main.rs#L106) | 57 · logical dimensions | Default | A | PASS | Signed, fractional and zero pixel values round-trip to f32 | Device scaling |
| [PATH-067](../../../../examples/external-consumer/src/main.rs#L113) | 4 · two card colors | Default | A | PASS | Both RGB inputs yield the expected normalized channels and unit alpha | Displayed pixels |
| [PATH-068](../../../../examples/external-consumer/src/main.rs#L125) | 12 · window dimensions | Default | A | PASS | Size retains width 1200 and height 800 | Window resizing |
| [PATH-069](../../../../examples/external-consumer/tests/mounted_view.rs#L48) | 22 · external test attribute | `rustui/test-support` | B | PASS | The macro passes the test name, the single test window mounts the expected label | Native accessibility delivery |
| [PATH-072](../../../../examples/external-consumer/tests/mounted_view.rs#L67) | 10 · Kit content hosting | `rustui/test-support` | B then C | PASS on C | Root retains the supplied ComponentHost entity ID and exposes its text after drawing | Private Lab owner fixtures, overlays, pixels |
| [PATH-073](../../../../examples/external-consumer/tests/mounted_view.rs#L82) | 10 · Kit startup | `rustui/test-support` | B | PASS | Calling Kit init on the same app changes GlobalState from absent to present | All other registrations or theme activation |

Each case passed its own preflight on the unchanged pilot harness. The first command ran once per default case and the second once per test-support case.

```sh
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --bin rustui-external-consumer-example --no-run
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --features rustui/test-support --test mounted_view --no-run
```

Run from the checkout root. The commands below are the PATH-003 control, A, B and C in order.

```sh
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo check --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --bin rustui-external-consumer-example -- --test-threads=1
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --features rustui/test-support --test mounted_view -- --test-threads=1
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --features rustui/test-support --test mounted_view -- --test-threads=1 --exact path_072_root_retains_the_supplied_host
```

The control passed. A passed 8/8 including PATH-007 and MACRO-002. B passed 4/5 including MACRO-001. Both selections had zero ignored and zero filtered. B exited 101 on PATH-072 because the test held a mutable root borrow during drawing (`cannot update gpui_base::root::Root while it is already being updated`, [entity_map.rs:197](../../../../crates/rustui-gpui-fast/src/app/entity_map.rs#L197)). The test now reads the ID through a window context before drawing. C passed that case alone, 1 passed, 0 ignored, 4 filtered. The filtered cases receive credit only from B.

These external tests run separately from `scripts/check.sh`. The [CI consumer step](../../../../scripts/verify-release.sh#L133) only checks compilation.

## Batch 2 results

**15 Dec 2026 · LOCAL on macOS arm64 · Rust 1.100.1.** LEDGER-3 runtime coverage rose from **13/136 to 23/136**. At that checkpoint 113 cases remained unverified, including 25 planned for HARNESS-RUNTIME. No reclassifications. PATH-003 remains a separate compile control. R-LATEST-V stays open.

The [reference inventory](REEXPORT-USES.md) records four references apiece for five remaining runtime paths and three apiece for another five. These were the ten most referenced remaining paths. The counts include imports. All ten cases apply to macOS, Linux and Windows. Linux and Windows were untested. Each link opens the corresponding external assertion.

| Case | References and reason for selection | Features | Suite | Result | Observed | Outside this check |
|---|---|---|---|---|---|---|
| [PATH-004](../../../../examples/external-consumer/tests/mounted_view.rs#L91) | 3 · shared app entity access | `rustui/test-support` | B | PASS | An AppContext bound creates an entity. Updating it through the test context changes the app’s read from 41 to 42. | Observer delivery |
| [PATH-027](../../../../examples/external-consumer/src/main.rs#L141) | 4 · drag start | Default | A | PASS | Mouse down retains the position, left button and single click. The event reports a focusing click. | Actual focus or routing |
| [PATH-028](../../../../examples/external-consumer/src/main.rs#L159) | 3 · hover and drag | Default | A | PASS | Mouse move preserves the position and button. Only the left-held sample reports dragging. | Native pointer capture |
| [PATH-029](../../../../examples/external-consumer/src/main.rs#L177) | 3 · drag release | Default | A | PASS | Mouse up returns the release coordinates, left button and single click. | Drop handling |
| [PATH-030](../../../../examples/external-consumer/src/main.rs#L194) | 4 · scroll gestures | Default | A | PASS | Scroll retains the target, started/moved phase and signed vertical deltas of −500 and +500 pixels. | Viewport movement |
| [PATH-037](../../../../examples/external-consumer/src/main.rs#L240) | 3 · scene construction | Default | A | PASS | An empty scene starts with zero operations and empty primitive lists, then accepts one 10 × 10 quad with its original bounds. | GPU output or replay |
| [PATH-039](../../../../examples/external-consumer/src/main.rs#L213) | 4 · precise scrolling | Default | A | PASS | Signed pixel deltas preserve both axes at line heights 12 and 24. | Line-unit conversion or event coalescing |
| [PATH-079](../../../../examples/external-consumer/src/main.rs#L229) | 3 · editor coordinates | Default | A | PASS | Position keeps zero and distinct line and character indices. | Text encoding or cursor placement |
| [PATH-083](../../../../examples/external-consumer/tests/mounted_view.rs#L131) | 4 · starting syntax counts | `rustui/test-support` | B | PASS | Restarting between two JSON string lookups yields [1, 0, 0] for the second interval. | Other grammars or thread isolation |
| [PATH-084](../../../../examples/external-consumer/tests/mounted_view.rs#L143) | 4 · reading syntax counts | `rustui/test-support` | B | PASS | Taking after two JSON string lookups yields [2, 1, 0]. A further lookup without restarting gives [0, 0, 0] on the next take. | Timeout handling or editing latency |

The [three syntax counters](../../../../crates/rustui-gpui-component/src/input/syntax_context.rs#L87) count lookups, parse attempts and budget expirations, in that order. Both tests query a Kit editor with unchanged JSON in a headless window. The event tests construct and inspect values without sending native input.

### Batch 2 commands and counts

Run from the checkout root in the order PATH-003, A, B. Both complete suites ran once before edits and once after adding the assertions. The PATH-072 filter from batch 1 was unused. There is no new target.

```sh
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo check --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --bin rustui-external-consumer-example -- --test-threads=1
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --features rustui/test-support --test mounted_view -- --test-threads=1
```

| Run | PATH-003 | A · default | B · rustui/test-support | Failed / ignored / filtered in each suite |
|---|---|---:|---:|---|
| Baseline `ddcf1b7b` | PASS | 8/8 | 5/5 | 0 / 0 / 0 |
| Batch 2 | PASS | 15/15 | 8/8 | 0 / 0 / 0 |

Before editing, the [two preflight commands](#batch-1-results) ran separately for each selected ID with its corresponding target and `--no-run`. All seven A and three B preflights passed. The following focused runs then passed 7/7 and 3/3 new assertions before the final full suites.

```sh
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --bin rustui-external-consumer-example -- --test-threads=1 path_027_ path_028_ path_029_ path_030_ path_037_ path_039_ path_079_
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --features rustui/test-support --test mounted_view -- --test-threads=1 path_004_ path_083_ path_084_
```

The workspace check and CI do not run these external assertions. The counts above come from the two consumer targets alone.

## Batch 3 results

**15 Dec 2026 · Local on macOS arm64 · Rust 1.100.1.** Runtime coverage increased from **23/136 to 33/136**. At that checkpoint 103 cases remained unverified, including 15 planned for HARNESS-RUNTIME. No cases required reclassification. R-LATEST-V stays open.

Selected all five remaining paths with two references, then five with one reference from the [re-export inventory](REEXPORT-USES.md). Counts include imports. PATH-061 exercises a single profile setting in fresh processes. PATH-060 combines several flags and remains a candidate for a separate case. The platform column indicates where each contract applies. Only macOS ran this batch.

| Case | References and selection reason | Features | Suite | Result | Observed | Outside this check | Applicable platforms |
|---|---|---|---|---|---|---|---|
| [PATH-024](../../../../examples/external-consumer/tests/mounted_view.rs#L156) | 2 · generic child composition | `rustui/test-support` | B | PASS | A child attached through the ParentElement bound appears in the headless accessibility tree. | Native accessibility delivery | macOS, Linux, Windows |
| [PATH-033](../../../../examples/external-consumer/src/main.rs#L276) | 2 · default drawing data | Default | A | PASS | A default quad has zero origin, extent and matching clipping bounds, with transparent border color. | Visibility in a rendered frame | macOS, Linux, Windows |
| [PATH-057](../../../../examples/external-consumer/src/main.rs#L285) | 1 · fullscreen configuration | Default | A | PASS | The fullscreen variant returns the original 1200 × 800 restore bounds. | A native fullscreen transition | macOS, Linux, Windows |
| [PATH-059](../../../../examples/external-consumer/tests/mounted_view.rs#L185) | 1 · mounting a GPUI div | `rustui/test-support` | B | PASS | A child div contributes a 41 × 29 quad in the requested color to the headless paint output. | GPU pixels | macOS, Linux, Windows |
| [PATH-061](../../../../examples/external-consumer/src/main.rs#L293) | 1 · startup profile defaults | Default | A | PASS | A fresh macOS process with the setting absent reports enabled. Another macOS process with the setting set to 0 reports disabled. Only the macOS branch ran. The Linux and Windows disabled defaults remain unverified. | Frame scheduling and performance | macOS default, Linux/Windows disabled |
| [PATH-062](../../../../examples/external-consumer/src/main.rs#L332) | 2 · read ordering for diagnostic timestamps | Default | A | PASS | Thirty-two successive comparisons report no decreasing tick. | Clock resolution, units or timing accuracy | macOS, Linux, Windows |
| [PATH-070](../../../../examples/external-consumer/tests/mounted_view.rs#L210) | 2 · reading the active Kit theme | `rustui/test-support` | B | PASS | A generic ActiveTheme bound returns the initialized Kit light mode. | RustUI theme synchronization or switching | macOS, Linux, Windows |
| [PATH-076](../../../../examples/external-consumer/src/main.rs#L342) | 1 · custom indentation patterns | Default | A | PASS | The increase rule matches a trailing opening brace and the decrease rule matches a leading closing brace. Both reject the nonmatching sample. | Indentation after Enter | macOS, Linux, Windows |
| [PATH-081](../../../../examples/external-consumer/src/main.rs#L353) | 1 · editor language defaults | Default | A | PASS | The default config has three expected bracket pairs, five auto-closing pairs and no custom indentation rules. | Actual insertions or language-specific defaults | macOS, Linux, Windows |
| [PATH-082](../../../../examples/external-consumer/tests/mounted_view.rs#L224) | 2 · changing editor configuration | `rustui/test-support` | B | PASS | An existing JSON editor first inserts « alone. After registering a pair it inserts «». | Indentation, key delivery or other editors | macOS, Linux, Windows |

### Batch 3 commands and counts

Run the following locked, offline commands from the checkout root for PATH-003, A and B, in order. The same targets ran unfiltered before and after the edits.

```sh
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo check --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --bin rustui-external-consumer-example -- --test-threads=1
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --features rustui/test-support --test mounted_view -- --test-threads=1
```

| Run | PATH-003 | A | B | Failed / ignored / filtered in each suite |
|---|---|---:|---:|---|
| Baseline `06bbfa6f` | PASS | 15/15 | 8/8 | 0 / 0 / 0 |
| Batch 3 | PASS | 21/21 | 12/12 | 0 / 0 / 0 |

Each of the six A cases and four B cases passed the [matching preflight command](#batch-1-results) on the unchanged harness. These focused runs passed all ten new assertions before the final full runs.

```sh
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --bin rustui-external-consumer-example -- --test-threads=1 path_033_ path_057_ path_061_ path_062_ path_076_ path_081_
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --features rustui/test-support --test mounted_view -- --test-threads=1 path_024_ path_059_ path_070_ path_082_
```

The external consumer targets run separately from the workspace check.

## Batch 4 results

**15 Dec 2026 · Local on macOS arm64 · Rust 1.100.1.** LEDGER-3 runtime coverage rose from **33/136 to 43/136**. At that checkpoint 93 cases remained unverified, including five planned for HARNESS-RUNTIME. No reclassifications. R-LATEST-V stays open.

PATH-060 had one recorded reference and was the only remaining named PATH in the [reference inventory](REEXPORT-USES.md). The other slots cover both stack macros and the consumer contracts for typed Kit startup, light and dark startup, window-context access, theme state, paint and simulated input. The remaining five TYPE cases repeat the same-App startup contract at other source sites.

All ten selected contracts apply to macOS, Linux and Windows with the chosen features. Only macOS ran. PATH-060 isolates the explicit overrides by disabling the profile in each fresh process. The carried PATH-061 result covers the macOS branch, including the macOS opt-out. The Linux and Windows disabled defaults remain unverified.

| Case | Reason for selection | Features | Suite | Result | Observed | Outside this check |
|---|---|---|---|---|---|---|
| [PATH-060](../../../../examples/external-consumer/src/main.rs#L368) | The last named runtime path in the re-export inventory | Default | A | PASS | With the profile off in fresh processes, coalescing is false if either immediate present or coalescing is off and true with both on. | Profile defaults, scheduler-driven coalescing, frame delivery and performance |
| [TYPE-001](../../../../examples/external-consumer/tests/mounted_view.rs#L273) | Typed Kit startup contract at the consumer entry point | `rustui/test-support` | B | PASS | Invoking fn(&mut rustui::gpui::App) installs Kit global state. | Other Kit registrations |
| [TYPE-002](../../../../examples/external-consumer/tests/mounted_view.rs#L283) | Dark startup sequence from relative F0 | `rustui/test-support` | B | PASS | One App runs Kit init and RustUI activation. Its Kit mode changes from Light to Dark and RustUI reports Dark. | The F0 workload |
| [TYPE-004](../../../../examples/external-consumer/tests/mounted_view.rs#L296) | Theme lookup across a GPUI window callback | `rustui/test-support` | B | PASS | A headless window callback reads Kit global state and Dark from both theme registries after startup. | The motion scene and its rendering |
| [TYPE-008](../../../../examples/external-consumer/tests/mounted_view.rs#L311) | Light startup sequence from the reload fixture | `rustui/test-support` | B | PASS | RustUI theme state changes from absent to Light on the same App initialized by Kit. Kit mode is Light. | File watching and reload |
| [TYPE-040](../../../../examples/external-consumer/tests/mounted_view.rs#L324) | Theme state used by the reload assertions | `rustui/test-support` | B | PASS | Two explicit light-theme activations expose the requested backgrounds and increment the revision once. | File events or invalidation of mounted views |
| [TYPE-041](../../../../examples/external-consumer/tests/mounted_view.rs#L366) | GPUI paint assertions on RustUI geometry and color | `rustui/test-support` | B | PASS | A RustUI swatch contributes a 41 × 29 logical quad in the requested color at simulated scale 2. | GPU output and physical scaling |
| [TYPE-049](../../../../examples/external-consumer/tests/mounted_view.rs#L386) | Theme registry read after a dispatched click | `rustui/test-support` | B | PASS | A simulated click runs the public theme activation and changes the active RustUI mode from Dark to Light. | Native input and the Playground theme menu |
| [MACRO-003](../../../../examples/external-consumer/tests/mounted_view.rs#L431) | Conditional vertical composition through the exported macro | `rustui/test-support` | B | PASS | A nested row appears between its siblings, then both row children disappear after toggling the condition. | Native presentation or other conditional forms |
| [MACRO-004](../../../../examples/external-consumer/tests/mounted_view.rs#L478) | Nested horizontal composition through the exported macro | `rustui/test-support` | B | PASS | Three children resolve to increasing x coordinates on the same row. | RTL order and native presentation |

### Batch 4 commands and counts

Run from the checkout root in the order PATH-003, A, B. Both suites ran unfiltered once on the starting tree and once on the completed harness. No new target was needed.

```sh
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo check --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --bin rustui-external-consumer-example -- --test-threads=1
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --features rustui/test-support --test mounted_view -- --test-threads=1
```

| Run | PATH-003 | A | B | Failed / ignored / filtered in each suite |
|---|---|---:|---:|---|
| Baseline `c51028e6` | PASS | 21/21 | 12/12 | 0 / 0 / 0 |
| Batch 4 | PASS | 22/22 | 21/21 | 0 / 0 / 0 |

All ten preflights used the [matching command for each suite](#batch-1-results) on the unchanged consumer. The focused A run passed its one new case. The first focused B build exited 101 with E0599 for `on_click` on `Stateful<E>`. The test module now imports `StatefulInteractiveElement`. The single rerun passed all nine selected tests.

```sh
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --bin rustui-external-consumer-example -- --test-threads=1 path_060_
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --features rustui/test-support --test mounted_view -- --test-threads=1 theme_and_composition::
```

The workspace check runs separately from the two external targets.

## Batch 5 results

**15 Dec 2026 · Local on macOS arm64 · Rust 1.100.1.** Inventory coverage rose from **43/136 to 48/136**. No cases required reclassification.

The five source sites call the same public Kit initializer and RustUI dark-theme activation on a mutable GPUI App. One external fixture checks that contract and reads both registries after the startup callback returns. The proof covers the shared startup sequence. The original app scenes and their subsequent behavior remain outside the fixture.

| Case | Source context | Features | Suite | Result |
|---|---|---|---|---|
| [TYPE-005](../../../../examples/external-consumer/tests/mounted_view.rs#L326) | Scripted input | `rustui/test-support` | B | PASS |
| [TYPE-006](../../../../examples/external-consumer/tests/mounted_view.rs#L326) | Matched typing | `rustui/test-support` | B | PASS |
| [TYPE-007](../../../../examples/external-consumer/tests/mounted_view.rs#L326) | Normal input | `rustui/test-support` | B | PASS |
| [TYPE-009](../../../../examples/external-consumer/tests/mounted_view.rs#L326) | Acceptance gallery | `rustui/test-support` | B | PASS |
| [TYPE-010](../../../../examples/external-consumer/tests/mounted_view.rs#L326) | Story smoke | `rustui/test-support` | B | PASS |

For each row, the assertion verifies that Kit global state is installed and that both Kit and RustUI report Dark. The contract applies to macOS, Linux and Windows. Only macOS arm64 ran.

Run these pinned, locked, offline commands from the checkout root for PATH-003, A and B, in order.

```sh
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo check --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --bin rustui-external-consumer-example -- --test-threads=1
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --features rustui/test-support --test mounted_view -- --test-threads=1
```

| Run | PATH-003 | A | B | Failed / ignored / filtered in each suite |
|---|---|---:|---:|---|
| Baseline `4fa2ae08` | PASS | 22/22 | 21/21 | 0 / 0 / 0 |
| Batch 5 | PASS | 22/22 | 22/22 | 0 / 0 / 0 |

Each case passed B's [preflight](#batch-1-results) with `--no-run` on the unchanged harness. The shared test passed this focused run before the final unfiltered suites.

```sh
python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test --manifest-path examples/external-consumer/Cargo.toml --profile headstart --locked --offline --features rustui/test-support --test mounted_view -- --test-threads=1 --exact theme_and_composition::shared_dark_startup_preserves_kit_state
```

## Runtime set summary

**48 of 136 inventory entries covered locally, 88 open.** PATH-003 is separate. The 48 entries represent **39 distinct behaviors** under the grouping below. Each group counts the observable contract once across source sites and feature usage. Distinct operations such as restarting and taking the syntax counter stay separate.

| Shared behavior | Entries |
|---|---|
| Kit initialization installs application state | PATH-073, TYPE-001 |
| Kit initialization and RustUI theme activation share the same GPUI App, with light and dark examples | TYPE-002, TYPE-004, TYPE-005, TYPE-006, TYPE-007, TYPE-008, TYPE-009, TYPE-010 |
| The external GPUI test attribute supplies a context and supports mounting a view | PATH-069, MACRO-001 |

The other **36 entries** each count once. The batch tables give their exact assertions.

- Geometry and paint (9) — PATH-007, PATH-033, PATH-037, PATH-057, PATH-059, PATH-065, PATH-066, PATH-067, PATH-068.
- Input values (7) — PATH-017, PATH-018, PATH-027, PATH-028, PATH-029, PATH-030, PATH-039.
- App, window and composition (7) — PATH-004, PATH-024, PATH-055, PATH-072, MACRO-002, MACRO-003, MACRO-004.
- Configuration and diagnostics (3) — PATH-060, PATH-061, PATH-062.
- Editor behavior and values (6) — PATH-076, PATH-079, PATH-081, PATH-082, PATH-083, PATH-084.
- Theme access, updates and paint (4) — PATH-070, TYPE-040, TYPE-041, TYPE-049.

| Remaining primary category | Open entries |
|---|---:|
| HARNESS-RUNTIME | 0 |
| HARNESS-COMPILE-ONLY | 50 |
| NEEDS-NATIVE-WINDOW | 3 |
| NEEDS-RENDERING | 0 |
| NEEDS-PLATFORM | 0 |
| NEEDS-OTHER | 35 |
| **Total** | **88** |

All runtime evidence is local to macOS arm64. PATH-061 exercised the macOS default and opt-out. Its Linux and Windows disabled defaults remain unverified. No CI job compiles or runs the external consumer **test targets**. The separate [release consumer step](../../../../scripts/verify-release.sh#L133) checks the normal consumer build. R-LATEST-V stays open.
