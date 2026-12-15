// RustUI G5-1: restore detached frame sources for asynchronous invalidation.
use gpui::{ForegroundExecutor, WindowId};
use gpui_apple::display_link::DisplayLinkFrames;
use std::{
    cell::Cell,
    rc::{Rc, Weak},
};

#[derive(Default)]
struct RestoreWake(Cell<bool>);
impl RestoreWake {
    fn queue(&self) -> bool {
        !self.0.replace(true)
    }
    fn finished(&self) {
        self.0.set(false);
    }
}

pub(crate) fn frame_waker(
    window: WindowId,
    view: Option<Weak<DisplayLinkFrames>>,
    executor: ForegroundExecutor,
    restore_cv: impl Fn() + 'static,
) -> Rc<dyn Fn()> {
    let pending = Rc::new(RestoreWake::default());
    let restore_cv = Rc::new(restore_cv);
    Rc::new(move || {
        if gpui::fast_immediate_demand(window) {
            return;
        }
        if let Some(view) = &view {
            if let Some(view) = view.upgrade() {
                view.wake();
            }
        } else if gpui::fast_immediate_enabled() && pending.queue() {
            // Invalidation can hold the native window lock; restore CV on the foreground executor.
            let (pending, restore_cv) = (pending.clone(), restore_cv.clone());
            executor
                .spawn(async move {
                    restore_cv();
                    pending.finished();
                })
                .detach();
        }
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detached_wakes_coalesce_and_can_be_queued_again() {
        let pending = RestoreWake::default();
        assert!(pending.queue());
        for _ in 0..100 {
            assert!(!pending.queue());
        }
        pending.finished();
        assert!(pending.queue());
    }
}
