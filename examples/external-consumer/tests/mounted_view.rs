use rustui::gpui::{self, AppContext};
use rustui::gpui_component::{GlobalState, Root};
use rustui::prelude::Text;
use rustui::runtime::ComponentHost;
use rustui::theme::{AppearanceMode, activate_theme, parse_theme};

fn init_themed_app(cx: &mut gpui::TestAppContext) {
    let theme = parse_theme(include_str!("../../../themes/macos27.json")).unwrap();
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
