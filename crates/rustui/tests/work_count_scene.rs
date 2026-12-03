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
