use gpui::{Bounds, FastScrollViewport, ScaledPixels, Scene, point, size};

#[test]
fn scene_tracks_one_scroll_declaration_per_viewport_and_frame() {
    let mut scene = Scene::default();
    let viewport = FastScrollViewport {
        content_revision: Some(4),
        row_height: 24.,
        id: 42,
        clip: Bounds::new(
            point(ScaledPixels(1.), ScaledPixels(2.)),
            size(ScaledPixels(150.), ScaledPixels(200.)),
        ),
        offset: point(ScaledPixels(0.), ScaledPixels(-12.)),
    };
    scene.record_scroll_viewport(viewport);
    let updated = FastScrollViewport {
        content_revision: Some(5),
        ..viewport
    };
    scene.record_scroll_viewport(updated);
    assert_eq!(scene.fast_scroll_viewports(), &[updated]);
    scene.clear();
    assert!(scene.fast_scroll_viewports().is_empty());
}
