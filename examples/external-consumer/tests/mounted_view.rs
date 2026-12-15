use rustui::gpui;
use rustui::prelude::Text;
use rustui::runtime::ComponentHost;
use rustui::theme::{AppearanceMode, activate_theme, parse_theme};

#[rustui::gpui::test]
fn macro_001_mounts_a_text_label(cx: &mut gpui::TestAppContext) {
    let theme = parse_theme(include_str!("../../../themes/macos27.json")).unwrap();
    cx.update(|app| {
        rustui::gpui_component::init(app);
        activate_theme(&theme, Some(AppearanceMode::Dark), app).unwrap();
    });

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
