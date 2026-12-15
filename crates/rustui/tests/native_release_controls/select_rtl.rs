use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, AppContext as _, Bounds, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Render, SharedString, Styled as _, TestAppContext, TextAlign,
    Window, canvas, div, px, size,
};
use gpui_component::{
    IndexPath,
    searchable_list::SearchableListItem,
    select::{SearchableVec, Select, SelectState},
};

struct SelectHost {
    state: Entity<SelectState<SearchableVec<&'static str>>>,
    rtl: bool,
    fixed_width: bool,
}

impl Render for SelectHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let select = Select::new(&self.state).right_to_left(self.rtl);
        div()
            .debug_selector(|| "select-trigger".to_owned())
            .ml(px(300.))
            .w(px(120.))
            .child(if self.fixed_width {
                select.menu_width(px(240.))
            } else {
                select.auto_fit_menu(true)
            })
    }
}

#[gpui::test]
fn select_popup_alignment_follows_trigger_direction_at_either_width(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    for (rtl, fixed_width) in [(false, false), (true, false), (false, true), (true, true)] {
        let (_, window) = cx.add_window_view(move |window, cx| {
            let options =
                SearchableVec::new(vec!["Rust", "A substantially longer option in the list"]);
            SelectHost {
                state: cx.new(|cx| SelectState::new(options, None, window, cx)),
                rtl,
                fixed_width,
            }
        });
        window.simulate_resize(size(px(800.), px(600.)));
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.focus_next(cx);
            window.draw(cx).clear(cx);
        });
        window.simulate_keystrokes("enter");
        window.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = window
            .debug_bounds("select-trigger")
            .expect("select trigger");
        let popup = window
            .debug_bounds("rustui-select-popup-test")
            .expect("keyboard opens the select menu");
        assert!(popup.size.width > trigger.size.width);
        let (popup_edge, trigger_edge) = if rtl {
            (popup.right(), trigger.right())
        } else {
            (popup.left(), trigger.left())
        };
        if fixed_width {
            assert_eq!(popup.size.width, px(240.));
            assert_eq!(popup_edge, trigger_edge);
        } else {
            // Measured text gives the popup a fractional width. The renderer
            // rounds the outer edge and the width to device pixels separately.
            let device_pixel = window.update(|window, _| px(1.0 / window.scale_factor()));
            assert!(
                (popup_edge - trigger_edge).abs() <= device_pixel,
                "rtl={rtl}, popup {popup:?}, trigger {trigger:?}"
            );
        }
    }
}

#[derive(Clone, Copy)]
struct TitleLayout {
    bounds: Bounds<Pixels>,
    alignment: TextAlign,
}

#[derive(Clone)]
struct TriggerTitle(Rc<Cell<Option<TitleLayout>>>);

impl SearchableListItem for TriggerTitle {
    type Value = ();

    fn title(&self) -> SharedString {
        "Select title".into()
    }

    fn value(&self) -> &Self::Value {
        &()
    }

    fn display_title(&self) -> Option<AnyElement> {
        let layout = self.0.clone();
        Some(
            canvas(
                move |bounds, window, _| {
                    layout.set(Some(TitleLayout {
                        bounds,
                        alignment: window.text_style().text_align,
                    }));
                },
                |_, (), _, _| {},
            )
            .w_full()
            .h(px(10.))
            .into_any_element(),
        )
    }
}

struct TriggerHost {
    state: Entity<SelectState<SearchableVec<TriggerTitle>>>,
    rtl: bool,
}

impl Render for TriggerHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(160.))
            .debug_selector(|| "select-trigger".to_owned())
            .child(Select::new(&self.state).right_to_left(self.rtl))
    }
}

#[gpui::test]
fn select_trigger_mirrors_title_alignment_and_caret_position(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    for (rtl, expected_align) in [(false, TextAlign::Left), (true, TextAlign::Right)] {
        let layout = Rc::new(Cell::new(None));
        let item = TriggerTitle(layout.clone());
        let (_, window) = cx.add_window_view(move |window, cx| TriggerHost {
            state: cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(vec![item]),
                    Some(IndexPath::new(0)),
                    window,
                    cx,
                )
            }),
            rtl,
        });
        window.update(|window, cx| window.draw(cx).clear(cx));
        let trigger = window.debug_bounds("select-trigger").unwrap();
        let TitleLayout {
            bounds: title,
            alignment,
        } = layout.get().expect("the selected item's title is rendered");
        let left_gap = title.left() - trigger.left();
        let right_gap = trigger.right() - title.right();
        assert!(title.size.width > px(0.) && left_gap >= px(0.) && right_gap >= px(0.));
        assert_eq!(alignment, expected_align, "rtl={rtl}");
        if rtl {
            assert!(left_gap > right_gap, "the caret is left of the title");
        } else {
            assert!(right_gap > left_gap, "the caret is right of the title");
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "R-UNIFY reproducer: fails on shipping; must pass when the native control lands; paths 24, 26, 31, 33"]
fn searchable_select_propagates_the_control_direction() {
    use gpui::{HeadlessAppContext, Keystroke};
    use gpui_base::ElementExt as _;
    use std::sync::Arc;

    #[derive(Clone)]
    struct PopupOption(Rc<Cell<Option<Pixels>>>);

    impl SearchableListItem for PopupOption {
        type Value = ();

        fn title(&self) -> SharedString {
            "Option".into()
        }

        fn value(&self) -> &Self::Value {
            &()
        }

        fn render(&self, _: &mut Window, _: &mut gpui::App) -> impl IntoElement {
            let x = self.0.clone();
            div()
                .size(px(24.))
                .on_prepaint(move |b, _, _| x.set(Some(b.center().x)))
        }
    }

    struct SearchablePopupHost {
        state: Entity<SelectState<SearchableVec<PopupOption>>>,
        rtl: bool,
    }

    impl Render for SearchablePopupHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().ml(px(300.)).w(px(120.)).child(
                Select::new(&self.state)
                    .menu_width(px(240.))
                    .search_placeholder("")
                    .right_to_left(self.rtl),
            )
        }
    }

    let mut cx = HeadlessAppContext::with_platform(
        Arc::new(gpui_apple::AppleTextSystem::new()),
        Arc::new(rustui::component_assets()),
        || {
            Ok(Some(Box::new(
                gpui_apple::metal_renderer::MetalHeadlessRenderer::new()?,
            )))
        },
    );
    cx.update(|app| {
        gpui_component::init(app);
        gpui_base::LayoutDirection::Ltr.set_global(app);
    });
    let mut cases = Vec::new();
    for rtl in [false, true] {
        let option = Rc::new(Cell::new(None));
        let item = PopupOption(option.clone());
        let window = cx
            .open_window(size(px(800.), px(600.)), |window, app| {
                app.new(|cx| SearchablePopupHost {
                    state: cx.new(|cx| {
                        SelectState::new(SearchableVec::new(vec![item]), None, window, cx)
                            .searchable(true)
                    }),
                    rtl,
                })
            })
            .unwrap()
            .into();
        cx.update_window(window, |_, w, app| {
            w.draw(app).clear(app);
            w.focus_next(app);
            w.draw(app).clear(app);
            w.dispatch_keystroke(Keystroke::parse("enter").unwrap(), app);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, w, app| w.draw(app).clear(app))
            .unwrap();
        // Finish the dropdown's entry animation on the virtual test clock.
        cx.advance_clock(std::time::Duration::from_millis(200));
        let popup = cx
            .update_window(window, |_, w, app| {
                w.draw(app).clear(app);
                w.painted_quads()
                    .into_iter()
                    .map(|q| q.bounds.map(|v| v.0 / w.scale_factor()))
                    .find(|b| b.size.width == 240. && b.size.height > 40.)
                    .expect("open 240 px popup")
            })
            .unwrap();
        let option_x = f32::from(option.get().expect("option rendered"));
        let empty = cx.capture_screenshot(window).unwrap();
        // With an empty placeholder the search prefix is the only ink
        // in the row apart from the caret. Compare two nonempty queries
        // so the trailing busy/clear icon does not count as typed text.
        let mut type_key = |key| {
            cx.update_window(window, |_, w, app| {
                assert!(w.dispatch_keystroke(Keystroke::parse(key).unwrap(), app));
            })
            .unwrap();
            cx.run_until_parked();
            cx.update_window(window, |_, w, app| w.draw(app).clear(app))
                .unwrap();
            cx.capture_screenshot(window).unwrap()
        };
        let first = type_key("o");
        let second = type_key("p");
        let scale = empty.width() as f32 / 800.;
        let left = (popup.left() * scale) as u32;
        let top = (popup.top() * scale) as u32;
        let right = (popup.right() * scale) as u32;
        let mut prefix = Vec::new();
        let mut text = Vec::new();
        let inset = (5. * scale) as u32;
        for x in left + inset..right - inset {
            for y in top + inset..top + (25. * scale) as u32 {
                let pixel = empty.get_pixel(x, y);
                if pixel != empty.get_pixel(left.midpoint(right), y) {
                    prefix.push(x);
                }
                if first.get_pixel(x, y) != second.get_pixel(x, y) {
                    text.push(x);
                }
            }
        }
        let right_half = |xs: &[u32]| {
            assert!(!xs.is_empty(), "expected visible search ink");
            xs[xs.len() / 2] > left.midpoint(right)
        };
        cases.push((
            right_half(&prefix),
            right_half(&text),
            option_x > popup.center().x,
        ));
    }
    assert_eq!(
        cases,
        [(false, false, false), (true, true, true)],
        "right half (search prefix, typed text, option content), LTR and control-only RTL"
    );
}
