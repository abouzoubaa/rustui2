use gpui::{
    AppContext as _, Bounds, Context, IntoElement, LongPressEvent, Modifiers, ParentElement as _,
    Pixels, Render, Styled as _, TestAppContext, TouchPhase, VisualTestContext, Window, canvas,
    div, point, px, size,
};
use gpui_base::TextSelection;
use gpui_component::{
    Root, WindowExt as _,
    notification::{Notification, NotificationDelivery},
    text::TextView,
};
use std::{cell::Cell, rc::Rc, time::Duration};

struct Host;

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(24.)).child(
            TextView::markdown("root-overlay-text", "Selectable text in a window").selectable(true),
        )
    }
}

fn mount(cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(gpui_component::init);
    let (_, window) = cx.add_window_view(|window, cx| {
        let content = cx.new(|_| Host);
        Root::new(content, window, cx)
    });
    window.simulate_resize(size(px(800.), px(600.)));
    window.update(|window, cx| window.draw(cx).clear(cx));
    window
}

#[gpui::test]
fn first_toast_mounts_repositions_on_resize_and_last_toast_unmounts(cx: &mut TestAppContext) {
    let window = mount(cx);
    let painted = Rc::new(Cell::new(None));
    window.update(|window, cx| {
        let captured = painted.clone();
        window.push_notification(
            Notification::new()
                .delivery(NotificationDelivery::InApp)
                .autohide(false)
                .content(move |_, _, _| {
                    let captured = captured.clone();
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, _, _| captured.set(Some(bounds)),
                    )
                    .h(px(24.))
                    .w_full()
                    .into_any_element()
                }),
            cx,
        );
    });
    window.update(|window, cx| window.draw(cx).clear(cx));
    let original = painted.take().expect("first toast was painted");

    window.simulate_resize(size(px(940.), px(700.)));
    window.update(|window, cx| window.draw(cx).clear(cx));
    let resized = painted.take().expect("toast painted after resize");
    assert_ne!(original.origin, resized.origin);
    assert_eq!(original.size, resized.size);

    window.update(|window, cx| window.clear_notifications(cx));
    window.executor().advance_clock(Duration::from_secs(1));
    window.run_until_parked();
    painted.take();
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert!(painted.take().is_none(), "closed toast still painted");
}

fn copy_button(window: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        let tree: serde_json::Value = serde_json::from_str(&window.debug_a11y_tree_json()?).unwrap();
        let bounds = &tree["nodes"].as_object()?.values().find(|node| {
            node["aria"]["role"] == "Button" && node["aria"]["label"] == "Copy"
        })?["bounds"];
        let coordinate = |key: &str| px(bounds[key].as_f64().unwrap() as f32 / window.scale_factor());
        Some(Bounds::new(
            point(coordinate("x"), coordinate("y")),
            size(coordinate("width"), coordinate("height")),
        ))
    })
}

#[gpui::test]
fn touch_edit_menu_mounts_after_long_press_and_closes_after_copy(cx: &mut TestAppContext) {
    let window = mount(cx);
    assert!(copy_button(window).is_none());
    let position = point(px(40.), px(33.));
    for phase in [TouchPhase::Started, TouchPhase::Ended] {
        window.simulate_event(LongPressEvent {
            phase,
            start_position: position,
            position,
        });
    }
    window.run_until_parked();
    let menu = copy_button(window).expect("long press opens the edit menu");
    let selected = window.update(|window, cx| TextSelection::selected_text(window, cx));
    assert!(!selected.trim().is_empty());
    assert_eq!(copy_button(window), Some(menu));

    window.simulate_click(menu.center(), Modifiers::default());
    window.run_until_parked();
    assert!(copy_button(window).is_none(), "Copy closes the edit menu");
    window.update(|window, cx| {
        assert_eq!(TextSelection::selected_text(window, cx), selected);
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()),
            Some(selected.trim().to_owned()),
        );
    });
}
