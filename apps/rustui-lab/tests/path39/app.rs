// A real main-thread AppKit window, linked against the Lab observer build.
use gpui::{AppContext as _, WindowBounds, WindowOptions, px, size};

unsafe extern "C" {
    fn check_display_sync();
}

fn main() {
    gpui_platform::application().run(|cx| {
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(640.), px(400.)), cx)),
            ..Default::default()
        };
        cx.open_window(options, |window, cx| {
            // Composition elides the default overlay until the tree splits.
            // Add a GPUI surface so both it and the default overlay get layers.
            window
                .enable_window_composition()
                .unwrap()
                .create_gpui_surface(None)
                .unwrap();
            cx.new(|_| gpui::Empty)
        })
        .unwrap();
        cx.activate(true);
        // SAFETY: GPUI runs the launch callback on AppKit's main thread.
        unsafe { check_display_sync() };
    });
    panic!("AppKit quit before the display-sync checks finished");
}
