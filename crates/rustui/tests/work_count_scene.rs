#![cfg(feature = "p2-counters")]

use rustui::gpui::{Bounds, ContentMask, Quad, ScaledPixels, Scene, p2_work, point, size};

#[test]
fn counted_scene_replay_includes_each_visible_primitive() {
    // The audit samples its environment once per process, as the Lab budget does.
    if std::env::var("RUSTUI_P2_COUNTERS").as_deref() != Ok("1") {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "counted_scene_replay_includes_each_visible_primitive",
            ])
            .env("RUSTUI_P2_COUNTERS", "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }

    let bounds = Bounds::new(
        point(ScaledPixels(0.), ScaledPixels(0.)),
        size(ScaledPixels(8.), ScaledPixels(8.)),
    );
    let mut original = Scene::default();
    let before = p2_work::snapshot();
    original.insert_primitive(Quad::default());
    for _ in 0..2 {
        original.insert_primitive(Quad {
            bounds,
            content_mask: ContentMask { bounds },
            ..Quad::default()
        });
    }
    let painted = p2_work::snapshot();
    assert_eq!(painted.inserted - before.inserted, 2);
    assert_eq!(painted.replayed, before.replayed);

    let mut replay = Scene::default();
    replay.replay(0..2, &original);
    let after = p2_work::snapshot();
    assert_eq!(replay.quads.len(), 2);
    assert_eq!(after.inserted - painted.inserted, 2);
    assert_eq!(after.replayed - painted.replayed, 2);
}

#[gpui::test]
fn styled_editor_counts_its_state_once_per_render(cx: &mut gpui::TestAppContext) {
    use gpui::{AppContext as _, Context, Entity, IntoElement, Render, Window};
    use gpui_component::input::{Editor, EditorState};

    if std::env::var("RUSTUI_P2_COUNTERS").as_deref() != Ok("1") {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "styled_editor_counts_its_state_once_per_render"])
            .env("RUSTUI_P2_COUNTERS", "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }

    struct StyledEditor(Entity<EditorState>);
    impl Render for StyledEditor {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Editor::new(&self.0)
        }
    }

    let count = || {
        p2_work::rendered_types()
            .into_iter()
            .find(|(name, _)| *name == std::any::type_name::<EditorState>())
            .map_or(0, |(_, n)| n)
    };
    cx.update(gpui_component::init);
    let (_, window) = cx.add_window_view(|window, cx| {
        let state = cx.new(|cx| EditorState::new(window, cx).default_value("text"));
        let host = cx.new(|_| StyledEditor(state));
        gpui_component::Root::new(host, window, cx)
    });
    let before = count();
    window.update(|window, app| {
        window.refresh();
        window.draw(app).clear(app);
    });
    assert_eq!(count() - before, 1);
}
