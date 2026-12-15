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
