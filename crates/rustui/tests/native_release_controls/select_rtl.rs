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
