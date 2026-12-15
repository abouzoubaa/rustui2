#![cfg(target_os = "macos")]
use rustui::{
    prelude::{Binding, DatePicker, Frame, NaiveDate, View},
    runtime::ComponentHost,
    theme::{AppearanceMode, activate_theme, parse_theme},
};
use std::path::PathBuf;
struct CalendarFixture {
    date: Option<NaiveDate>,
}

impl View for CalendarFixture {
    fn body(&self) -> impl View {
        Frame(DatePicker(
            "Due date",
            Binding::new(
                self.date,
                |owner: &Self| owner.date,
                |owner, date| owner.date = date,
            ),
        ))
        .width(240.)
        .height(32.)
    }
}

#[test]
fn calendar_surface() {
    let output = PathBuf::from(std::env::var_os("CALENDAR_RGBA_OUTPUT").unwrap());
    for (mode, appearance) in [
        ("light", AppearanceMode::Light),
        ("dark", AppearanceMode::Dark),
    ] {
        for year in [2026, 10000] {
            let mut cx = rustui::headless_metal_test_context();
            let date = NaiveDate::from_ymd_opt(year, 1, 15).unwrap();
            let theme = parse_theme(include_str!("../../../themes/macos27.json")).unwrap();
            cx.update(|app| {
                rustui::gpui_component::init(app);
                activate_theme(&theme, Some(appearance), app).unwrap();
            });
            let executor = cx.executor();
            let (owner, window) = cx.add_window_view(|_, cx| {
                ComponentHost::new(CalendarFixture { date: Some(date) }, cx)
            });
            window.update(|w, a| {
                w.draw(a).clear(a);
                w.focus_next(a);
                assert!(w.focused(a).is_some());
                w.draw(a).clear(a);
            });
            for (index, key) in [
                "enter", "pagedown", "right", "pageup", "left", "right", "enter",
            ]
            .into_iter()
            .enumerate()
            {
                window.simulate_keystrokes(key);
                window.update(|w, a| w.draw(a).clear(a));
                executor.advance_clock(std::time::Duration::from_millis(600));
                window.run_until_parked();
                window.update(|w, a| {
                    w.draw(a).clear(a);
                    assert_eq!(
                        owner.read(a).component().date,
                        if index == 6 {
                            date.succ_opt()
                        } else {
                            Some(date)
                        }
                    );
                    let img = w.render_to_image().unwrap();
                    let dims = img.dimensions();
                    assert!(dims.0 > 0 && dims.1 > 0);
                    let mut colors = img.pixels().map(|p| p.0);
                    let first = colors.next().unwrap();
                    assert!(colors.any(|p| p != first), "empty surface at {key}");
                    let name = format!("{mode}-{year}-{index}-{key}-{}x{}.rgba", dims.0, dims.1);
                    std::fs::write(output.join(name), img.as_raw()).unwrap();
                });
            }
            window.update(|w, _| w.remove_window());
            cx.run_until_parked();
            cx.quit();
        }
    }
}
