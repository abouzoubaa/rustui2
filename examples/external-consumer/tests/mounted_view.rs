use rustui::gpui::{self, AppContext};
use rustui::gpui_component::{GlobalState, Root};
use rustui::prelude::Text;
use rustui::runtime::ComponentHost;
use rustui::theme::{AppearanceMode, activate_theme, parse_theme};

fn bundled_theme() -> rustui::theme::ThemeDocument {
    parse_theme(include_str!("../../../themes/macos27.json")).unwrap()
}

fn init_themed_app(cx: &mut gpui::TestAppContext) {
    let theme = bundled_theme();
    cx.update(|app| {
        rustui::gpui_component::init(app);
        activate_theme(&theme, Some(AppearanceMode::Dark), app).unwrap();
    });
}

#[rustui::gpui::test]
fn macro_001_mounts_a_text_label(cx: &mut gpui::TestAppContext) {
    init_themed_app(cx);
    let window = cx.add_window_with_accessibility(|_, cx| {
        ComponentHost::new(Text("External consumer label"), cx)
    });
    let tree = window
        .update(cx, |_, window, app| {
            window.draw(app).clear(app);
            window.debug_a11y_tree_json().expect("mounted view tree")
        })
        .unwrap();
    assert!(
        tree.contains(r#""label": "External consumer label""#),
        "{tree}"
    );
}

#[rustui::gpui::test]
fn path_055_visual_context_targets_the_given_window(cx: &mut gpui::TestAppContext) {
    let first = cx.add_window(|_, _| gpui::EmptyView);
    let second = cx.add_window(|_, _| gpui::EmptyView);
    let mut a = gpui::VisualTestContext::from_window(first.into(), cx);
    let mut b = gpui::VisualTestContext::from_window(second.into(), cx);
    a.update(|window, _| window.set_window_title("First"));
    b.update(|window, _| window.set_window_title("Second"));
    assert_eq!(a.window_title().as_deref(), Some("First"));
    assert_eq!(b.window_title().as_deref(), Some("Second"));
    assert_eq!(a.update(|w, _| w.window_handle()), first.into());
    assert_eq!(b.update(|w, _| w.window_handle()), second.into());
}

#[rustui::gpui::test]
fn path_069_macro_supplies_named_context(cx: &mut gpui::TestAppContext) {
    assert_eq!(
        cx.test_function_name(),
        Some("path_069_macro_supplies_named_context")
    );
    init_themed_app(cx);
    let window = cx
        .add_window_with_accessibility(|_, cx| ComponentHost::new(Text("Named test context"), cx));
    assert_eq!(cx.windows(), vec![window.into()]);
    window
        .update(cx, |_, window, app| {
            window.draw(app).clear(app);
            let tree = window.debug_a11y_tree_json().unwrap();
            assert!(tree.contains(r#""label": "Named test context""#), "{tree}");
        })
        .unwrap();
}

#[rustui::gpui::test]
fn path_072_root_retains_the_supplied_host(cx: &mut gpui::TestAppContext) {
    init_themed_app(cx);
    let owner = cx.new(|cx| ComponentHost::new(Text("Root content"), cx));
    let id = owner.entity_id();
    let window = cx.add_window_with_accessibility(|window, cx| Root::new(owner, window, cx));
    let mut context = gpui::VisualTestContext::from_window(window.into(), cx);
    context.update(|window, app| {
        assert_eq!(Root::read(window, app).view().entity_id(), id);
        window.draw(app).clear(app);
        let tree = window.debug_a11y_tree_json().unwrap();
        assert!(tree.contains(r#""label": "Root content""#), "{tree}");
    });
}

#[rustui::gpui::test]
fn path_073_kit_init_registers_global_state(cx: &mut gpui::TestAppContext) {
    cx.update(|app| {
        assert!(!app.has_global::<GlobalState>());
        rustui::gpui_component::init(app);
        assert!(app.has_global::<GlobalState>());
    });
}

#[rustui::gpui::test]
fn path_004_app_context_shares_entity_updates(cx: &mut gpui::TestAppContext) {
    fn make_counter(app: &mut impl AppContext) -> gpui::Entity<u32> {
        app.new(|_| 41)
    }

    let counter = cx.update(|app| make_counter(app));
    assert_eq!(cx.read_entity(&counter, |value, _| *value), 41);
    cx.update_entity(&counter, |value, _| *value += 1);
    cx.update(|app| assert_eq!(*counter.read(app), 42));
}

mod syntax_probes {
    use rustui::gpui::{self, AppContext};
    use rustui::gpui_component::input::{
        EditorMode, EditorState, InputModeKind, SyntaxContext, start_syntax_context_probe,
        take_syntax_context_probe,
    };

    fn with_json_editor(cx: &mut gpui::TestAppContext, check: impl FnOnce(&EditorState)) {
        cx.update(rustui::gpui_component::init);
        let window = cx.add_window(|_, _| gpui::EmptyView);
        window
            .update(cx, |_, window, app| {
                let editor = app.new(|cx| EditorState::new(window, cx).language("json"));
                editor.update(app, |editor, cx| {
                    editor.set_value(r#"{"key": "value"}"#, window, cx);
                    check(editor);
                });
            })
            .unwrap();
    }

    fn check_string(editor: &EditorState, offset: usize) {
        assert_eq!(
            EditorMode::editing_syntax_context(editor, offset),
            SyntaxContext::String
        );
    }

    #[rustui::gpui::test]
    fn path_083_start_resets_the_counting_interval(cx: &mut gpui::TestAppContext) {
        with_json_editor(cx, |editor| {
            start_syntax_context_probe();
            check_string(editor, 10);
            start_syntax_context_probe();
            check_string(editor, 11);
            // Restarting clears counters while the editor keeps its parsed tree.
            assert_eq!(take_syntax_context_probe(), [1, 0, 0]);
        });
    }

    #[rustui::gpui::test]
    fn path_084_take_returns_counts_and_stops_recording(cx: &mut gpui::TestAppContext) {
        with_json_editor(cx, |editor| {
            start_syntax_context_probe();
            check_string(editor, 10);
            check_string(editor, 11);
            assert_eq!(take_syntax_context_probe(), [2, 1, 0]);
            check_string(editor, 12);
            assert_eq!(take_syntax_context_probe(), [0, 0, 0]);
        });
    }
}

#[rustui::gpui::test]
fn path_024_parent_element_bound_mounts_a_child(cx: &mut gpui::TestAppContext) {
    use gpui::{IntoElement, ParentElement, Render, Window, div};

    fn add_child<P: ParentElement>(parent: P, child: impl IntoElement) -> P {
        parent.child(child)
    }

    struct Parent(gpui::AnyView);
    impl Render for Parent {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            add_child(div(), self.0.clone())
        }
    }

    init_themed_app(cx);
    let window = cx.add_window_with_accessibility(|_, cx| {
        let child = cx.new(|cx| ComponentHost::new(Text("ParentElement child"), cx));
        Parent(child.into())
    });
    window
        .update(cx, |_, window, app| {
            window.draw(app).clear(app);
            let tree = window.debug_a11y_tree_json().unwrap();
            assert!(tree.contains(r#""label": "ParentElement child""#), "{tree}");
        })
        .unwrap();
}

#[rustui::gpui::test]
fn path_059_div_paints_its_styled_rectangle(cx: &mut gpui::TestAppContext) {
    use gpui::{IntoElement, ParentElement, Render, Styled, Window, div, px, rgb};

    struct Swatch;
    impl Render for Swatch {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().child(div().w(px(41.)).h(px(29.)).bg(rgb(0x4284d6)))
        }
    }

    let window = cx.add_window(|_, _| Swatch);
    window
        .update(cx, |_, window, app| {
            window.draw(app).clear(app);
            let scale = window.scale_factor();
            assert!(window.painted_quads().iter().any(|quad| {
                (quad.bounds.size.width.0 - 41. * scale).abs() < 0.01
                    && (quad.bounds.size.height.0 - 29. * scale).abs() < 0.01
                    && quad.background.as_solid() == Some(rgb(0x4284d6).into())
            }));
        })
        .unwrap();
}

#[rustui::gpui::test]
fn path_070_active_theme_bound_reads_initialized_kit_theme(cx: &mut gpui::TestAppContext) {
    use rustui::gpui_component::{ActiveTheme, ThemeMode};

    fn read_mode(app: &impl ActiveTheme) -> ThemeMode {
        app.theme().mode
    }

    cx.update(|app| {
        rustui::gpui_component::init(app);
        assert_eq!(read_mode(app), ThemeMode::Light);
    });
}

#[rustui::gpui::test]
fn path_082_language_config_changes_the_next_edit(cx: &mut gpui::TestAppContext) {
    use gpui::EntityInputHandler;
    use rustui::gpui_component::input::{
        AutoClosingPair, EditorState, language_config::LanguageConfig, set_language_config,
    };

    cx.update(rustui::gpui_component::init);
    let window = cx.add_window(|_, _| gpui::EmptyView);
    window
        .update(cx, |_, window, app| {
            let editor = app.new(|cx| EditorState::new(window, cx).language("json"));
            editor.update(app, |state, cx| {
                state.replace_text_in_range(None, "«", window, cx);
                assert_eq!(state.value().as_ref(), "«");
                state.set_value("", window, cx);
            });

            set_language_config(
                "json",
                LanguageConfig::default().auto_closing_pairs([AutoClosingPair::new("«", "»")]),
                app,
            );

            editor.update(app, |state, cx| {
                state.replace_text_in_range(None, "«", window, cx);
                assert_eq!(state.value().as_ref(), "«»");
            });
        })
        .unwrap();
}

mod theme_and_composition {
    use super::{bundled_theme, init_themed_app};
    use rustui::gpui::{
        self, InteractiveElement, IntoElement, Render, StatefulInteractiveElement, Styled, Window,
        div, point, px, rgb,
    };
    use rustui::gpui_component::{GlobalState, Theme, ThemeMode};
    use rustui::layout::container::{Container, Surface};
    use rustui::runtime::ComponentHost;
    use rustui::theme::{AppearanceMode, activate_theme, registry::active_theme};
    use rustui::view::{EmptyView, View};
    use rustui::{HStack, VStack};

    #[rustui::gpui::test]
    fn type_001_typed_kit_initializer_registers_state(cx: &mut gpui::TestAppContext) {
        let init: fn(&mut gpui::App) = rustui::gpui_component::init;
        cx.update(|app| {
            assert!(!app.has_global::<GlobalState>());
            init(app);
            assert!(app.has_global::<GlobalState>());
        });
    }

    #[rustui::gpui::test]
    fn type_002_kit_and_dark_theme_start_in_same_app(cx: &mut gpui::TestAppContext) {
        let theme = bundled_theme();
        cx.update(|app: &mut gpui::App| {
            rustui::gpui_component::init(app);
            assert_eq!(Theme::global(app).mode, ThemeMode::Light);
            activate_theme(&theme, Some(AppearanceMode::Dark), app).unwrap();
            assert!(app.has_global::<GlobalState>());
            assert_eq!(Theme::global(app).mode, ThemeMode::Dark);
            assert_eq!(active_theme(app).unwrap().mode, AppearanceMode::Dark);
        });
    }

    #[rustui::gpui::test]
    fn type_004_dark_theme_is_available_in_the_motion_window_context(
        cx: &mut gpui::TestAppContext,
    ) {
        init_themed_app(cx);
        let window = cx.add_window(|_, _| gpui::EmptyView);
        window
            .update(cx, |_, _, app| {
                assert!(app.has_global::<GlobalState>());
                assert_eq!(active_theme(app).unwrap().mode, AppearanceMode::Dark);
                assert_eq!(Theme::global(app).mode, ThemeMode::Dark);
            })
            .unwrap();
    }

    #[rustui::gpui::test]
    fn type_008_kit_and_light_theme_start_in_same_app(cx: &mut gpui::TestAppContext) {
        let theme = bundled_theme();
        cx.update(|app| {
            rustui::gpui_component::init(app);
            assert!(active_theme(app).is_none());
            activate_theme(&theme, Some(AppearanceMode::Light), app).unwrap();
            assert!(app.has_global::<GlobalState>());
            assert_eq!(active_theme(app).unwrap().mode, AppearanceMode::Light);
            assert_eq!(Theme::global(app).mode, ThemeMode::Light);
        });
    }

    // TYPE-005, TYPE-006, TYPE-007, TYPE-009 and TYPE-010 share the same
    // concrete startup calls. The calling applications exercise separate scenes.
    #[rustui::gpui::test]
    fn shared_dark_startup_preserves_kit_state(cx: &mut gpui::TestAppContext) {
        let theme = bundled_theme();
        cx.update(|app: &mut gpui::App| {
            assert!(!app.has_global::<GlobalState>());
            assert!(active_theme(app).is_none());

            rustui::gpui_component::init(app);
            assert!(app.has_global::<GlobalState>());
            activate_theme(&theme, Some(AppearanceMode::Dark), app).unwrap();
        });

        // Read through a second update after the startup callback has returned.
        cx.update(|app| {
            assert!(app.has_global::<GlobalState>());
            assert_eq!(Theme::global(app).mode, ThemeMode::Dark);
            assert_eq!(active_theme(app).unwrap().mode, AppearanceMode::Dark);
        });
    }

    #[rustui::gpui::test]
    fn type_040_light_theme_exposes_background_and_revision(cx: &mut gpui::TestAppContext) {
        let mut theme = bundled_theme();
        cx.update(|app| {
            rustui::gpui_component::init(app);
            theme.platform_snapshot.appearance.light.window_background = "#124578".into();
            activate_theme(&theme, Some(AppearanceMode::Light), app).unwrap();
            let first = active_theme(app).unwrap();
            assert_eq!(first.mode, AppearanceMode::Light);
            let revision = first.revision();
            assert_eq!(
                first.profile.colors(Some(first.mode)).window_background,
                "#124578"
            );

            theme.platform_snapshot.appearance.light.window_background = "#A13567".into();
            activate_theme(&theme, Some(AppearanceMode::Light), app).unwrap();
            let second = active_theme(app).unwrap();
            assert_eq!(second.mode, AppearanceMode::Light);
            assert_eq!(second.revision(), revision + 1);
            assert_eq!(
                second.profile.colors(Some(second.mode)).window_background,
                "#A13567"
            );
        });
    }

    fn tile(width: f32, height: f32) -> impl View {
        Container(EmptyView)
            .width(width)
            .height(height)
            .background(Surface::Background)
    }

    fn quad_at_size(window: &Window, width: f32, height: f32) -> Option<gpui::Quad> {
        let scale = window.scale_factor();
        window.painted_quads().into_iter().find(|quad| {
            (quad.bounds.size.width.0 - width * scale).abs() < 0.01
                && (quad.bounds.size.height.0 - height * scale).abs() < 0.01
        })
    }

    #[rustui::gpui::test]
    fn type_041_rustui_swatch_paints_gpui_color_and_geometry(cx: &mut gpui::TestAppContext) {
        let mut theme = bundled_theme();
        theme.platform_snapshot.appearance.light.window_background = "#124578".into();
        cx.update(|app| {
            rustui::gpui_component::init(app);
            activate_theme(&theme, Some(AppearanceMode::Light), app).unwrap();
        });
        let window = cx.add_window(|_, cx| ComponentHost::new(tile(41., 29.), cx));
        cx.simulate_window_scale_factor_change(window.into(), 2.);
        window
            .update(cx, |_, window, app| {
                assert_eq!(window.scale_factor(), 2.);
                window.draw(app).clear(app);
                let quad = quad_at_size(window, 41., 29.).expect("scaled RustUI swatch");
                assert_eq!(quad.background.as_solid(), Some(rgb(0x124578).into()));
            })
            .unwrap();
    }

    #[rustui::gpui::test]
    fn type_049_simulated_theme_click_changes_active_mode(cx: &mut gpui::TestAppContext) {
        struct ThemeSwitch(rustui::theme::ThemeDocument);
        impl Render for ThemeSwitch {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let theme = self.0.clone();
                div()
                    .id("switch-to-light")
                    .w(px(80.))
                    .h(px(40.))
                    .on_click(move |_, _, app| {
                        activate_theme(&theme, Some(AppearanceMode::Light), app).unwrap()
                    })
            }
        }

        init_themed_app(cx);
        let window = cx.add_window(|_, _| ThemeSwitch(bundled_theme()));
        let mut context = gpui::VisualTestContext::from_window(window.into(), cx);
        context.update(|window, app| {
            assert_eq!(active_theme(app).unwrap().mode, AppearanceMode::Dark);
            window.draw(app).clear(app);
        });
        context.simulate_click(point(px(20.), px(20.)), gpui::Modifiers::default());
        context.update(|_, app| {
            assert_eq!(active_theme(app).unwrap().mode, AppearanceMode::Light);
        });
    }

    struct ConditionalStack(bool);
    impl View for ConditionalStack {
        fn body(&self) -> impl View {
            VStack! {
                tile(11., 17.)
                if self.0 {
                    HStack! {
                        tile(13., 17.)
                        tile(19., 17.)
                    }
                }
                tile(23., 17.)
            }
        }
    }

    #[rustui::gpui::test]
    fn macro_003_vstack_mounts_and_removes_conditional_row(cx: &mut gpui::TestAppContext) {
        init_themed_app(cx);
        let window = cx.add_window(|_, cx| ComponentHost::new(ConditionalStack(true), cx));
        let mut context = gpui::VisualTestContext::from_window(window.into(), cx);
        let owner = context.update(|window, app| {
            window.draw(app).clear(app);
            let first = quad_at_size(window, 11., 17.).unwrap();
            let row = quad_at_size(window, 13., 17.).unwrap();
            let row_sibling = quad_at_size(window, 19., 17.).unwrap();
            let last = quad_at_size(window, 23., 17.).unwrap();
            assert_eq!(row.bounds.origin.y, row_sibling.bounds.origin.y);
            assert!(first.bounds.origin.y < row.bounds.origin.y);
            assert!(row.bounds.origin.y < last.bounds.origin.y);
            window
                .root::<ComponentHost<ConditionalStack>>()
                .unwrap()
                .unwrap()
                .clone()
        });
        context.update(|window, app| {
            owner.update(app, |host, cx| {
                host.component_mut().0 = false;
                cx.notify();
            });
            window.draw(app).clear(app);
            assert!(quad_at_size(window, 13., 17.).is_none());
            assert!(quad_at_size(window, 19., 17.).is_none());
            let first = quad_at_size(window, 11., 17.).unwrap();
            let last = quad_at_size(window, 23., 17.).unwrap();
            assert!(first.bounds.origin.y < last.bounds.origin.y);
        });
    }

    struct HorizontalStack;
    impl View for HorizontalStack {
        fn body(&self) -> impl View {
            VStack! {
                HStack! {
                    tile(31., 21.)
                    tile(37., 21.)
                    tile(43., 21.)
                }
            }
        }
    }

    #[rustui::gpui::test]
    fn macro_004_nested_hstack_preserves_child_order(cx: &mut gpui::TestAppContext) {
        init_themed_app(cx);
        let window = cx.add_window(|_, cx| ComponentHost::new(HorizontalStack, cx));
        window
            .update(cx, |_, window, app| {
                window.draw(app).clear(app);
                let first = quad_at_size(window, 31., 21.).unwrap().bounds.origin;
                let second = quad_at_size(window, 37., 21.).unwrap().bounds.origin;
                let third = quad_at_size(window, 43., 21.).unwrap().bounds.origin;
                assert_eq!(first.y, second.y);
                assert_eq!(second.y, third.y);
                assert!(first.x < second.x && second.x < third.x);
            })
            .unwrap();
    }
}
