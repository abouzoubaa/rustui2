#![cfg(target_os = "linux")]

use gpui::{
    AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, WindowOptions, div,
};
use std::{cell::Cell, rc::Rc};

struct WindowContents(Rc<Cell<bool>>);

impl Render for WindowContents {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.set(true);
        div().child("RustUI native window")
    }
}

#[test]
#[ignore = "requires a running Wayland compositor or an X11 server"]
fn draws_a_window_on_the_configured_display() {
    let rendered = Rc::new(Cell::new(false));
    let completed = Rc::new(Cell::new(false));
    let frame_completed = completed.clone();
    gpui_platform::application().run(move |cx| {
        assert!(
            !cx.displays().is_empty(),
            "a native display output is required"
        );
        cx.open_window(WindowOptions::default(), |window, cx| {
            window.on_next_frame({
                let rendered = rendered.clone();
                move |_, cx| {
                    assert!(rendered.get(), "the native window must have rendered");
                    frame_completed.set(true);
                    cx.quit();
                }
            });
            cx.new(|_| WindowContents(rendered))
        })
        .expect("open a native window");
    });
    assert!(completed.get(), "the native window must receive a frame");
}
