//! Opt-in display-sync experiment. Fullscreen and transitions always stay synced.
use crate::window::MacWindowState;
use std::sync::OnceLock;

pub(crate) fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var("GPUI_FAST_NO_DISPLAY_SYNC").as_deref() == Ok("1"))
}

fn keep_sync(experiment: bool, fullscreen: bool, transitioning: bool) -> bool {
    !experiment || fullscreen || transitioning
}

pub(crate) fn apply(state: &MacWindowState, fullscreen: bool, transitioning: bool) {
    let experiment = enabled();
    if !experiment {
        return;
    }
    let sync = keep_sync(experiment, fullscreen, transitioning);
    crate::fast::composition::set_display_sync(state, sync);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fullscreen_and_transitions_stay_synced_with_the_experiment_enabled() {
        for fullscreen in [false, true] {
            for transitioning in [false, true] {
                assert!(keep_sync(false, fullscreen, transitioning));
                assert_eq!(
                    keep_sync(true, fullscreen, transitioning),
                    fullscreen || transitioning
                );
            }
        }
    }
}
