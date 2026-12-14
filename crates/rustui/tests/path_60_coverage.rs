//! Replacement coverage for the Path 60 historical renderer fixtures.
#![cfg(target_os = "macos")]

use gpui::{PlatformHeadlessRenderer as _, TestAppContext, px};
use gpui_apple::metal_renderer::MetalHeadlessRenderer;

// Preserve the shared fixture byte for byte when compiling it under workspace Clippy.
#[allow(dead_code, clippy::chunks_exact_to_as_chunks)]
#[path = "../../rustui-gpui-fast/src/fast/rounded_clip_fixtures.rs"]
mod rounded_clip_fixtures;

fn render_div_fixture(cx: &mut TestAppContext, build: fn() -> gpui::Div) -> (Vec<u8>, usize) {
    let mut renderer = MetalHeadlessRenderer::new().expect("Path 60 requires a real Metal device");
    rounded_clip_fixtures::render_with(cx, build, |scene, extent| {
        let pixels = renderer
            .render_scene_to_image(scene, extent)
            .expect("Metal scene render and readback")
            .into_raw();
        assert_eq!(
            pixels.len(),
            (extent.width.0 * extent.height.0 * 4) as usize
        );
        eprintln!("Metal scene readback: {} RGBA bytes", pixels.len());
        pixels
    })
}

fn pixel(pixels: &[u8], width: usize, x: usize, y: usize) -> [u8; 4] {
    let offset = (y * width + x) * 4;
    pixels[offset..offset + 4].try_into().unwrap()
}

fn assert_same_pixels(actual: &[u8], expected: &[u8], width: usize) {
    assert_eq!(actual.len(), expected.len());
    let (actual_pixels, actual_remainder) = actual.as_chunks::<4>();
    let (expected_pixels, expected_remainder) = expected.as_chunks::<4>();
    assert!(actual_remainder.is_empty() && expected_remainder.is_empty());
    if let Some(index) = actual_pixels
        .iter()
        .zip(expected_pixels)
        .position(|(actual, expected)| actual != expected)
    {
        let (x, y) = (index % width, index / width);
        assert_eq!(
            pixel(actual, width, x, y),
            pixel(expected, width, x, y),
            "first mismatched pixel at ({x}, {y})"
        );
    }
}

#[path = "path_60_coverage/occluders.rs"]
mod occluders;

/// The command-palette regression from zed#37480: a rounded palette has a
/// header above the input and list. Its radius belongs only to the palette's
/// outer corners, never to the input's or list row's own clipping rectangle.
#[gpui::test]
fn historical_command_palette_rows_keep_square_corners(cx: &mut gpui::TestAppContext) {
    use gpui::{ParentElement as _, Styled as _};
    let (pixels, side) = render_div_fixture(cx, || {
        let row = |height, color| {
            gpui::div()
                .w_full()
                .h(px(height))
                .flex_shrink_0()
                .overflow_hidden()
                .bg(color)
        };
        gpui::div().size(px(64.)).bg(gpui::white()).child(
            gpui::div()
                .flex()
                .flex_col()
                .size(px(64.))
                .rounded(px(16.))
                .overflow_hidden()
                .child(row(16., gpui::black()))
                .child(row(16., gpui::red()))
                .child(row(8., gpui::blue()))
                .child(row(8., gpui::black()))
                .child(row(16., gpui::green())),
        )
    });
    let sample = |x, y| pixel(&pixels, side, x * side / 64, y * side / 64);
    // Check all four input and selected-row corners, not just their centres.
    for x in [0, 63] {
        for y in [16, 31] {
            assert_eq!(
                sample(x, y),
                [255, 0, 0, 255],
                "input corner acquired the palette radius at ({x}, {y})"
            );
        }
        for y in [32, 39] {
            assert_eq!(
                sample(x, y),
                [0, 0, 255, 255],
                "selected row acquired the palette radius at ({x}, {y})"
            );
        }
        assert_eq!(sample(x, 0), [255, 255, 255, 255]);
        assert_eq!(sample(x, 63), [255, 255, 255, 255]);
    }
    assert_eq!(sample(32, 0), [0, 0, 0, 255]);
    let footer = sample(32, 63);
    eprintln!("historical footer at (32,63): {footer:?}");
    assert_eq!(footer, [0, 128, 0, 255]);
}
