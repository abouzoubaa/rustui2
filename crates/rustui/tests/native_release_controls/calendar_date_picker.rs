use std::{cell::RefCell, rc::Rc};

use gpui::{
    AppContext as _, Context, Entity, InteractiveElement, IntoElement, Modifiers, MouseButton,
    ParentElement, Render, TestAppContext, VisualTestContext, Window, div,
};
use gpui_base::{CalendarState, Date};
use gpui_component::{
    calendar::Calendar,
    date_picker::{DatePicker, DatePickerState},
};
use jiff::civil::{Date as CivilDate, Weekday};

struct CalendarHost {
    calendar: Entity<CalendarState>,
    picker: Entity<DatePickerState>,
}

impl Render for CalendarHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(Calendar::new(&self.calendar).number_of_months(2))
            .child(
                div().debug_selector(|| "date-picker-control".into()).child(
                    DatePicker::new(&self.picker)
                        .accessibility_label("Due date")
                        .display_value("Selected date")
                        .right_to_left(true),
                ),
            )
    }
}

fn mount(
    cx: &mut TestAppContext,
) -> (
    &mut VisualTestContext,
    Entity<CalendarState>,
    Entity<DatePickerState>,
) {
    cx.update(gpui_component::init);
    let calendar_slot = Rc::new(RefCell::new(None));
    let picker_slot = Rc::new(RefCell::new(None));
    let calendar_capture = calendar_slot.clone();
    let picker_capture = picker_slot.clone();
    let (_, window) = cx.add_window_view(move |window, cx| {
        let calendar = cx.new(|cx| CalendarState::new(window, cx));
        calendar.update(cx, |state, cx| {
            state.set_date(
                Date::Single(Some(CivilDate::new(2026, 1, 15).unwrap())),
                window,
                cx,
            );
            state.set_right_to_left(true);
        });
        let picker = cx.new(|cx| DatePickerState::new(window, cx));
        picker.update(cx, |state, cx| {
            state.set_date(CivilDate::new(2026, 1, 15).unwrap(), window, cx);
            state.set_week_start(Weekday::Monday, cx);
        });
        *calendar_capture.borrow_mut() = Some(calendar.clone());
        *picker_capture.borrow_mut() = Some(picker.clone());
        CalendarHost { calendar, picker }
    });
    window.update(|window, cx| window.draw(cx).clear(cx));
    window.update(|window, cx| window.draw(cx).clear(cx));
    let calendar = calendar_slot.borrow_mut().take().unwrap();
    let picker = picker_slot.borrow_mut().take().unwrap();
    (window, calendar, picker)
}

#[gpui::test]
fn calendar_keyboard_cursor_stays_uncommitted_until_activation(cx: &mut TestAppContext) {
    let (window, calendar, _) = mount(cx);
    let initial = CivilDate::new(2026, 1, 15).unwrap();
    let target = CivilDate::new(2026, 1, 16).unwrap();
    window.update(|window, cx| {
        calendar.update(cx, |state, cx| {
            state.set_keyboard_cursor(Some(target), cx);
            assert_eq!(state.date().start(), Some(initial));
            assert_eq!(state.keyboard_cursor(), Some(target));
            assert!(state.activate_date(target, cx));
            assert_eq!(state.date().start(), Some(target));
        });
        window.draw(cx).clear(cx);
    });
}

#[gpui::test]
fn date_picker_arrow_cursor_activates_only_on_confirm(cx: &mut TestAppContext) {
    let (window, _, picker) = mount(cx);
    let bounds = window.debug_bounds("date-picker-control").unwrap();
    window.simulate_mouse_down(bounds.center(), MouseButton::Left, Modifiers::default());
    window.simulate_mouse_up(bounds.center(), MouseButton::Left, Modifiers::default());
    window.simulate_keystrokes("right");
    assert_eq!(
        window.update(|_, cx| picker.read(cx).date().start()),
        Some(CivilDate::new(2026, 1, 15).unwrap()),
        "arrow navigation should move the keyboard cursor without committing"
    );
    window.simulate_keystrokes("enter");
    assert_eq!(
        window.update(|_, cx| picker.read(cx).date().start()),
        Some(CivilDate::new(2026, 1, 14).unwrap()),
        "in RTL, confirm should commit the cursor moved left by the Right key"
    );
}

#[gpui::test]
fn rtl_multi_month_navigation_and_date_picker_accessibility_are_exposed(cx: &mut TestAppContext) {
    let (window, calendar, picker) = mount(cx);
    window.update(|_, cx| {
        assert!(calendar.read(cx).right_to_left(cx));
        assert_eq!(picker.read(cx).week_start(), Weekday::Monday);
    });
    let tree = window.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(
        tree.contains("Due date"),
        "DatePicker label missing: {tree}"
    );
    assert!(
        tree.contains("Selected date"),
        "DatePicker display value missing: {tree}"
    );
}

#[gpui::test]
fn calendar_multi_month_count_stays_within_date_limits(cx: &mut TestAppContext) {
    let (window, calendar, _) = mount(cx);
    window.update(|window, cx| {
        calendar.update(cx, |state, cx| {
            state.set_date(Date::Single(Some(CivilDate::MAX)), window, cx);
            state.set_number_of_months(2, window, cx);
            assert_eq!(state.number_of_months(), 1);
            state.set_date(Date::Single(Some(CivilDate::MIN)), window, cx);
            assert_eq!(
                state.offset_year_month(usize::MAX),
                (i32::from(CivilDate::MAX.year()), 12)
            );
        });
        window.draw(cx).clear(cx);
    });
}

#[gpui::test]
fn calendar_only_notifies_when_the_visible_month_count_changes(cx: &mut TestAppContext) {
    let (calendar, window) = cx.add_window_view(CalendarState::new);
    let notifications = Rc::new(std::cell::Cell::new(0));
    let _observer = window.update(|_, cx| {
        let notifications = notifications.clone();
        cx.observe(&calendar, move |_, _| {
            notifications.set(notifications.get() + 1)
        })
    });

    let set_months = |n, window: &mut VisualTestContext| {
        window.update(|window, cx| {
            calendar.update(cx, |calendar, cx| {
                calendar.set_number_of_months(n, window, cx);
            });
        });
    };
    set_months(2, window);
    assert_eq!(notifications.get(), 1);
    set_months(2, window);
    assert_eq!(notifications.get(), 1);

    // At the civil upper limit, every positive request resolves to one month.
    window.update(|window, cx| {
        calendar.update(cx, |calendar, cx| {
            calendar.set_date(Date::Single(Some(CivilDate::MAX)), window, cx);
        });
    });
    set_months(2, window);
    let at_limit = notifications.get();
    set_months(usize::MAX, window);
    set_months(0, window);
    assert_eq!(notifications.get(), at_limit);
    assert_eq!(
        calendar.read_with(window, |state, _| state.number_of_months()),
        1
    );
}

#[gpui::test]
fn a_second_draw_reuses_the_calendar_grid_after_paging(cx: &mut TestAppContext) {
    struct Grid {
        state: Entity<CalendarState>,
        day_items: Rc<std::cell::Cell<usize>>,
    }
    impl Render for Grid {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let day_items = self.day_items.clone();
            gpui_base::Calendar::new("grid", &self.state).item(move |item, state, _, _| {
                if state.kind() == gpui_base::CalendarItemKind::Day {
                    day_items.set(day_items.get() + 1);
                }
                item.into_any_element()
            })
        }
    }

    let day_items = Rc::new(std::cell::Cell::new(0));
    let (grid, window) = cx.add_window_view(|window, cx| Grid {
        state: cx.new(|cx| CalendarState::new(window, cx)),
        day_items: day_items.clone(),
    });
    window.update(|window, cx| window.draw(cx).clear(cx));
    let initial = day_items.get();
    assert!(initial > 0);
    window.update(|_, cx| {
        let calendar = grid.read(cx).state.clone();
        calendar.update(cx, |state, cx| {
            assert!(state.handle_key("pagedown", false, Weekday::Sunday, cx));
        });
    });
    window.update(|window, cx| window.draw(cx).clear(cx));
    let paged = day_items.get();
    assert!(
        paged > initial,
        "paging must build the new month's day items"
    );
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        day_items.get(),
        paged,
        "an unchanged draw rebuilt the day grid"
    );
}

#[gpui::test]
fn calendar_reuses_day_ids_and_recomputes_selection(cx: &mut TestAppContext) {
    struct Grid {
        state: Entity<CalendarState>,
        observed: Rc<RefCell<Option<(gpui::SharedString, bool)>>>,
    }
    impl Render for Grid {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let observed = self.observed.clone();
            *observed.borrow_mut() = None;
            gpui_base::Calendar::new("identity-grid", &self.state).item(
                move |mut item, state, _, _| {
                    if let Some(gpui::ElementId::Name(id)) = &item.interactivity().element_id
                        && id.starts_with("calendar-+10000-01-15-0-")
                    {
                        *observed.borrow_mut() = Some((id.clone(), state.is_active()));
                    }
                    item.into_any_element()
                },
            )
        }
    }
    let observed = Rc::new(RefCell::new(None));
    let (grid, window) = cx.add_window_view(|window, cx| Grid {
        state: cx.new(|cx| {
            let mut state = CalendarState::new(window, cx);
            state.enable_wide_dates();
            state
        }),
        observed: observed.clone(),
    });
    let show = |month, day, window: &mut VisualTestContext| {
        window.update(|_, cx| {
            let calendar = grid.read(cx).state.clone();
            calendar.update(cx, |state, cx| {
                state.set_wide_date(
                    chrono::NaiveDate::from_ymd_opt(10000, month, day).unwrap(),
                    cx,
                );
            });
        });
        window.update(|window, cx| window.draw(cx).clear(cx));
        observed.borrow().clone()
    };
    let (january, active) = show(1, 15, window).unwrap();
    assert!(active);
    let (same_month, active) = show(1, 16, window).unwrap();
    assert!(!active, "selection must follow the new date");
    // This extended-year ID exceeds the inline capacity of GPUI's SharedString.
    // Retaining both handles makes a fresh formatting allocation distinguishable.
    assert_eq!(
        january.as_ptr(),
        same_month.as_ptr(),
        "unchanged day ID was rebuilt"
    );
    assert!(show(2, 15, window).is_none());
    let (returned, active) = show(1, 15, window).unwrap();
    assert!(active);
    assert_eq!(
        january.as_ptr(),
        returned.as_ptr(),
        "adjacent month was rebuilt"
    );
    assert!(show(3, 15, window).is_none());
    assert!(show(4, 15, window).is_none());
    let (evicted, _) = show(1, 15, window).unwrap();
    assert_eq!(january, evicted);
    assert_ne!(january.as_ptr(), evicted.as_ptr(), "old grid was retained");
}

#[test]
fn calendar_catalog_has_french_and_arabic_months_and_weekdays() {
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    for (locale, weekdays, expected_months) in [
        (
            "fr",
            ["di", "lu", "ma", "me", "je", "ve", "sa"],
            [
                "janvier",
                "février",
                "mars",
                "avril",
                "mai",
                "juin",
                "juillet",
                "août",
                "septembre",
                "octobre",
                "novembre",
                "décembre",
            ],
        ),
        (
            "ar",
            ["ح", "ن", "ث", "ر", "خ", "ج", "س"],
            [
                "يناير",
                "فبراير",
                "مارس",
                "أبريل",
                "مايو",
                "يونيو",
                "يوليو",
                "أغسطس",
                "سبتمبر",
                "أكتوبر",
                "نوفمبر",
                "ديسمبر",
            ],
        ),
    ] {
        let keys = (0..7)
            .map(|weekday| format!("Calendar.week.{weekday}"))
            .chain(months.map(|month| format!("Calendar.month.{month}")));
        for (key, expected) in keys.zip(weekdays.into_iter().chain(expected_months)) {
            assert_eq!(
                gpui_component::_rust_i18n_try_translate(locale, &key).as_deref(),
                Some(expected),
                "{locale} {key}"
            );
        }
    }
}

#[test]
fn unrelated_calendar_patch_keys_keep_their_own_labels() {
    let keys = [
        ("DatePicker.placeholder", "Select date"),
        ("DatePicker.time", "Time"),
        ("Select.placeholder", "Please select"),
        ("ComboBox.search_placeholder", "Search..."),
        ("ComboBox.empty", "No results"),
    ];
    for (key, english) in keys {
        assert_eq!(
            gpui_component::_rust_i18n_try_translate("en", key).as_deref(),
            Some(english),
            "{key}"
        );
    }
    for locale in ["fr", "ar"] {
        let december = gpui_component::_rust_i18n_try_translate(locale, "Calendar.month.December")
            .expect("December must be translated");
        for (key, _) in keys {
            assert_ne!(
                gpui_component::_rust_i18n_try_translate(locale, key).as_deref(),
                Some(december.as_ref()),
                "{locale} {key}"
            );
        }
    }
}
