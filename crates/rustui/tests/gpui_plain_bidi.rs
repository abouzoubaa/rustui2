use gpui::{FontId, GlyphId, LineLayout, ShapedGlyph, ShapedRun, point, px};

#[test]
fn bidi_single_line_pointer_hits_follow_visual_clusters() {
    // The tagged proof has three two-byte RTL clusters followed by one LTR byte.
    // Fast's plain lines store glyph positions and UTF-8 offsets in visual order.
    let run = |glyphs: &[(usize, f32)]| ShapedRun {
        font_id: FontId(0),
        glyphs: glyphs
            .iter()
            .map(|&(index, x)| ShapedGlyph {
                id: GlyphId(index as u32),
                position: point(px(x), px(0.)),
                index,
                is_emoji: false,
            })
            .collect(),
    };
    let line = LineLayout {
        bidi_clusters: Some(
            [
                (4..6, 0., true),
                (2..4, 10., true),
                (0..2, 20., true),
                (6..7, 30., false),
            ]
            .map(|(bytes, x, rtl)| gpui::WrappedGlyphCluster {
                bytes,
                x: px(x),
                width: px(10.),
                rtl,
            })
            .into(),
        ),
        width: px(40.),
        len: 7,
        runs: vec![run(&[(4, 0.), (2, 10.), (0, 20.)]), run(&[(6, 30.)])],
        ..Default::default()
    };

    let hits = [1., 9., 11., 19., 21., 29., 31., 39.].map(|x| line.closest_index_for_x(px(x)));
    let carets = [0, 2, 4].map(|byte| line.x_for_index(byte));
    let direct = line.index_for_x(px(25.));
    assert_eq!(
        (hits, carets, direct),
        (
            [6, 4, 4, 2, 2, 0, 6, 7],
            [px(30.), px(20.), px(10.)],
            Some(0)
        ),
    );
}

#[cfg(target_os = "macos")]
#[test]
fn core_text_plain_mixed_line_places_the_caret_on_the_rtl_edge() {
    use gpui::{FontRun, PlatformTextSystem as _, font};

    let fonts = gpui_apple::AppleTextSystem::new();
    let text = "AאבגZ";
    let line = fonts.layout_line(
        text,
        px(20.),
        &[FontRun {
            len: text.len(),
            font_id: fonts.font_id(&font(".SystemUIFont")).unwrap(),
        }],
    );

    let glyphs: Vec<_> = line.runs.iter().flat_map(|run| &run.glyphs).collect();
    let offsets: Vec<_> = glyphs.iter().map(|glyph| glyph.index).collect();
    assert_eq!(offsets, [0, 5, 3, 1, 7]);
    // Bet (byte 3) starts logically at its right edge, next to Alef (byte 1).
    let right = glyphs[3].position.x;
    let inside = glyphs[2].position.x + (right - glyphs[2].position.x) * 0.9;
    assert_eq!(
        (
            line.x_for_index(3),
            line.closest_index_for_x(inside),
            line.index_for_x(inside)
        ),
        (right, 3, Some(3)),
    );
}
