use rustui::gpui;
use rustui::gpui_component;
use rustui::prelude::*;
use rustui::theme::{AppearanceMode, activate_theme, parse_theme};

#[component]
struct Counter {
    #[state(0)]
    count: i32,
    #[state(String::new())]
    name: String,
}

impl Counter {
    fn increment(&mut self) {
        self.count += 1;
    }
}

impl View for Counter {
    fn body(&self) -> impl View {
        VStack::new()
            .spacing(12.0)
            .child(Text(format!("Count: {}", self.count())))
            .child(Button("Increment", self.action(Self::increment)))
            .child(TextField("Your name", self.name_binding()).id("name"))
            .child(Text(format!("Name: {}", self.name())))
    }
}

fn main() {
    let _component_initializer: fn(&mut gpui::App) = gpui_component::init;
    let theme = parse_theme(include_str!("../../../themes/macos27.json"))
        .expect("bundled RustUI theme must be valid");
    RustUI::new()
        .window_size(420.0, 240.0)
        .title("RustUI source consumer")
        .on_launch(move |cx| {
            activate_theme(&theme, Some(AppearanceMode::Dark), cx)
                .expect("bundled RustUI theme must activate");
        })
        .run(Counter::default());
}

#[cfg(test)]
mod tests {
    use super::Counter;
    use rustui::gpui::{Bounds, point, px, size};

    #[test]
    fn path_007_bounds_preserve_origin_and_size() {
        for (x, y) in [(0., 0.), (-12., 24.)] {
            let bounds = Bounds::new(point(px(x), px(y)), size(px(1200.), px(800.)));
            assert_eq!(bounds.origin.x, px(x));
            assert_eq!(bounds.origin.y, px(y));
            assert_eq!(bounds.size.width, px(1200.));
            assert_eq!(bounds.size.height, px(800.));
        }
    }

    #[test]
    fn macro_002_dispatch_increments_and_notifies() {
        let mut counter = Counter::default();
        let increment = counter.action(Counter::increment);
        assert_eq!(counter.count(), 0);
        assert!(increment.dispatch(&mut counter).should_notify());
        assert_eq!(counter.count(), 1);
    }
}

#[cfg(test)]
mod consumer_paths {
    use rustui::gpui::{Keystroke, Modifiers, point, px, rgb, size};

    #[test]
    fn path_017_parses_typing_keys_and_chords() {
        for key in ["x", "backspace"] {
            let parsed = Keystroke::parse(key).unwrap();
            assert_eq!(parsed.key, key);
            assert!(!parsed.modifiers.modified());
        }
        let chord = Keystroke::parse("ctrl-shift-x").unwrap();
        assert_eq!(chord.key, "x");
        assert!(chord.modifiers.control && chord.modifiers.shift);
        assert!(Keystroke::parse("unknown-x").is_err());
    }

    #[test]
    fn path_018_default_modifiers_are_clear() {
        let modifiers = Modifiers::default();
        assert!(!modifiers.control);
        assert!(!modifiers.alt);
        assert!(!modifiers.shift);
        assert!(!modifiers.platform);
        assert!(!modifiers.function);
    }

    #[test]
    fn path_065_point_keeps_axes_in_order() {
        let position = point(px(100.), px(30.));
        assert_eq!(f32::from(position.x), 100.);
        assert_eq!(f32::from(position.y), 30.);
    }

    #[test]
    fn path_066_pixels_preserve_signed_fractions() {
        for value in [100., 30., 0., -0.25, 1.5] {
            assert_eq!(f32::from(px(value)), value);
        }
    }

    #[test]
    fn path_067_rgb_decodes_card_colors_as_opaque() {
        for (hex, bytes) in [
            (0x4284d6, [66., 132., 214.]),
            (0x789498, [120., 148., 152.]),
        ] {
            let color = rgb(hex);
            assert_eq!([color.r, color.g, color.b], bytes.map(|c| c / 255.));
            assert_eq!(color.a, 1.);
        }
    }

    #[test]
    fn path_068_size_keeps_width_and_height() {
        let dimensions = size(px(1200.), px(800.));
        assert_eq!(f32::from(dimensions.width), 1200.);
        assert_eq!(f32::from(dimensions.height), 800.);
    }
}

#[cfg(test)]
mod input_paths {
    use rustui::gpui::{
        MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PlatformInput, ScrollDelta,
        ScrollEvent, TouchPhase, point, px,
    };
    use rustui::gpui_component::input::Position;

    #[test]
    fn path_027_mouse_down_carries_the_initial_click() {
        let input = PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position: point(px(132.), px(132.)),
            click_count: 1,
            ..Default::default()
        });
        assert_eq!(input.kind_name(), "mouse_down");
        let PlatformInput::MouseDown(event) = input else {
            panic!("expected mouse down")
        };
        assert_eq!(event.button, MouseButton::Left);
        assert_eq!(event.position, point(px(132.), px(132.)));
        assert_eq!(event.click_count, 1);
        assert!(event.is_focusing());
    }

    #[test]
    fn path_028_mouse_move_distinguishes_hover_from_drag() {
        for button in [None, Some(MouseButton::Left)] {
            let input = PlatformInput::MouseMove(MouseMoveEvent {
                position: point(px(400.), px(47.)),
                pressed_button: button,
                ..Default::default()
            });
            assert_eq!(input.kind_name(), "mouse_move");
            let PlatformInput::MouseMove(event) = input else {
                panic!("expected mouse move")
            };
            assert_eq!(event.position, point(px(400.), px(47.)));
            assert_eq!(event.pressed_button, button);
            assert_eq!(event.dragging(), button.is_some());
        }
    }

    #[test]
    fn path_029_mouse_up_carries_the_release_position() {
        let input = PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position: point(px(162.), px(147.)),
            click_count: 1,
            ..Default::default()
        });
        assert_eq!(input.kind_name(), "mouse_up");
        let PlatformInput::MouseUp(event) = input else {
            panic!("expected mouse up")
        };
        assert_eq!(event.button, MouseButton::Left);
        assert_eq!(event.position, point(px(162.), px(147.)));
        assert_eq!(event.click_count, 1);
    }

    #[test]
    fn path_030_scroll_keeps_target_phase_and_direction() {
        for (phase, dy) in [(TouchPhase::Started, -500.), (TouchPhase::Moved, 500.)] {
            let input = PlatformInput::Scroll(ScrollEvent {
                position: point(px(900.), px(520.)),
                touch_phase: phase,
                delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
                ..Default::default()
            });
            assert_eq!(input.kind_name(), "scroll");
            let PlatformInput::Scroll(event) = input else {
                panic!("expected scroll")
            };
            assert_eq!(event.position, point(px(900.), px(520.)));
            assert_eq!(event.touch_phase, phase);
            assert_eq!(event.delta.pixel_delta(px(16.)), point(px(0.), px(dy)));
        }
    }

    #[test]
    fn path_039_pixel_delta_is_independent_of_line_height() {
        for (x, y) in [(0., -84.), (0., 84.), (-3.5, 4.25)] {
            let delta = ScrollDelta::Pixels(point(px(x), px(y)));
            assert!(delta.precise());
            let ScrollDelta::Pixels(offset) = delta else {
                panic!("expected pixel units")
            };
            assert_eq!(offset.x, px(x));
            assert_eq!(offset.y, px(y));
            for height in [12., 24.] {
                assert_eq!(delta.pixel_delta(px(height)), offset);
            }
        }
    }

    #[test]
    fn path_079_position_preserves_line_and_character() {
        for (line, character) in [(0, 0), (5002, 13), (7, 0)] {
            let position = Position::new(line, character);
            assert_eq!(position.line, line);
            assert_eq!(position.character, character);
        }
    }
}

#[cfg(test)]
#[test]
fn path_037_default_scene_starts_empty_and_accepts_a_quad() {
    use rustui::gpui::{Bounds, ContentMask, Quad, Scene, point, size};

    let mut scene = Scene::default();
    assert_eq!(scene.len(), 0);
    assert!(scene.shadows.is_empty());
    assert!(scene.quads.is_empty());
    assert!(scene.paths.is_empty());
    assert!(scene.underlines.is_empty());
    assert!(scene.monochrome_sprites.is_empty());
    assert!(scene.subpixel_sprites.is_empty());
    assert!(scene.polychrome_sprites.is_empty());
    assert!(scene.surfaces.is_empty());
    assert!(scene.native_views.is_empty());

    let bounds = Bounds::new(
        point(0.0.into(), 0.0.into()),
        size(10.0.into(), 10.0.into()),
    );
    scene.insert_primitive(Quad {
        bounds,
        content_mask: ContentMask { bounds },
        ..Default::default()
    });
    assert_eq!(scene.quads.len(), 1);
    assert_eq!(scene.quads[0].bounds, bounds);
}

#[cfg(test)]
mod value_and_profile_paths {
    use rustui::gpui::{
        Bounds, Quad, WindowBounds, fast_g5_profile_enabled, fast_latency_tick, point, px, size,
    };
    use rustui::gpui_component::input::{IndentationRules, language_config::LanguageConfig};

    #[test]
    fn path_033_default_quad_has_no_paintable_area() {
        let quad = Quad::default();
        assert_eq!(quad.bounds.origin, point(0.0.into(), 0.0.into()));
        assert_eq!(quad.bounds.size, size(0.0.into(), 0.0.into()));
        assert_eq!(quad.content_mask.bounds, quad.bounds);
        assert_eq!(quad.border_color.a, 0.);
    }

    #[test]
    fn path_057_fullscreen_retains_restore_bounds() {
        let bounds = Bounds::new(point(px(0.), px(0.)), size(px(1200.), px(800.)));
        let fullscreen = WindowBounds::Fullscreen(bounds);
        assert!(matches!(fullscreen, WindowBounds::Fullscreen(_)));
        assert_eq!(fullscreen.get_bounds(), bounds);
    }

    #[test]
    fn path_061_g5_profile_defaults_on_for_macos_and_can_be_disabled() {
        // The flag is cached per process. Rerun this test with each setting
        // in its own child, without mutating the current process environment.
        const CHILD: &str = "RUSTUI_CONSUMER_PATH_061_CHILD";
        const PROFILE: &str = "RUSTUI_G5_PROFILE";
        if std::env::var_os(CHILD).is_some() {
            let expected = cfg!(target_os = "macos") && std::env::var_os(PROFILE).is_none();
            assert_eq!(fast_g5_profile_enabled(), expected);
            return;
        }

        let binary = std::env::current_exe().unwrap();
        for profile in [None, Some("0")] {
            let mut child = std::process::Command::new(&binary);
            child
                .args([
                    "--exact",
                    concat!(
                        "value_and_profile_paths::",
                        "path_061_g5_profile_defaults_on_for_macos_and_can_be_disabled"
                    ),
                    "--test-threads=1",
                ])
                .env(CHILD, "1")
                .env_remove(PROFILE);
            if let Some(value) = profile {
                child.env(PROFILE, value);
            }
            let output = child.output().unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success() && stdout.contains("1 passed; 0 failed; 0 ignored"),
                "profile {profile:?}: {stdout}\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    #[test]
    fn path_062_latency_ticks_do_not_decrease() {
        let mut previous = fast_latency_tick();
        for _ in 0..32 {
            let next = fast_latency_tick();
            assert!(next >= previous);
            previous = next;
        }
    }

    #[test]
    fn path_076_indentation_rules_keep_both_patterns() {
        let rules = IndentationRules::new(r"\{\s*$".parse().unwrap(), r"^\}".parse().unwrap());
        let increase = rules.increase_indent_pattern.as_ref().unwrap();
        let decrease = rules.decrease_indent_pattern.as_ref().unwrap();
        assert!(increase.is_match("fn demo() { "));
        assert!(!increase.is_match("fn demo() {}"));
        assert!(decrease.is_match("}"));
        assert!(!decrease.is_match("fn demo() {}"));
    }

    #[test]
    fn path_081_default_language_config_supplies_pairing_rules() {
        let config = LanguageConfig::default();
        let pairs: Vec<_> = config
            .brackets
            .iter()
            .map(|pair| (pair.open.as_ref(), pair.close.as_ref()))
            .collect();
        assert_eq!(pairs, [("(", ")"), ("[", "]"), ("{", "}")]);
        assert!(config.indentation_rules.is_none());
        assert_eq!(config.auto_closing_pairs.unwrap().len(), 5);
    }
}

#[cfg(test)]
#[test]
fn path_060_coalescing_requires_immediate_and_coalescing_settings() {
    use rustui::gpui::{fast_coalesce_enabled, fast_immediate_enabled};

    const EXPECTED: &str = "RUSTUI_CONSUMER_PATH_060_EXPECTED";
    if let Ok(expected) = std::env::var(EXPECTED) {
        assert_eq!(fast_immediate_enabled(), expected.starts_with("1"));
        assert_eq!(fast_coalesce_enabled(), expected.ends_with("1"));
        return;
    }

    // Run each configuration before the process caches any of the flags.
    let binary = std::env::current_exe().unwrap();
    for (immediate, coalesce, expected) in [("0", "1", "00"), ("1", "0", "10"), ("1", "1", "11")] {
        let output = std::process::Command::new(&binary)
            .args([
                "--exact",
                "path_060_coalescing_requires_immediate_and_coalescing_settings",
                "--test-threads=1",
            ])
            .env(EXPECTED, expected)
            .env("RUSTUI_G5_PROFILE", "0")
            .env("GPUI_FAST_IMMEDIATE_PRESENT", immediate)
            .env("GPUI_FAST_IMMEDIATE_COALESCE", coalesce)
            .env_remove("GPUI_FAST_FORCE_LEGACY_LINK")
            .env_remove("GPUI_FAST_VIEW_DISPLAY_LINK")
            .env_remove("GPUI_FAST_NATIVE_SCHEDULER")
            .env_remove("GPUI_FAST_INPUT_SCOPED_DEMAND")
            .env_remove("GPUI_FAST_IMMEDIATE_ANY_CHANGE")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("1 passed; 0 failed; 0 ignored"),
            "immediate={immediate}, coalesce={coalesce}: {stdout}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
