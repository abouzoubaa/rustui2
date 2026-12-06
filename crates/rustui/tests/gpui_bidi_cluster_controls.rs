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
            Cow::Borrowed(include_bytes!("fixtures/fonts/RustUIArabicFixture.ttf")),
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
        ("مرحبا", "RustUI Arabic Fixture"),
        ("AאבגZ", "Noto Sans Hebrew"),
        ("אבגAZ", "Noto Sans Hebrew"),
        ("AمرحباZ", "RustUI Arabic Fixture"),
        ("مرحباAZ", "RustUI Arabic Fixture"),
        ("لا", "RustUI Arabic Fixture"),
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

// Cosmic is the native producer that returns independently shaped rows.
#[cfg(target_os = "linux")]
#[test]
fn interactive_links_on_later_cosmic_rows_follow_the_painted_clusters() {
    use gpui::{
        Context, InteractiveText, IntoElement, Modifiers, ParentElement, Render, Styled,
        StyledText, TestAppContext, TestDispatcher, TextAlign, TextLayout, Window, div,
    };
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    const TEXT: &str = "AאבגZ AאבגZ AאבגZ AאבגZ";
    struct Page {
        align: TextAlign,
        layout: Rc<RefCell<TextLayout>>,
        hover: Rc<Cell<Option<usize>>>,
        click: Rc<Cell<Option<usize>>>,
    }
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let styled = StyledText::new(TEXT);
            *self.layout.borrow_mut() = styled.layout().clone();
            let hover = self.hover.clone();
            let click = self.click.clone();
            let ranges = TEXT
                .match_indices('ב')
                .map(|(index, ch)| index..index + ch.len())
                .collect();
            let text = InteractiveText::new("row-links", styled)
                .on_click(ranges, move |i, _, _| click.set(Some(i)))
                .on_hover(move |i, _, _, _| hover.set(i));
            let column = div()
                .w(px(72.))
                .text_size(px(20.))
                .line_height(px(30.))
                .font_family("Noto Sans Hebrew");
            let column = match self.align {
                TextAlign::Left => column.text_left(),
                TextAlign::Center => column.text_center(),
                TextAlign::Right => column.text_right(),
            };
            div().size_full().child(column.child(text))
        }
    }
    for align in [TextAlign::Left, TextAlign::Center, TextAlign::Right] {
        let mut app =
            TestAppContext::build_with_text_system(TestDispatcher::new(0), None, native_fonts());
        let layout = Rc::new(RefCell::new(TextLayout::default()));
        let hover = Rc::new(Cell::new(None));
        let click = Rc::new(Cell::new(None));
        let page = Page {
            align,
            layout: layout.clone(),
            hover: hover.clone(),
            click: click.clone(),
        };
        let (_, cx) = app.add_window_view(|_, _| page);
        cx.update(|window, app| {
            window.draw(app).clear(app);
        });
        let handle = layout.borrow().clone();
        let lines = handle.line_layouts();
        let rows = lines[0].backend_rows.as_ref().unwrap();
        assert!(rows.len() >= 3);
        let bounds = handle.bounds();
        for (row_ix, row) in rows.iter().enumerate().skip(1) {
            let first = row.clusters.first().unwrap();
            let last = row.clusters.last().unwrap();
            let free = bounds.size.width - (last.x + last.width - first.x);
            let expected = match align {
                TextAlign::Left => px(0.),
                TextAlign::Center => free / 2.,
                TextAlign::Right => free,
            };
            assert!(
                (first.x - expected).abs() < px(0.001),
                "row {row_ix} {align:?}"
            );
            let c = row
                .clusters
                .iter()
                .find(|c| &TEXT[c.bytes.clone()] == "ב")
                .unwrap();
            let pos = bounds.origin + point(c.x + c.width / 2., px(30.) * row_ix + px(5.));
            let link = TEXT[..c.bytes.start].matches('ב').count();
            assert_eq!(handle.index_for_position(pos), Ok(c.bytes.start));
            cx.simulate_mouse_move(pos, None, Modifiers::none());
            assert_eq!(hover.get(), Some(c.bytes.start));
            cx.simulate_click(pos, Modifiers::none());
            assert_eq!(click.get(), Some(link));
        }
    }
}

#[test]
fn intrinsic_measure_after_narrow_mixed_rows_recovers_the_full_line() {
    use gpui::{
        AvailableSpace, Context, IntoElement, Render, Size, Styled, StyledText, TestAppContext,
        TestDispatcher, Window, canvas,
    };
    use std::{cell::Cell, rc::Rc};
    struct Probe(Rc<Cell<bool>>);
    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let observed = self.0.clone();
            canvas(
                move |_, window, cx| {
                    const TEXT: &str = "AאבגZ AאבגZ AאבגZ AאבגZ";
                    let text = StyledText::new(TEXT).with_runs(vec![TextRun {
                        len: TEXT.len(),
                        font: font("Noto Sans Hebrew"),
                        ..Default::default()
                    }]);
                    let handle = text.layout().clone();
                    let mut element = text.into_any_element();
                    let probe = |width| Size {
                        width,
                        height: AvailableSpace::MaxContent,
                    };
                    let wrapped = element.layout_as_root(
                        probe(AvailableSpace::Definite(px(68.))),
                        window,
                        cx,
                    );
                    let narrow_line = &handle.line_layouts()[0];
                    #[cfg(target_os = "linux")]
                    {
                        assert!(narrow_line.wrap_boundaries.is_empty());
                        assert!(narrow_line.backend_rows.as_ref().unwrap().len() > 1);
                    }
                    let intrinsic =
                        element.layout_as_root(probe(AvailableSpace::MaxContent), window, cx);
                    assert!((intrinsic.width - narrow_line.unwrapped_layout.width).abs() < px(1.));
                    assert!(
                        intrinsic.width > wrapped.width && intrinsic.height < wrapped.height,
                        "intrinsic {intrinsic:?}, narrow {wrapped:?}"
                    );
                    observed.set(true);
                },
                |_, _, _, _| {},
            )
            .size_full()
        }
    }
    let mut app =
        TestAppContext::build_with_text_system(TestDispatcher::new(0), None, native_fonts());
    let observed = Rc::new(Cell::new(false));
    let _ = app.add_window_view(|_, _| Probe(observed.clone()));
    assert!(observed.get());
}

#[test]
fn native_soft_rows_partition_logical_source_without_splitting_clusters() {
    let system = WindowTextSystem::new(Arc::new(TextSystem::new(native_fonts())));
    for text in ["אבגדהוזחטיכלמנסע", "AאבגZ AאבגZ AאבגZ AאבגZ"] {
        let run = TextRun {
            len: text.len(),
            font: font("Noto Sans Hebrew"),
            ..Default::default()
        };
        let layout = system
            .shape_text(text.into(), px(20.), &[run], Some(px(39.)), None)
            .unwrap();
        let line = &layout[0];
        let rows = line.backend_rows.as_ref().expect("logical native rows");
        assert!(rows.len() >= 3);
        let mut end = 0;
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row.bytes.start, end);
            assert!(!text[row.bytes.clone()].is_empty());
            for c in &row.clusters {
                assert!(row.bytes.start <= c.bytes.start && c.bytes.end <= row.bytes.end);
                if c.width > px(0.) {
                    let pos = point(c.x + c.width * 0.5, px(26.) * i + px(2.));
                    assert_eq!(line.index_for_position(pos, px(26.)), Ok(c.bytes.start));
                }
            }
            end = row.bytes.end;
        }
        assert_eq!(end, text.len());
    }
}

#[cfg(target_os = "macos")]
#[test]
fn wrapped_preedit_row_keeps_office_ligature_against_its_o_after_tab_expansion() {
    // Third wrapped row of the fixed-clock fixture. Its first strong character
    // is Hebrew. CoreText puts a zero-advance tab at the origin of an LTR word.
    let text = format!(
        "158\tאבג office 712 {}",
        "🙂 ffi 158\tאבג office 712 ".repeat(7)
    );
    let system = WindowTextSystem::new(Arc::new(TextSystem::new(native_fonts())));
    let run = TextRun {
        len: text.len(),
        font: font("Hoefler Text"),
        ..Default::default()
    };
    let stop = tab_stops::tab_stop_width(&system, &run.font, px(13.), 2);
    let mut row = system.shape_line(text.clone().into(), px(13.), &[run], None);
    let native = row.bidi_clusters.clone().unwrap();
    tab_stops::expand_tabs(&mut row, stop);
    for (index, _) in text.match_indices("office") {
        let clusters = row.bidi_clusters.as_deref().unwrap();
        let cluster = |cs: &[gpui::WrappedGlyphCluster], byte| {
            cs.iter().find(|c| c.bytes.start == byte).unwrap().clone()
        };
        let o = cluster(clusters, index);
        let ffi = cluster(clusters, index + 1);
        assert_eq!(&text[ffi.bytes.clone()], "ffi");
        let old_o = cluster(&native, index);
        let old_ffi = cluster(&native, index + 1);
        assert!(
            ((ffi.x - o.x) - (old_ffi.x - old_o.x)).abs() < px(0.001),
            "o={o:?} ffi={ffi:?}"
        );
    }
}

// Soft wraps continue the paragraph's embedding stack. Compare visible cluster
// order on each row with the native paragraph, excluding trailing whitespace
// (which has its own line-level reset under UAX #9).
#[cfg(any(target_os = "macos", target_os = "windows"))]
#[test]
fn fallback_rows_preserve_paragraph_direction_and_both_wrap_carets() {
    let system = WindowTextSystem::new(Arc::new(TextSystem::new(native_fonts())));
    for text in [
        "A\u{202e}abcdefghijklmnop123456789\u{202c}Z",
        "א\u{2067}אבג12-34مرحبا56-78דהו\u{2069}A",
        "مرحبا12-34-56-78אבגABC",
        "A\u{2068}א12-34-56-78ب\u{2069}Z",
    ] {
        let run = TextRun {
            len: text.len(),
            font: font("Noto Sans Hebrew"),
            ..Default::default()
        };
        let shaped = system
            .shape_text(text.into(), px(20.), &[run], Some(px(46.)), None)
            .unwrap();
        let line = &shaped[0];
        let rows = line.backend_rows.as_ref().unwrap();
        assert!(rows.len() >= 3);
        let paragraph = line.unwrapped_layout.bidi_clusters.as_ref().unwrap();
        for (i, row) in rows.iter().enumerate() {
            let visible = |c: &&gpui::WrappedGlyphCluster| {
                c.width > px(0.) && text[c.bytes.clone()].chars().any(char::is_alphanumeric)
            };
            let expected: Vec<_> = paragraph
                .iter()
                .filter(|c| row.bytes.contains(&c.bytes.start))
                .filter(visible)
                .map(|c| (c.bytes.clone(), c.rtl))
                .collect();
            let actual: Vec<_> = row
                .clusters
                .iter()
                .filter(visible)
                .map(|c| (c.bytes.clone(), c.rtl))
                .collect();
            assert_eq!(actual, expected, "{text:?} row {i}");
            for (byte, affinity) in [(row.bytes.start, Downstream), (row.bytes.end, Upstream)] {
                let pos = line
                    .position_for_index_with_affinity(byte, px(26.), affinity)
                    .unwrap();
                assert_eq!(pos.y, px(26.) * i);
                if let Some(c) = row.clusters.iter().find(|c| {
                    if affinity == Upstream {
                        c.bytes.end == byte
                    } else {
                        c.bytes.start == byte
                    }
                }) {
                    let right = (affinity == Downstream) == c.rtl;
                    assert!((pos.x - (if right { c.x + c.width } else { c.x })).abs() < px(0.001));
                }
            }
        }
    }
}

#[test]
fn line_clamp_observes_native_rows_across_a_hard_break() {
    let system = WindowTextSystem::new(Arc::new(TextSystem::new(native_fonts())));
    let text = "אבגדהוזחטיכלמנסע\nAאבגZ AאבגZ";
    let run = TextRun {
        len: text.len(),
        font: font("Noto Sans Hebrew"),
        ..Default::default()
    };
    let lines = system
        .shape_text(text.into(), px(20.), &[run], Some(px(43.)), Some(2))
        .unwrap();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].row_count(), 2);
    assert_eq!(lines[1].row_count(), 1);
    assert!(
        lines[0].row_width(1) > px(43.),
        "the overflow is on the final clamped row"
    );
}

#[test]
fn truncation_fits_the_last_mixed_row_and_keeps_the_ellipsis() {
    use gpui::{
        Context, IntoElement, ParentElement, Render, Styled, StyledText, TestAppContext,
        TestDispatcher, TextLayout, Window, div,
    };
    use std::{cell::RefCell, rc::Rc};
    const TEXT: &str = "AאבגZ AאבגZ AאבגZ AאבגZ AאבגZ";
    struct Probe(Rc<RefCell<TextLayout>>);
    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let text = StyledText::new(TEXT);
            *self.0.borrow_mut() = text.layout().clone();
            div()
                .w(px(67.))
                .font_family("Noto Sans Hebrew")
                .text_size(px(20.))
                .text_ellipsis()
                .line_clamp(2)
                .child(text)
        }
    }
    let mut app =
        TestAppContext::build_with_text_system(TestDispatcher::new(0), None, native_fonts());
    let layout = Rc::new(RefCell::new(TextLayout::default()));
    let (_, cx) = app.add_window_view(|_, _| Probe(layout.clone()));
    cx.update(|window, app| window.draw(app).clear(app));
    let text = layout.borrow();
    let extracted = text.wrapped_text();
    assert!(extracted.ends_with('…'), "{extracted:?}");
    assert!(extracted.len() < TEXT.len());
    let lines = text.line_layouts();
    assert_eq!(lines[0].row_count(), 2);
    assert!(lines[0].row_width(1) <= px(67.));
}

#[cfg(target_os = "macos")]
#[test]
fn source_adjacent_tab_moves_the_entire_ffi_ligature() {
    let system = WindowTextSystem::new(Arc::new(TextSystem::new(native_fonts())));
    let text = "אב\tffiZ";
    let run = TextRun {
        len: text.len(),
        font: font("Hoefler Text"),
        ..Default::default()
    };
    let stop = tab_stops::tab_stop_width(&system, &run.font, px(17.), 8);
    let mut line = system.shape_line(text.into(), px(17.), &[run], None);
    let ffi = text.find("ffi").unwrap();
    let glyph = |line: &LineLayout, byte| {
        line.runs
            .iter()
            .flat_map(|run| &run.glyphs)
            .find(|g| g.index == byte)
            .unwrap()
            .clone()
    };
    let old = glyph(&line, ffi);
    let old_gap = glyph(&line, ffi + 3).position.x - old.position.x;
    tab_stops::expand_tabs(&mut line, stop);
    let c = line
        .bidi_clusters
        .as_ref()
        .unwrap()
        .iter()
        .find(|c| c.bytes.start == ffi)
        .unwrap();
    assert_eq!(&text[c.bytes.clone()], "ffi");
    assert_eq!(glyph(&line, ffi).id, old.id);
    assert!(
        (glyph(&line, ffi + 3).position.x - glyph(&line, ffi).position.x - old_gap).abs()
            < px(0.001)
    );
    assert_round_trips(text, &line);
}

#[test]
fn accessibility_and_ime_rects_enclose_the_selected_rtl_glyph() {
    use gpui::{
        AppContext, Context, Entity, EntityInputHandler, IntoElement, ParentElement, Render,
        Styled, TestAppContext, TestDispatcher, Window, div,
    };
    use gpui_base::input::{Input, InputState};
    const TEXT: &str = "🙂AאבגZ";
    struct Field(Entity<InputState>);
    impl Render for Field {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(300.))
                .h(px(50.))
                .font_family("Noto Sans Hebrew")
                .text_size(px(20.))
                .child(Input::new(&self.0))
        }
    }
    let mut app =
        TestAppContext::build_with_text_system(TestDispatcher::new(0), None, native_fonts());
    app.update(gpui_base::init);
    let (view, cx) = app.add_window_view(|window, app| {
        Field(app.new(|app| InputState::new(window, app).default_value(TEXT)))
    });
    cx.update(|window, app| {
        window.draw(app).clear(app);
        let state = view.read(app).0.clone();
        state.update(app, |state, app| {
            let alef = TEXT.find('א').unwrap();
            let bet = TEXT.find('ב').unwrap();
            let gimel = TEXT.find('ג').unwrap();
            let at = |byte| state.range_to_bounds(&(byte..byte)).unwrap().left();
            let left = at(gimel);
            let right = at(bet);
            assert!(right - left > px(1.));
            let ax = state.range_to_bounds(&(bet..gimel)).unwrap();
            assert!(
                (ax.left() - left).abs() < px(0.01) && (ax.right() - right).abs() < px(0.01),
                "AX {ax:?} expected {left:?}..{right:?}"
            );
            let bounds = state.input_bounds();
            let utf16 = |i| TEXT[..i].encode_utf16().count();
            let ime = state
                .bounds_for_range(utf16(bet)..utf16(gimel), bounds, window, app)
                .unwrap();
            assert!(
                (ime.left() - left).abs() < px(0.01) && (ime.right() - right).abs() < px(0.01),
                "IME {ime:?} expected {left:?}..{right:?}"
            );
            let whole = state.range_to_bounds(&(alef..gimel)).unwrap();
            assert!(whole.left() <= ax.left() && whole.size.width > ax.size.width);
        });
    });
}

#[test]
fn kit_editor_host_keeps_upstream_and_downstream_on_their_soft_rows() {
    use gpui::{AvailableSpace, Styled, TestAppContext, TestDispatcher, canvas, size};
    use gpui_base::text::editor_host::{
        BlockNode, Caret, FlowPosition, InlineNode, Paragraph, RenderContext, collect_leaf_geometry,
    };
    let mut app =
        TestAppContext::build_with_text_system(TestDispatcher::new(0), None, native_fonts());
    app.update(gpui_base::init);
    let cx = app.add_empty_window();
    let observed = std::rc::Rc::new(std::cell::Cell::new(0));
    let result = observed.clone();
    cx.draw(
        point(px(0.), px(0.)),
        size(
            AvailableSpace::Definite(px(86.)),
            AvailableSpace::MaxContent,
        ),
        |_, _| {
            canvas(
                move |_, window, app| {
                    let text = "אבג AB12 مرحبا אבג AB12 مرحبا אבג AB12";
                    let mut paragraph = Paragraph::default();
                    paragraph.push(InlineNode::new(text));
                    let block = BlockNode::Paragraph(paragraph.with_leaf_key(5));
                    let mut element = block.render(
                        0,
                        FlowPosition::at(&[&block], 0, true),
                        &RenderContext::from_app(app),
                        window,
                        app,
                    );
                    element.layout_as_root(
                        size(
                            AvailableSpace::Definite(px(86.)),
                            AvailableSpace::MaxContent,
                        ),
                        window,
                        app,
                    );
                    let (_, leaves) = collect_leaf_geometry(Default::default(), || {
                        element.prepaint_at(point(px(3.), px(7.)), window, app)
                    });
                    let leaf = &leaves[&5];
                    let mut seams = 0;
                    for (i, _) in text.char_indices().skip(1) {
                        let before = leaf.position_for_caret(Caret::upstream(i));
                        let after = leaf.position_for_caret(Caret::new(i));
                        if after.y > before.y {
                            assert!((after.y - before.y - leaf.line_height()).abs() < px(0.01));
                            for (caret, pos) in
                                [(Caret::upstream(i), before), (Caret::new(i), after)]
                            {
                                assert!(
                                    [-0.05, 0.05].iter().any(|dx| leaf.caret_for_position(point(
                                        pos.x + px(*dx),
                                        pos.y + leaf.line_height() / 2.
                                    )) == caret),
                                    "caret {caret:?}, position {pos:?}"
                                );
                            }
                            seams += 1;
                        }
                    }
                    assert!(seams >= 2, "expected at least two soft breaks");
                    result.set(seams);
                },
                |_, _, _, _| {},
            )
            .w(px(86.))
            .h(px(220.))
        },
    );
    assert!(observed.get() >= 2);
}

#[test]
fn shimmer_overlay_uses_the_glyph_bounds_of_every_mixed_row() {
    use gpui::{
        Context, IntoElement, ParentElement, Render, Styled, TestAppContext, TestDispatcher,
        Window, div,
    };
    use gpui_component::shimmer::ShimmerText;
    use std::{collections::BTreeMap, time::Duration};
    struct Label;
    impl Render for Label {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(85.))
                .font_family("Noto Sans Hebrew")
                .text_size(px(20.))
                .line_height(px(30.))
                .child(
                    ShimmerText::new("AאבגZ AאבגZ AאבגZ AאבגZ")
                        .spread(1.)
                        .duration(Duration::from_secs(2)),
                )
        }
    }
    let mut app =
        TestAppContext::build_with_text_system(TestDispatcher::new(0), None, native_fonts());
    app.update(gpui_component::init);
    let (_, cx) = app.add_window_view(|_, _| Label);
    let draw = |window: &mut Window, app: &mut gpui::App| {
        window.refresh();
        window.draw(app).clear(app);
        let mut counts = BTreeMap::new();
        for primitive in window.painted_sprites() {
            let (bounds, _) = primitive.split_once(" ContentMask").unwrap();
            *counts.entry(bounds.to_owned()).or_insert(0usize) += 1;
        }
        counts
    };
    let plain = cx.update(draw);
    assert!(plain.len() >= 16, "{plain:?}");
    cx.cx.executor().advance_clock(Duration::from_secs(1));
    let lit = cx.update(draw);
    assert_eq!(
        plain.keys().collect::<Vec<_>>(),
        lit.keys().collect::<Vec<_>>(),
        "highlight and text must occupy identical glyph boxes"
    );
    for (bounds, n) in &plain {
        assert!(lit[bounds] > *n, "missing overlay at {bounds}");
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
#[test]
fn reset_trailing_spaces_keep_the_painters_glyph_stream_in_visual_order() {
    let system = WindowTextSystem::new(Arc::new(TextSystem::new(native_fonts())));
    let text = "A\u{202e}abc def ghi jkl mno pqr stu vwx\u{202c}Z";
    let run = TextRun {
        len: text.len(),
        font: font("Noto Sans Hebrew"),
        ..Default::default()
    };
    let lines = system
        .shape_text(text.into(), px(20.), &[run], Some(px(61.)), None)
        .unwrap();
    let rows = lines[0].backend_rows.as_ref().unwrap();
    let paragraph = &lines[0].unwrapped_layout;
    let mut embedded_word_ends = 0;
    for row in rows {
        if text[row.bytes.clone()].ends_with(' ') && row.clusters.iter().any(|c| c.rtl) {
            embedded_word_ends += 1;
        }
        let mut expected = Vec::new();
        for cluster in &row.clusters {
            for run in &paragraph.runs {
                for glyph in run
                    .glyphs
                    .iter()
                    .filter(|g| cluster.bytes.contains(&g.index))
                {
                    expected.push((run.font_id, glyph.id, glyph.index));
                }
            }
        }
        let actual: Vec<_> = row
            .layout
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter().map(move |g| (run.font_id, g.id, g.index)))
            .collect();
        assert_eq!(
            actual,
            expected,
            "paint order for {:?}",
            &text[row.bytes.clone()]
        );
    }
    assert!(embedded_word_ends >= 2);
}
