use gpui::{BackendWrappedRow, LineLayout, WrappedGlyphCluster, WrappedLineLayout, point, px};
use std::sync::Arc;

#[test]
fn mixed_direction_single_line_hits_follow_visual_clusters() {
    let layout = WrappedLineLayout {
        unwrapped_layout: Arc::new(LineLayout {
            width: px(40.),
            len: 7,
            ..Default::default()
        }),
        wrap_width: Some(px(40.)),
        backend_rows: Some(vec![BackendWrappedRow {
            layout: LineLayout::default(),
            bytes: 0..7,
            clusters: vec![
                WrappedGlyphCluster {
                    bytes: 4..6,
                    x: px(0.),
                    width: px(10.),
                    rtl: true,
                },
                WrappedGlyphCluster {
                    bytes: 2..4,
                    x: px(10.),
                    width: px(10.),
                    rtl: true,
                },
                WrappedGlyphCluster {
                    bytes: 0..2,
                    x: px(20.),
                    width: px(10.),
                    rtl: true,
                },
                WrappedGlyphCluster {
                    bytes: 6..7,
                    x: px(30.),
                    width: px(10.),
                    rtl: false,
                },
            ],
        }]),
        ..Default::default()
    };

    for (x, expected) in [
        (1., 6),
        (9., 4),
        (11., 4),
        (19., 2),
        (21., 2),
        (29., 0),
        (31., 6),
        (39., 7),
    ] {
        assert_eq!(
            layout.closest_index_for_position(point(px(x), px(1.)), px(10.)),
            Ok(expected),
            "visual x={x}"
        );
    }
    assert_eq!(layout.position_for_index(0, px(10.)).unwrap().x, px(30.));
    assert_eq!(layout.position_for_index(2, px(10.)).unwrap().x, px(20.));
    assert_eq!(layout.position_for_index(4, px(10.)).unwrap().x, px(10.));
    assert_eq!(
        layout.index_for_position(point(px(25.), px(1.)), px(10.)),
        Ok(0)
    );
}

#[test]
fn backend_wrapped_rows_use_row_local_bidi_geometry_for_caret_and_hits() {
    let unwrapped = LineLayout {
        len: 12,
        ..Default::default()
    };
    let layout = WrappedLineLayout {
        unwrapped_layout: Arc::new(unwrapped),
        wrap_boundaries: Default::default(),
        wrap_width: Some(px(100.)),
        backend_rows: Some(vec![
            BackendWrappedRow {
                layout: LineLayout::default(),
                bytes: 0..6,
                clusters: vec![WrappedGlyphCluster {
                    bytes: 0..6,
                    x: px(80.),
                    width: px(20.),
                    rtl: true,
                }],
            },
            BackendWrappedRow {
                layout: LineLayout::default(),
                bytes: 6..12,
                clusters: vec![WrappedGlyphCluster {
                    bytes: 6..12,
                    x: px(0.),
                    width: px(20.),
                    rtl: false,
                }],
            },
        ]),
    };
    assert_eq!(layout.size(px(20.)).height, px(40.));
    assert_eq!(
        layout.position_for_index(0, px(20.)),
        Some(point(px(100.), px(0.)))
    );
    assert_eq!(
        layout.position_for_index(6, px(20.)),
        Some(point(px(0.), px(20.)))
    );
    assert_eq!(
        layout.closest_index_for_position(point(px(82.), px(0.)), px(20.)),
        Ok(6)
    );
    assert_eq!(
        layout.closest_index_for_position(point(px(98.), px(0.)), px(20.)),
        Ok(0)
    );
    assert_eq!(
        layout.closest_index_for_position(point(px(18.), px(20.)), px(20.)),
        Ok(12)
    );
}

#[cfg(target_os = "macos")]
#[test]
fn core_text_plain_line_hits_and_caret_follow_visual_rtl_edges() {
    use gpui::{FontRun, PlatformTextSystem as _, font};
    let fonts = gpui_apple::AppleTextSystem::new();
    let text = "אבג";
    let font_id = fonts.font_id(&font(".SystemUIFont")).unwrap();
    let line = fonts.layout_line(
        text,
        px(20.),
        &[FontRun {
            len: text.len(),
            font_id,
        }],
    );
    assert!(line.width > px(1.) && !line.runs.is_empty());
    assert_eq!(
        line.closest_index_for_x(px(0.25)),
        text.len(),
        "left edge of the final RTL glyph"
    );
    assert_eq!(
        line.closest_index_for_x(line.width - px(0.25)),
        0,
        "right edge of the first RTL glyph"
    );
    for (byte, _) in text.char_indices() {
        assert_eq!(line.closest_index_for_x(line.x_for_index(byte)), byte);
    }
    assert_eq!(line.x_for_index(0), line.width, "logical start caret");
    assert_eq!(line.x_for_index(text.len()), px(0.), "logical end caret");
}
