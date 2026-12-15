//! Sample an open, controlled RustUI picker with the native text system.
use super::{BATCH, Sample};
use rustui::{
    gpui::{TestAppContext, TestDispatcher},
    prelude::{Binding, DatePicker, Frame, NaiveDate, View},
    runtime::ComponentHost,
    theme::{AppearanceMode, activate_theme, parse_theme},
};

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

pub(super) fn run(iterations: usize, wide: bool) {
    const NAVIGATION: [&str; 4] = ["pagedown", "right", "pageup", "left"];
    assert!(iterations > 0 && iterations.is_multiple_of(BATCH));
    let date = NaiveDate::from_ymd_opt(if wide { 10000 } else { 2026 }, 1, 15).unwrap();
    let mut cx = TestAppContext::build_with_text_system(
        TestDispatcher::new(0),
        None,
        rustui::headless_text_system(),
    );
    let theme = parse_theme(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../themes/macos27.json"
    )))
    .unwrap();
    cx.update(|app| {
        rustui::gpui_component::init(app);
        activate_theme(&theme, Some(AppearanceMode::Dark), app).unwrap();
    });
    let (owner, window) =
        cx.add_window_view(|_, cx| ComponentHost::new(CalendarFixture { date: Some(date) }, cx));
    window.update(|window, app| {
        window.draw(app).clear(app);
        window.focus_next(app);
        assert!(
            window.focused(app).is_some(),
            "the picker must receive focus"
        );
        window.draw(app).clear(app);
    });
    window.simulate_keystrokes("enter");
    window.update(|window, app| window.draw(app).clear(app));
    let mut navigate = |key: &str| {
        window.simulate_keystrokes(key);
        window.update(|window, app| window.draw(app).clear(app));
    };
    for key in NAVIGATION.into_iter().cycle().take(32) {
        navigate(key);
    }

    let mut samples = Vec::with_capacity(iterations);
    for key in NAVIGATION.into_iter().cycle().take(iterations) {
        let mut sample = Sample::new();
        sample.record(|| navigate(key));
        samples.push(sample);
    }
    navigate("right");
    window.update(|_, app| assert_eq!(owner.read(app).component().date, Some(date)));
    window.simulate_keystrokes("enter");
    window.update(|_, app| assert_eq!(owner.read(app).component().date, date.succ_opt()));

    for (index, batch) in samples.chunks_exact(BATCH).enumerate() {
        let user = batch.iter().map(|sample| sample.user_s).sum::<f64>();
        let system = batch.iter().map(|sample| sample.system_s).sum::<f64>();
        println!("HEADLESS_BATCH {} {user:.9} {system:.9}", index + 1);
    }
    for sample in samples {
        let (allocations, bytes) = sample
            .allocations
            .map_or(("-".into(), "-".into()), |(count, bytes)| {
                (count.to_string(), bytes.to_string())
            });
        println!(
            "HEADLESS_SAMPLE {} {allocations} {bytes}",
            sample.nanoseconds
        );
    }
}
