//! Run the original control assertions through RustUI’s shipped Fast and Kit dependencies.

#[gpui::test]
fn test_window_accessibility_opt_in(cx: &mut gpui::TestAppContext) {
    let ordinary = cx.add_window(|_, _| gpui::Empty);
    ordinary
        .update(cx, |_, window, _| {
            assert!(!window.is_a11y_active());
            assert!(window.debug_a11y_tree_json().is_none());
        })
        .unwrap();

    let accessible = cx.add_window_with_accessibility(|_, _| gpui::Empty);
    accessible
        .update(cx, |_, window, _| {
            assert!(window.is_a11y_active());
            assert!(window.debug_a11y_tree_json().is_some());
        })
        .unwrap();
}

mod aria_disabled_tree {
    include!("../../../scripts/kit08_family_proofs/tests/aria_disabled_tree.rs");

    #[test]
    fn test_write_a11y_info_disabled_state() {
        use gpui::{Element as _, accesskit::Node};

        let mut node = Node::new(Role::TreeItem);
        div()
            .id("disabled")
            .aria_disabled(true)
            .write_a11y_info(&mut node);
        assert!(node.is_disabled());

        div()
            .id("enabled")
            .aria_disabled(false)
            .write_a11y_info(&mut node);
        assert!(!node.is_disabled());
    }
}

mod grid_delegation {
    include!("../../../scripts/kit08_family_proofs/tests/grid_delegation.rs");
}

mod modal_scope {
    include!("../../../scripts/kit08_family_proofs/tests/modal_scope.rs");
}

mod sheet_accessibility {
    use gpui::{AppContext as _, Context, IntoElement, Render, TestAppContext, Window, div};
    use gpui_component::{Root, WindowExt as _};

    struct Host;
    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    #[gpui::test]
    fn named_sheet_close_button(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let (_, window) = cx.add_window_view(|window, cx| {
            let host = cx.new(|_| Host);
            Root::new(host, window, cx)
        });
        window.update(|window, cx| {
            window.open_sheet(cx, |sheet, _, _| {
                sheet
                    .title("Details")
                    .close_accessibility_label("Dismiss details")
            });
        });
        window.update(|window, cx| window.draw(cx).clear(cx));
        let tree = window.update(|window, _| window.debug_a11y_tree_json().unwrap());
        let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
        assert!(
            tree["nodes"]
                .as_object()
                .unwrap()
                .values()
                .any(|node| node["aria"]["role"] == "Button"
                    && node["aria"]["label"] == "Dismiss details"),
            "expected the named close button: {tree}"
        );
    }
}

mod tracked_dialog {
    include!("../../../scripts/kit08_family_proofs/tests/tracked_dialog.rs");
}

mod tree_accessibility {
    use gpui::{
        AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
        TestAppContext, Window, div,
    };
    use gpui_component::{
        list::ListItem,
        tree::{Tree, TreeItem, TreeState},
    };

    struct NamedTree(Entity<TreeState>);

    impl Render for NamedTree {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(
                Tree::new(&self.0, |_, entry, _, _, _| {
                    ListItem::new(entry.item().id.clone()).child(entry.item().label.clone())
                })
                .accessibility_label("Workspace files"),
            )
        }
    }

    #[gpui::test]
    fn tree_accessibility_label_and_levels_reach_the_tree_nodes(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let (_, window) = cx.add_window_view(|_, cx| {
            let root = TreeItem::new("root", "Root")
                .expanded(true)
                .child(
                    TreeItem::new("branch", "Branch")
                        .expanded(true)
                        .child(TreeItem::new("leaf", "Leaf")),
                )
                .child(TreeItem::new("disabled", "Disabled").disabled(true));
            NamedTree(cx.new(|cx| TreeState::new(cx).items(vec![root])))
        });
        let tree = window.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.debug_a11y_tree_json().unwrap()
        });
        let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
        let nodes = tree["nodes"].as_object().unwrap();
        let root = nodes
            .values()
            .find(|node| node["aria"]["role"] == "Tree")
            .unwrap();
        assert_eq!(root["aria"]["label"], "Workspace files");

        let mut items = nodes
            .values()
            .filter(|node| node["aria"]["role"] == "TreeItem")
            .map(|node| {
                let aria = &node["aria"];
                (
                    aria["level"].as_u64().unwrap(),
                    aria["label"].as_str().unwrap(),
                    aria["disabled"].as_bool().unwrap_or(false),
                )
            })
            .collect::<Vec<_>>();
        items.sort_unstable();
        assert_eq!(
            items,
            [
                (1, "Root", false),
                (2, "Branch", false),
                (2, "Disabled", true),
                (3, "Leaf", false),
            ],
        );
    }
}

#[path = "native_release_controls/slider_accessibility.rs"]
mod slider_accessibility;

mod resize_panel {
    include!("../../../scripts/kit08_family_proofs/tests/resize_panel.rs");
}

#[path = "native_release_controls/calendar_date_picker.rs"]
mod calendar_date_picker;

mod input_placeholder {
    include!("../../../scripts/kit08_family_proofs/tests/input_placeholder.rs");
}

#[path = "native_release_controls/root_overlays.rs"]
mod root_overlays;

#[path = "native_release_controls/select_rtl.rs"]
mod select_rtl;

mod toolbar_rtl {
    include!("../../../scripts/kit08_family_proofs/tests/toolbar_rtl.rs");
}

#[gpui::test]
fn native_syntax_context_reuses_unchanged_text_and_reparses_edits(cx: &mut gpui::TestAppContext) {
    use gpui::AppContext as _;
    use gpui_component::input::{
        EditorMode, EditorState, InputModeKind as _, SyntaxContext, start_syntax_context_probe,
        take_syntax_context_probe,
    };

    cx.update(gpui_component::init);
    let window = cx.add_window(|_, _| gpui::Empty);
    window
        .update(cx, |_, window, app| {
            let editor = app.new(|cx| EditorState::new(window, cx).language("json"));
            editor.update(app, |editor, cx| {
                editor.set_value(r#"{"key": "value"}"#, window, cx);
                start_syntax_context_probe();
                assert_eq!(
                    EditorMode::editing_syntax_context(editor, 10),
                    SyntaxContext::String
                );
                assert_eq!(
                    EditorMode::editing_syntax_context(editor, 11),
                    SyntaxContext::String
                );
                assert_eq!(take_syntax_context_probe(), [2, 1, 0]);

                editor.set_value(r#"{"key": 1234567}"#, window, cx);
                start_syntax_context_probe();
                assert_eq!(
                    EditorMode::editing_syntax_context(editor, 10),
                    SyntaxContext::Code
                );
                assert_eq!(take_syntax_context_probe(), [1, 1, 0]);
            });
        })
        .unwrap();
}

#[cfg(not(target_family = "wasm"))]
#[gpui::test]
fn native_diff_prepares_each_hunk_side_on_the_background_executor(cx: &mut gpui::TestAppContext) {
    use gpui::AppContext as _;
    use gpui_component::diff::{DiffFile, DiffState};
    use std::sync::{Arc, Mutex};

    let files = DiffFile::parse(
        "--- a/example.rs\n+++ b/example.rs\n@@ -1 +1 @@\n-old\n+new\n@@ -8 +8 @@\n-last\n+next\n",
    )
    .unwrap();
    let diff = cx.new(|cx| DiffState::new(files, cx));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let executor = cx.executor();
    diff.update(cx, |diff, cx| {
        let observed = Arc::clone(&calls);
        diff.set_syntax_highlighter(
            move |language, text| {
                assert!(!executor.is_main_thread());
                assert_eq!(language, "rust");
                observed.lock().unwrap().push(text.trim_end().to_owned());
                Vec::new()
            },
            cx,
        );
        assert!(calls.lock().unwrap().is_empty());
    });

    cx.run_until_parked();
    let mut observed = calls.lock().unwrap().clone();
    observed.sort();
    assert_eq!(observed, ["last", "new", "next", "old"]);
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn native_rust_highlighting_clears_removed_macro_styles() {
    use gpui_base::input::Rope;
    use gpui_component::highlighter::{HighlightTheme, SyntaxHighlighter};

    let plain = "fn main() { let value = 1; }";
    let with_macro = r#"fn main() { println!("value {}", nested!(1)); }"#;
    let theme = HighlightTheme::default_dark();
    let mut reused = SyntaxHighlighter::new("rust");

    for source in [plain, with_macro, plain] {
        let text = Rope::from_str(source);
        let range = 0..source.len();
        assert!(reused.update(None, &text, None));
        assert!(!reused.tree().unwrap().root_node().has_error());

        let mut fresh = SyntaxHighlighter::new("rust");
        assert!(fresh.update(None, &text, None));
        let styles = reused.styles(&range, theme.as_ref());
        assert!(!styles.is_empty());
        assert_eq!(styles, fresh.styles(&range, theme.as_ref()));
    }
}
