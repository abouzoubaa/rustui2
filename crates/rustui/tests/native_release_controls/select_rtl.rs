use gpui::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, Styled as _, TestAppContext, Window, div, px, size,
};
use gpui_component::select::{SearchableVec, Select, SelectState};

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
