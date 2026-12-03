//! Virtual refresh cadence used only by the single-window Lab work-count tests.
use crate::WindowId;
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

struct BudgetClock {
    window: WindowId,
    now: Instant,
    period: Duration,
    phase: Option<Instant>,
    last_build: Option<Instant>,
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
            phase: crate::fast_refresh_slot_requested().then_some(now),
            last_build: None,
        });
    });
}

pub(crate) fn allow_build(window: WindowId) -> bool {
    CLOCK.with_borrow_mut(|clock| {
        let Some(clock) = clock.as_mut().filter(|clock| clock.window == window) else {
            return true;
        };
        if let Some(last) = clock.last_build
            && clock
                .next_edge(last, clock.period)
                .is_some_and(|due| due > clock.now)
        {
            return false;
        }
        clock.last_build = Some(clock.now);
        true
    })
}

impl BudgetClock {
    // The observed timestamp and the admission timestamp share a monotonic clock.
    // Euclidean division also handles a Metal callback predicting a future edge.
    fn next_edge(&self, last: Instant, period: Duration) -> Option<Instant> {
        let Some(anchor) = self.phase else {
            return last.checked_add(period);
        };
        if period.is_zero() {
            return None;
        }
        let delta = if last >= anchor {
            last.duration_since(anchor).as_nanos() as i128
        } else {
            -(anchor.duration_since(last).as_nanos() as i128)
        };
        let nanos = period.as_nanos() as i128;
        let remaining = (nanos - delta.rem_euclid(nanos)).try_into().ok()?;
        last.checked_add(Duration::from_nanos(remaining))
    }
}

pub(crate) fn tick(window: WindowId) {
    CLOCK.with_borrow_mut(|clock| {
        let clock = clock.as_mut().expect("budget clock initialized");
        assert_eq!(clock.window, window);
        clock.now += clock.period;
    });
}
