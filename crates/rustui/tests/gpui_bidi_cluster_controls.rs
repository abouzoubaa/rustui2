// Exercise the Kit's private production tab expansion with each native shaper.
// The included module also runs its original tab-stop tests in the workspace.
#[path = "../../rustui-gpui-base/src/input/base/tab_stops.rs"]
mod tab_stops;

use gpui::{
    ClusterAffinity::{Downstream, Upstream},
    FontRun, LineLayout, PlatformTextSystem, TextRun, TextSystem,
    VisualSide::{Left, Right},
    WindowTextSystem, font, point, px,
};
use std::{borrow::Cow, sync::Arc};

fn native_fonts() -> Arc<dyn PlatformTextSystem> {
    #[cfg(target_os = "macos")]
    let fonts: Arc<dyn PlatformTextSystem> = Arc::new(gpui_apple::AppleTextSystem::new());
    #[cfg(not(target_os = "macos"))]
    let fonts = gpui_platform::current_platform(!cfg!(target_os = "windows")).text_system();
    fonts
        .add_fonts(vec![
            Cow::Borrowed(include_bytes!("../assets/fonts/NotoSans-Regular.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/NotoSansArabic.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/NotoSansHebrew.ttf")),
        ])
        .unwrap();
    fonts
}

fn assert_round_trips(text: &str, line: &LineLayout) {
    let clusters = line
        .bidi_clusters
        .as_deref()
        .expect("native producer geometry");
    assert!(!clusters.is_empty(), "{text:?}");
    let mut covered = vec![false; text.len()];
    for c in clusters {
        assert!(text.get(c.bytes.clone()).is_some(), "{text:?} {c:?}");
        covered[c.bytes.clone()].fill(true);
        if c.width <= px(0.) {
            continue;
        }
        let at = |fraction| c.x + c.width * fraction;
        let left = if c.rtl {
            (c.bytes.end, Upstream)
        } else {
            (c.bytes.start, Downstream)
        };
        let right = if c.rtl {
            (c.bytes.start, Downstream)
        } else {
            (c.bytes.end, Upstream)
        };
        for (sample, hit, edge, inside_side) in [
            (at(0.2_f32), left, c.x, Right),
            (at(0.8_f32), right, c.x + c.width, Left),
        ] {
            assert_eq!(
                line.index_for_x(sample),
                Some(c.bytes.start),
                "{text:?} {c:?}"
            );
            assert_eq!(line.caret_for_x(sample, Right), hit, "{text:?} {c:?}");
            assert_eq!(line.closest_index_for_x(sample), hit.0, "{text:?} {c:?}");
            let caret = line.x_for_index_with_affinity(hit.0, hit.1);
            assert!(
                (caret - edge).abs() < px(0.001),
                "{text:?} {c:?}: {caret:?} != {edge:?}"
            );
            assert_eq!(
                line.caret_for_x(caret, inside_side),
                hit,
                "{text:?} {c:?} at {caret:?}"
            );
        }
        for (in_cluster, _) in text[c.bytes.clone()].char_indices().skip(1) {
            let byte = c.bytes.start + in_cluster;
            for (affinity, edge, side, hit) in [
                (
                    Downstream,
                    if c.rtl { at(1.) } else { at(0.) },
                    if c.rtl { Left } else { Right },
                    c.bytes.start,
                ),
                (
                    Upstream,
                    if c.rtl { at(0.) } else { at(1.) },
                    if c.rtl { Right } else { Left },
                    c.bytes.end,
                ),
            ] {
                let x = line.x_for_index_with_affinity(byte, affinity);
                assert!((x - edge).abs() < px(0.001), "{text:?} inside byte {byte}");
                assert_eq!(
                    line.caret_for_x(x, side),
                    (hit, affinity),
                    "{text:?} inside byte {byte}"
                );
            }
        }
    }
    assert!(covered.into_iter().all(|b| b), "{text:?} uncovered byte");
    assert_eq!(line.index_for_x(line.width), None);
}

#[test]
fn native_clusters_affinity_and_round_trips() {
    let fonts = native_fonts();
    for (text, family) in [
        ("ABC", "Noto Sans"),
        ("אבג", "Noto Sans Hebrew"),
        ("مرحبا", "Noto Sans Arabic"),
        ("AאבגZ", "Noto Sans Hebrew"),
        ("אבגAZ", "Noto Sans Hebrew"),
        ("AمرحباZ", "Noto Sans Arabic"),
        ("مرحباAZ", "Noto Sans Arabic"),
        ("لا", "Noto Sans Arabic"),
        ("e\u{301}B", "Noto Sans"),
        ("👩‍💻Z", "Noto Sans"),
    ] {
        let id = fonts.font_id(&font(family)).unwrap();
        let line = fonts.layout_line(
            text,
            px(20.),
            &[FontRun {
                len: text.len(),
                font_id: id,
            }],
        );
        assert_round_trips(text, &line);
        let clusters = line.bidi_clusters.as_deref().unwrap();
        for c in clusters {
            let slice = &text[c.bytes.clone()];
            if slice
                .chars()
                .any(|ch| ('א'..='ת').contains(&ch) || ('ا'..='ي').contains(&ch))
            {
                assert!(c.rtl, "{text:?} {c:?}");
            } else if slice.chars().any(|ch| ch.is_ascii_alphabetic()) {
                assert!(!c.rtl, "{text:?} {c:?}");
            }
        }
        if let Some(atom) = ["لا", "e\u{301}", "👩‍💻"]
            .into_iter()
            .find(|one| text.starts_with(one))
        {
            assert!(
                clusters.iter().any(|c| c.bytes == (0..atom.len())),
                "{text:?} {clusters:?}"
            );
        }
        println!("{text:?}: {} native clusters", clusters.len());
    }
}

#[test]
fn directional_period_cache_coalescing_and_tabs() {
    let fonts = native_fonts();
    let system = WindowTextSystem::new(Arc::new(TextSystem::new(fonts)));
    let style = |text: &str| TextRun {
        len: text.len(),
        font: font("Noto Sans Hebrew"),
        ..Default::default()
    };
    for (control, rtl) in [('\u{202d}', false), ('\u{202e}', true)] {
        let text = format!("A{control}.\u{202c}Z");
        let line = system.layout_line(text.as_str(), px(20.), &[style(&text)], None);
        let dot = text.find('.').unwrap();
        let c = line
            .bidi_clusters
            .as_deref()
            .unwrap()
            .iter()
            .find(|c| c.bytes.contains(&dot))
            .unwrap();
        assert_eq!(c.rtl, rtl, "override {control:?}");
        assert_eq!(line.x_for_index(dot), if rtl { c.x + c.width } else { c.x });
        let cached = system.layout_line(text.as_str(), px(20.), &[style(&text)], None);
        assert!(Arc::ptr_eq(&cached, &line));
        assert_eq!(cached.x_for_index(dot), line.x_for_index(dot));
    }
    let text = "AאבגZ";
    let runs = [style("A"), style("אבג"), style("Z")];
    let a = system.layout_line(text, px(20.), &runs, None);
    let b = system.layout_line(text, px(20.), &[style(text)], None);
    assert!(
        Arc::ptr_eq(&a, &b),
        "adjacent equal face/style runs share the layout"
    );
    assert_round_trips(text, &b);
    let forced = system.layout_line(text, px(20.), &[style(text)], Some(px(16.)));
    assert_round_trips(text, &forced);
    assert!(Arc::ptr_eq(
        &a,
        &system.layout_line(text, px(20.), &[style(text)], None)
    ));
    assert_round_trips(text, &a);

    for text in ["A\tאבגZ", "אבג\tAZ", "Aאב\tגZ"] {
        let mut line = system.shape_line(text.into(), px(20.), &[style(text)], None);
        let byte = text.find('\t').unwrap();
        let old = line.bidi_clusters.clone().unwrap();
        let tab = old.iter().find(|c| c.bytes.contains(&byte)).unwrap();
        let stop = tab_stops::tab_stop_width(&system, &style(text).font, px(20.), 8);
        let end = px(tab_stops::next_tab_stop(
            f64::from(f32::from(tab.x)),
            f64::from(f32::from(stop)),
        ) as f32);
        let delta = end - (tab.x + tab.width);
        let expected_width = tab_stops::expanded_width(&line, text, stop);
        tab_stops::expand_tabs(&mut line, stop);
        assert_eq!(line.width, expected_width);
        let mut passed_tab = false;
        for (was, now) in old.iter().zip(line.bidi_clusters.as_deref().unwrap()) {
            let expected = if passed_tab { was.x + delta } else { was.x };
            passed_tab |= was.bytes.contains(&byte);
            assert!((now.x - expected).abs() < px(0.001), "{text:?} {now:?}");
        }
        assert_round_trips(text, &line);
    }
}

#[test]
fn native_wrapped_rows_use_row_local_caret_geometry() {
    let system = WindowTextSystem::new(Arc::new(TextSystem::new(native_fonts())));
    let text = "AאבגZ AאבגZ AאבגZ";
    let runs = [TextRun {
        len: text.len(),
        font: font("Noto Sans Hebrew"),
        ..Default::default()
    }];
    let shaped = system
        .shape_text(text.into(), px(20.), &runs, Some(px(87.)), None)
        .unwrap();
    let line = &shaped[0];
    let height = px(26.);
    let count = (line.size(height).height / height) as usize;
    assert!(count >= 2);
    for row in 0..count {
        let mut selected = 0;
        // Sample the painted row. A pointer can choose either logical side of a
        // shared visual edge, so test each side against the actual row coordinate.
        for x in 1..87 {
            let pos = point(px(x as f32), height * row + px(2.));
            if let Ok(byte) = line.closest_index_for_position(pos, height) {
                let distance = [Downstream, Upstream]
                    .into_iter()
                    .filter_map(|affinity| {
                        line.position_for_index_with_affinity(byte, height, affinity)
                    })
                    .filter(|p| p.y == height * row)
                    .map(|p| (p.x - pos.x).abs())
                    .min();
                let direct = line.index_for_position(pos, height).unwrap();
                let geometry = line.unwrapped_layout.bidi_clusters.as_deref().unwrap();
                let advance = geometry
                    .iter()
                    .find(|c| c.bytes.contains(&direct))
                    .unwrap()
                    .width;
                assert!(
                    distance.is_some_and(|d| d <= advance / 2. + px(0.001)),
                    "row {row}, x {x}, byte {byte}, distance {distance:?}"
                );
                selected += 1;
            }
        }
        assert!(selected > 0, "empty test row {row}");
    }
}
