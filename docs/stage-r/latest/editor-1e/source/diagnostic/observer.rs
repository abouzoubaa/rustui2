#[allow(missing_docs)]
pub mod rp_probe {
    use std::cell::{Cell, RefCell};
    thread_local! {
        static WINDOW: Cell<bool> = const {Cell::new(false)};
        static ACTIVE: Cell<bool> = const {Cell::new(false)};
        static PHASE: Cell<usize> = const {Cell::new(0)};
        static LAST: Cell<u64> = const {Cell::new(0)};
        static ROW: RefCell<Stats> = const {RefCell::new(Stats::empty())};
    }
    unsafe extern "C" {
        fn clock_gettime_nsec_np(clock: u32) -> u64;
    }
    fn now() -> u64 {
        unsafe { clock_gettime_nsec_np(16) }
    }
    struct Stats {
        ns: [u64; 22],
        na: [u64; 22],
        bytes: [u64; 22],
        counts: [usize; 32],
    }
    impl Stats {
        const fn empty() -> Self {
            Self {
                ns: [0; 22],
                na: [0; 22],
                bytes: [0; 22],
                counts: [0; 32],
            }
        }
    }
    pub fn reasons() -> bool {
        static R: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        WINDOW.get() && *R.get_or_init(|| std::env::var_os("RP_REASONS").is_some())
    }
    pub fn window(v: bool) {
        WINDOW.set(v)
    }
    pub fn on() -> bool {
        ACTIVE.get()
    }
    pub fn counter(c: usize, n: usize) {
        if on() {
            ROW.with_borrow_mut(|r| r.counts[c] += n);
        }
    }
    pub fn alloc(size: usize) {
        if on() {
            let k = PHASE.get();
            ROW.with_borrow_mut(|r| {
                r.na[k] += 1;
                r.bytes[k] += size as u64;
            });
        }
    }
    fn change(i: usize) -> usize {
        let t = now();
        let old = PHASE.replace(i);
        let last = LAST.replace(t);
        ROW.with_borrow_mut(|r| r.ns[old] += t - last);
        old
    }
    pub struct Scope(usize);
    pub fn scope(i: usize) -> Scope {
        Scope(if on() { change(i) } else { usize::MAX })
    }
    impl Drop for Scope {
        fn drop(&mut self) {
            if self.0 != usize::MAX {
                change(self.0);
            }
        }
    }
    pub struct Row(Option<(usize, String)>);
    pub fn begin(row: usize, text: impl FnOnce() -> String) -> Row {
        if !WINDOW.get() {
            return Row(None);
        }
        let text = text();
        assert!(!on());
        ROW.with_borrow_mut(|r| *r = Stats::empty());
        PHASE.set(0);
        let start = now();
        LAST.set(start);
        ACTIVE.set(true);
        counter(31, start as usize);
        Row(Some((row, text)))
    }
    impl Drop for Row {
        fn drop(&mut self) {
            if let Some((id, text)) = &self.0 {
                change(0);
                let end = LAST.get();
                ACTIVE.set(false);
                ROW.with_borrow_mut(|s| s.counts[31] = (end as usize) - s.counts[31]);
                ROW.with_borrow(|s| {
                    println!(
                        "ROW {id} {:?} {:?} {:?} {:?} {:?}",
                        s.ns, s.na, s.bytes, s.counts, text
                    )
                });
            }
        }
    }
}
