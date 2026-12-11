//! Count shaper calls at the first painted revision and check native Metal output.
use super::*;
use gpui::{
    BackendWrappedRow, Bounds, DevicePixels, Font, FontId, FontMetrics, FontRun, GlyphId, Hsla,
    LineLayout, MissingGlyphSink, Pixels, PlatformTextSystem, RenderGlyphParams, Size,
    TextRenderingMode,
};
use std::{
    borrow::Cow,
    sync::atomic::{AtomicUsize, Ordering},
};

type ObserveLayout =
    dyn Fn(&dyn PlatformTextSystem, &str, Pixels, &[FontRun]) -> LineLayout + Send + Sync;

struct ObservedTextSystem {
    inner: Arc<dyn PlatformTextSystem>,
    observe: Box<ObserveLayout>,
}

impl PlatformTextSystem for ObservedTextSystem {
    fn layout_line(&self, text: &str, size: Pixels, runs: &[FontRun]) -> LineLayout {
        (self.observe)(self.inner.as_ref(), text, size, runs)
    }

    fn layout_line_wrapped(
        &self,
        text: &str,
        size: Pixels,
        runs: &[FontRun],
        width: Pixels,
        max: Option<usize>,
    ) -> Option<Vec<BackendWrappedRow>> {
        self.inner.layout_line_wrapped(text, size, runs, width, max)
    }
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> gpui::Result<()> {
        self.inner.add_fonts(fonts)
    }
    fn set_missing_glyph_sink(&self, sink: Option<Arc<dyn MissingGlyphSink>>) {
        self.inner.set_missing_glyph_sink(sink)
    }
    fn all_font_names(&self) -> Vec<String> {
        self.inner.all_font_names()
    }
    fn font_id(&self, font: &Font) -> gpui::Result<FontId> {
        self.inner.font_id(font)
    }
    fn prewarm_fonts(&self, ids: &[FontId]) {
        self.inner.prewarm_fonts(ids)
    }
    fn font_metrics(&self, id: FontId) -> FontMetrics {
        self.inner.font_metrics(id)
    }
    fn typographic_bounds(&self, font: FontId, glyph: GlyphId) -> gpui::Result<Bounds<f32>> {
        self.inner.typographic_bounds(font, glyph)
    }
    fn advance(&self, font: FontId, glyph: GlyphId) -> gpui::Result<Size<f32>> {
        self.inner.advance(font, glyph)
    }
    fn glyph_for_char(&self, font: FontId, ch: char) -> Option<GlyphId> {
        self.inner.glyph_for_char(font, ch)
    }
    fn glyph_raster_bounds(&self, p: &RenderGlyphParams) -> gpui::Result<Bounds<DevicePixels>> {
        self.inner.glyph_raster_bounds(p)
    }
    fn rasterize_glyph(
        &self,
        p: &RenderGlyphParams,
        bounds: Bounds<DevicePixels>,
    ) -> gpui::Result<(Size<DevicePixels>, Vec<u8>)> {
        self.inner.rasterize_glyph(p, bounds)
    }
    fn recommended_rendering_mode(&self, font: FontId, size: Pixels) -> TextRenderingMode {
        self.inner.recommended_rendering_mode(font, size)
    }
    fn glyph_dilation_for_color(&self, color: Hsla) -> u8 {
        self.inner.glyph_dilation_for_color(color)
    }
}

fn edits() -> impl Iterator<Item = Edit> {
    cases()
        .into_iter()
        .chain(newline_cases())
        .filter(|e| matches!(e.name, "block-close" | "string-close" | "newline-middle"))
}

fn prepare(edit: &Edit, cx: &mut gpui::TestAppContext) -> ScriptedFixture {
    let prefix = &edit.before[..edit.offset];
    let position = rustui::gpui_component::input::Position::new(
        prefix.matches('\n').count() as u32,
        prefix.rsplit('\n').next().unwrap().len() as u32,
    );
    let fixture = ScriptedFixture::prepare_typing_document(cx, edit.before.clone(), position);
    cx.executor().advance_clock(KEY_INTERVAL);
    fixture
}

fn observe_edit(
    edit: &Edit,
    fixture: &mut ScriptedFixture,
    mut capture: impl FnMut(&str, &mut gpui::VisualTestContext),
) {
    let start = fixture.window.update(|w, _| w.layout_stats().frames);
    let editor = fixture.editor.as_ref().unwrap().clone();
    let mut seen = false;
    fixture.dispatch(Scene::Typing, 0, Some(edit.key));
    let mut observe = |window: &mut gpui::VisualTestContext| {
        if !seen
            && window.update(|w, cx| {
                w.layout_stats().frames > start && editor.read(cx).fast_current_text_was_painted()
            })
        {
            capture("first", window);
            seen = true;
        }
    };
    observe(&mut fixture.window);
    fixture.finish_typing_observing(observe);
    assert!(seen, "{} never painted the edit", edit.name);
    capture("settled", &mut fixture.window);
}

#[test]
fn first_paint_of_tab_free_delimiters_does_not_shape_an_unused_space() {
    for edit in edits() {
        let spaces = Arc::new(AtomicUsize::new(0));
        let count = spaces.clone();
        let counter = ObservedTextSystem {
            inner: Arc::new(gpui::NoopTextSystem::new()),
            observe: Box::new(move |inner, text, size, runs| {
                if text == " " {
                    count.fetch_add(1, Ordering::Relaxed);
                }
                inner.layout_line(text, size, runs)
            }),
        };
        let mut cx = gpui::TestAppContext::build_with_text_system(
            gpui::TestDispatcher::new(0),
            None,
            Arc::new(counter),
        );
        let mut fixture = prepare(&edit, &mut cx);
        assert!(
            spaces.swap(0, Ordering::Relaxed) > 0,
            "fixture must exercise the space shaper"
        );
        observe_edit(&edit, &mut fixture, |stage, _| {
            assert_eq!(spaces.load(Ordering::Relaxed), 0, "{} {stage}", edit.name);
        });
        close(cx, fixture);
    }
}

#[test]
fn cold_visible_source_rows_reach_the_native_shaper_before_first_paint() {
    use std::sync::{Mutex, atomic::AtomicBool};

    fn thread_cpu_ns() -> u64 {
        unsafe extern "C" {
            fn clock_gettime_nsec_np(clock: libc::clockid_t) -> u64;
        }
        // Darwin reads the foreground thread clock without sampling other threads.
        unsafe { clock_gettime_nsec_np(libc::CLOCK_THREAD_CPUTIME_ID) }
    }

    let profiling = std::env::var_os("RUSTUI_EDITOR_NATIVE_ROW_PROFILE").is_some();
    for edit in edits() {
        let active = Arc::new(AtomicBool::new(false));
        let capture = active.clone();
        let rows = Arc::new(Mutex::new(Vec::new()));
        let captured = rows.clone();
        let system = ObservedTextSystem {
            inner: rustui::headless_text_system(),
            observe: Box::new(move |inner, text, size, runs| {
                if !capture.load(Ordering::Relaxed) {
                    return inner.layout_line(text, size, runs);
                }
                let start = if profiling { thread_cpu_ns() } else { 0 };
                let line = inner.layout_line(text, size, runs);
                let elapsed = if profiling {
                    thread_cpu_ns() - start
                } else {
                    0
                };
                captured
                    .lock()
                    .unwrap()
                    .push((text.to_owned(), runs.len(), elapsed));
                line
            }),
        };
        let mut cx = gpui::TestAppContext::build_with_text_system(
            gpui::TestDispatcher::new(0),
            None,
            Arc::new(system),
        );
        let mut fixture = prepare(&edit, &mut cx);
        active.store(true, Ordering::Relaxed);
        observe_edit(&edit, &mut fixture, |stage, _| {
            if stage == "first" {
                active.store(false, Ordering::Relaxed);
            }
        });
        let rows = rows.lock().unwrap();
        let first_id = if edit.name == "newline-middle" {
            5004
        } else {
            5005
        };
        let expected_runs = if edit.name == "block-close" { 1 } else { 5 };
        for id in [first_id, first_id + 1] {
            let source = format!("    let value_{id} = {id};");
            let calls: Vec<_> = rows.iter().filter(|(text, _, _)| text == &source).collect();
            assert_eq!(calls.len(), 1, "{} {source}", edit.name);
            assert_eq!(calls[0].1, expected_runs, "{} {source}", edit.name);
        }
        if profiling {
            for (text, runs, cpu_ns) in rows.iter() {
                println!("NATIVE_ROW {} {runs} {cpu_ns} {text:?}", edit.name);
            }
        }
        close(cx, fixture);
    }
}

#[test]
fn first_and_settled_delimiter_frames_keep_text_and_visible_caret() {
    let images = std::env::var_os("RUSTUI_EDITOR_FRAME_OUTPUT").map(std::path::PathBuf::from);
    for edit in edits() {
        let mut cx = rustui::headless_metal_test_context();
        let mut fixture = prepare(&edit, &mut cx);
        let editor = fixture.editor.as_ref().unwrap().clone();
        let owner = fixture.owner.clone();
        let mut expected = edit.before.clone();
        expected.replace_range(edit.offset..edit.offset + edit.removed, edit.inserted);
        let cursor = edit.offset + edit.inserted.len();
        observe_edit(&edit, &mut fixture, |stage, window| {
            window.update(|w, cx| {
                let state = editor.read(cx);
                assert!(state.text() == expected.as_str());
                assert_eq!(owner.read(cx).component().source, expected);
                assert_eq!(state.cursor(), cursor);
                assert_eq!(state.selected_range(), cursor..cursor);
                let geometry = state.prepaint_caret_geometry().unwrap();
                let mut caret = geometry.cursor_bounds();
                caret.origin.y += geometry.scroll_offset().y;
                assert!(
                    geometry.input_bounds().intersects(&caret),
                    "{} {stage} {caret:?}",
                    edit.name
                );
                let image = w.render_to_image().unwrap();
                assert_eq!(
                    image.dimensions(),
                    ((WIDTH * 2.) as u32, (HEIGHT * 2.) as u32)
                );
                if let Some(images) = &images {
                    image
                        .save(images.join(format!("{}-{stage}.png", edit.name)))
                        .unwrap();
                    println!("{} {stage} caret={caret:?} cursor={cursor}", edit.name);
                }
            })
        });
        close(cx, fixture);
    }
}

#[test]
fn wrapped_mixed_script_preedit_keeps_its_text_caret_and_pixels() {
    use gpui::EntityInputHandler as _;
    let images = std::env::var_os("RUSTUI_EDITOR_FRAME_OUTPUT").map(std::path::PathBuf::from);
    for (locale, marked) in [("arabic", "سلام"), ("japanese", "にほん")] {
        let mut cx = rustui::headless_metal_test_context();
        let prefix = "🙂 ffi 158\tאבג office 712 ".repeat(28);
        let position = rustui::gpui_component::input::Position::new(1, 0);
        let source = format!("{prefix}\n");
        let mut fixture =
            ScriptedFixture::prepare_typing_document(&mut cx, source.clone(), position);
        let editor = fixture.editor.as_ref().unwrap().clone();
        let start = source.encode_utf16().count();
        fixture.window.update(|w, app| {
            // Exercise real proportional digits and ligatures in the editor's font.
            let face = ["Hoefler Text", "Athelas"]
                .into_iter()
                .find(|family| {
                    let system = w.text_system();
                    let font = gpui::font(*family);
                    let id = system.resolve_font(&font);
                    let size = gpui::px(14.);
                    if system.layout_width(id, size, '1') == system.layout_width(id, size, '8') {
                        return false;
                    }
                    let run = gpui::TextRun {
                        len: 3,
                        font,
                        ..Default::default()
                    };
                    let layout = system.layout_line("ffi", size, &[run], None);
                    layout
                        .runs
                        .iter()
                        .map(|run| run.glyphs.len())
                        .sum::<usize>()
                        < 3
                })
                .expect("a native font with proportional digits and an ffi ligature");
            rustui::gpui_component::Theme::global_mut(app).mono_font_family = face.into();
            w.refresh();
            w.draw(app).clear(app);
            editor.update(app, |state, cx| {
                state.set_soft_wrap(true, w, cx);
                state.replace_and_mark_text_in_range(Some(start..start), marked, Some(1..1), w, cx);
            });
            w.draw(app).clear(app);
            editor.update(app, |state, cx| {
                assert_eq!(state.value().as_ref(), format!("{source}{marked}"));
                assert_eq!(
                    state.marked_text_range(w, cx),
                    Some(start..start + marked.encode_utf16().count())
                );
                assert_eq!(
                    state.selected_text_range(false, w, cx).unwrap().range,
                    start + 1..start + 1
                );
                let input = state.input_bounds();
                let left = state.bounds_for_range(start..start, input, w, cx).unwrap();
                let caret = state
                    .bounds_for_range(start + 1..start + 1, input, w, cx)
                    .unwrap();
                assert_ne!(left.left(), caret.left());
                assert_eq!(left.top(), caret.top());
                assert!(input.intersects(&caret));
                let tab = source[..source.find('\t').unwrap()].encode_utf16().count();
                let before_tab = state.bounds_for_range(tab..tab, input, w, cx).unwrap();
                let after_tab = state
                    .bounds_for_range(tab + 1..tab + 1, input, w, cx)
                    .unwrap();
                assert_eq!(before_tab.top(), after_tab.top());
                assert!(before_tab.left() < after_tab.left());

                assert!(
                    state.display_map().wrap_row_count() > state.display_map().buffer_line_count()
                );
            });
            let first = w.render_to_image().unwrap();
            w.draw(app).clear(app);
            let next = w.render_to_image().unwrap();
            assert!(
                first.as_raw() == next.as_raw(),
                "{locale}: unchanged preedit redraw"
            );
            if let Some(images) = &images {
                first
                    .save(images.join(format!("{locale}-preedit.png")))
                    .unwrap();
            }
        });
        close(cx, fixture);
    }
}

#[test]
fn reversed_selection_and_caret_return_with_the_scrolled_source_row() {
    let images = std::env::var_os("RUSTUI_EDITOR_FRAME_OUTPUT").map(std::path::PathBuf::from);
    let source: String = (0..160)
        .map(|row| format!("let value_{row} = \"office אבג\";\n"))
        .collect();
    let token = "value_78";
    let start = source.find(token).unwrap();
    let range = start..start + token.len();
    let mut cx = rustui::headless_metal_test_context();
    let mut fixture = ScriptedFixture::prepare_typing_document(
        &mut cx,
        source.clone(),
        rustui::gpui_component::input::Position::new(78, 4),
    );
    let editor = fixture.editor.as_ref().unwrap().clone();
    fixture.window.update(|window, app| {
        editor.update(app, |state, cx| {
            state.set_selected_range_with_direction(range.clone(), true, cx);
        });
        window.draw(app).clear(app);
        let scroll = editor.read(app).scroll_y_f64();
        assert!(scroll < 0.);
        let mut original_caret = None;
        let mut selected_frame = None;
        for (stage, offset, visible) in [
            ("selected", scroll, true),
            ("away", 0., false),
            ("returned", scroll, true),
        ] {
            editor.update(app, |state, cx| state.set_scroll_y_f64(offset, cx));
            window.draw(app).clear(app);
            let state = editor.read(app);
            assert!(state.text() == source.as_str());
            assert_eq!(state.selected_range(), range);
            assert!(state.is_selection_reversed());
            assert_eq!(state.selected_text().to_string(), token);
            assert_eq!(state.cursor(), start);
            assert_eq!(state.visible_row_range().unwrap().contains(&78), visible);
            if visible {
                let geometry = state.prepaint_caret_geometry().unwrap();
                let mut caret = geometry.cursor_bounds();
                caret.origin.y += geometry.scroll_offset().y;
                assert!(geometry.input_bounds().intersects(&caret));
                assert_eq!(*original_caret.get_or_insert(caret), caret);
            }
            let frame = window.render_to_image().unwrap();
            if let Some(images) = &images {
                frame
                    .save(images.join(format!("selection-{stage}.png")))
                    .unwrap();
            }
            if stage == "selected" {
                selected_frame = Some(frame);
            } else if stage == "away" {
                assert!(selected_frame.as_ref().unwrap().as_raw() != frame.as_raw());
            }
        }
    });
    close(cx, fixture);
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
#[test]
fn fallback_reflow_and_cold_numbers_count_every_native_shape() {
    let calls = Arc::new(AtomicUsize::new(0));
    let observed = calls.clone();
    let mut app = gpui::TestAppContext::build_with_text_system(
        gpui::TestDispatcher::new(0),
        None,
        Arc::new(ObservedTextSystem {
            inner: rustui::headless_text_system(),
            observe: Box::new(move |inner, text, size, runs| {
                observed.fetch_add(1, Ordering::Relaxed);
                inner.layout_line(text, size, runs)
            }),
        }),
    );
    app.add_empty_window().update(|window, cx| {
        window.reset_layout_stats();
        calls.store(0, Ordering::Relaxed);
        let text = "A\u{202e}abcdefghijklmnop123456789\u{202c}Z";
        let run = |s: &str| gpui::TextRun {
            len: s.len(),
            font: gpui::font("Arial"),
            ..Default::default()
        };
        for width in [46., 70., 46.] {
            let shaped = window
                .text_system()
                .shape_text(
                    text.into(),
                    gpui::px(20.),
                    &[run(text)],
                    Some(gpui::px(width)),
                    None,
                )
                .unwrap();
            assert!(shaped[0].backend_rows.as_ref().unwrap().len() >= 2);
            let stats = window.layout_stats();
            assert_eq!(
                stats.lines_shaped,
                calls.load(Ordering::Relaxed) as u64,
                "width {width}"
            );
            assert_eq!(stats.lines_shaped, 1, "reuse the paragraph across reflow");
            assert!(!stats.shape_time.is_zero());
        }
        window.reset_layout_stats();
        calls.store(0, Ordering::Relaxed);
        let text = "176.32";
        let mut cold_calls = None;
        for _ in 0..2 {
            window
                .text_system()
                .shape_line(text.into(), gpui::px(19.), &[run(text)], None);
            let actual = calls.load(Ordering::Relaxed);
            assert!(
                actual > 1,
                "cold digit and pair measurements must reach CoreText"
            );
            assert_eq!(
                actual,
                *cold_calls.get_or_insert(actual),
                "repeat must use the cache"
            );
            let stats = window.layout_stats();
            assert_eq!(stats.lines_shaped, actual as u64);
            assert!(!stats.shape_time.is_zero());
            eprintln!(
                "native numeric shaping calls={actual} reported={}",
                stats.lines_shaped
            );
        }
        let shared = cx.text_system();
        let font = shared.resolve_font(&gpui::font("Arial"));
        shared.layout_width(font, gpui::px(19.), 'Q');
        assert_eq!(
            window.layout_stats().lines_shaped,
            cold_calls.unwrap() as u64 + 1
        );
        assert_eq!(
            window.layout_stats().lines_shaped,
            calls.load(Ordering::Relaxed) as u64
        );
        for (number, size, expected_calls) in [("5", 17., 1), ("48", 18., 3)] {
            window.reset_layout_stats();
            calls.store(0, Ordering::Relaxed);
            window
                .text_system()
                .shape_line(number.into(), gpui::px(size), &[run(number)], None);
            assert_eq!(
                calls.load(Ordering::Relaxed),
                expected_calls,
                "duplicate probe for {number}"
            );
            assert_eq!(window.layout_stats().lines_shaped, expected_calls as u64);
        }
    });
}
