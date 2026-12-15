//! Advance the production admission state from a deterministic Lab refresh clock.
use super::Surface;
use crate::WindowId;
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

struct BudgetClock {
    window: WindowId,
    now: Instant,
    period: Duration,
    surface: Surface,
}

thread_local! {
    static CLOCK: RefCell<Option<BudgetClock>> = const { RefCell::new(None) };
}

pub(crate) fn start(window: WindowId, period: Duration) {
    assert!(!period.is_zero(), "virtual refresh period must be positive");
    let now = Instant::now();
    CLOCK.with_borrow_mut(|clock| {
        *clock = Some(BudgetClock {
            window,
            now,
            period,
            surface: Surface {
                phase: crate::fast_refresh_slot_requested().then_some(now),
                ..Default::default()
            },
        });
    });
}

pub(super) fn allow_build(window: WindowId) -> Option<bool> {
    CLOCK.with_borrow_mut(|clock| {
        let clock = clock.as_mut().filter(|clock| clock.window == window)?;
        Some(clock.surface.before_build(clock.now, clock.period))
    })
}

pub(crate) fn tick(window: WindowId) {
    CLOCK.with_borrow_mut(|clock| {
        let clock = clock.as_mut().expect("budget clock initialized");
        assert_eq!(clock.window, window);
        clock.now += clock.period;
    });
}
