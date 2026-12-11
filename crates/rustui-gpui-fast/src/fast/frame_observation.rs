//! Opt-in frame telemetry for the Lab. Ordinary builds compile out the call sites.
use crate::WindowId;
use std::{
    collections::HashMap,
    io::{self, Write},
    sync::{Mutex, OnceLock},
    time::{Instant, SystemTime},
};

const RECORD_LIMIT: usize = 524_288;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Off,
    Frame,
    Buffered,
    // Historical queue without the overflow check, for a bounded Lab comparison.
    BufferedReference,
}

impl Mode {
    fn from_setting(setting: Option<&str>) -> Self {
        match setting {
            Some("1") => Self::Frame,
            Some("buffered") => Self::Buffered,
            Some("buffered-reference") => Self::BufferedReference,
            _ => Self::Off,
        }
    }
}

fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| {
        // The Lab can compare the shared recorder independently of the Metal log.
        let setting = std::env::var("GPUI_FAST_FRAME_RECORDER")
            .or_else(|_| std::env::var("RUSTUI_FRAME_LOG"));
        let mode = Mode::from_setting(setting.ok().as_deref());
        if matches!(mode, Mode::Buffered | Mode::BufferedReference) {
            // GPUI's quit path calls process::exit, which runs C exit handlers.
            unsafe extern "C" {
                fn atexit(callback: extern "C" fn()) -> std::ffi::c_int;
            }
            // SAFETY: the callback has C ABI and lives for the entire process.
            if unsafe { atexit(flush_at_exit) } != 0 {
                eprintln!("Could not register buffered frame log");
                return Mode::Off;
            }
        }
        mode
    })
}

pub(crate) fn start() -> Option<Instant> {
    (mode() != Mode::Off).then(Instant::now)
}

pub(crate) fn phase_start() -> Option<Instant> {
    static PROFILE: OnceLock<bool> = OnceLock::new();
    if *PROFILE.get_or_init(|| {
        std::env::var("GPUI_FAST_FRAME_PHASES")
            .or_else(|_| std::env::var("RUSTUI_FRAME_PROFILE"))
            .as_deref()
            == Ok("1")
    }) {
        start()
    } else {
        None
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
    Setup,
    Build,
    Layout,
    Prepaint,
    Paint,
    Draw,
    Present,
}

impl Phase {
    fn event(self) -> &'static str {
        match self {
            Self::Setup => "setup",
            Self::Build => "build",
            Self::Layout => "layout",
            Self::Prepaint => "prepaint",
            Self::Paint => "paint",
            Self::Draw => "draw",
            Self::Present => "present",
        }
    }
}

struct Record {
    phase: Phase,
    window: WindowId,
    time_ms: f64,
    cpu_ms: f64,
    gap_ms: Option<f64>,
    epoch_ms: f64,
}

impl Record {
    fn write(&self, output: &mut impl Write) -> io::Result<()> {
        let gap = match self.gap_ms {
            Some(gap) => format!("{gap:.6}"),
            None => String::from("null"),
        };
        writeln!(
            output,
            "RUSTUI_FRAME_LOG {{\"event\":\"{}\",\"window\":\"{:?}\",\"time_ms\":{:.6},\"cpu_ms\":{:.6},\"gap_ms\":{},\"epoch_ms\":{:.6}}}",
            self.phase.event(),
            self.window,
            self.time_ms,
            self.cpu_ms,
            gap,
            self.epoch_ms,
        )
    }
}

#[derive(Default)]
struct Records {
    entries: Vec<Record>,
    lost: usize,
    last_present: HashMap<WindowId, Instant>,
}

impl Records {
    fn gap(&mut self, phase: Phase, window: WindowId, end: Instant) -> Option<f64> {
        if phase != Phase::Present {
            return None;
        }
        self.last_present
            .insert(window, end)
            .map(|last| end.duration_since(last).as_secs_f64() * 1000.)
    }

    fn push(&mut self, record: Record, limit: usize) {
        if self.entries.len() < limit {
            self.entries.push(record);
        } else {
            self.lost += 1;
        }
    }

    fn write_and_clear(&mut self, output: &mut impl Write) -> io::Result<()> {
        for record in self.entries.drain(..) {
            record.write(output)?;
        }
        let lost = std::mem::take(&mut self.lost);
        if lost > 0 {
            writeln!(output, "RUSTUI_FRAME_LOG_LOST {lost}")?;
        }
        Ok(())
    }
}

fn records() -> &'static Mutex<Records> {
    static RECORDS: OnceLock<Mutex<Records>> = OnceLock::new();
    RECORDS.get_or_init(Default::default)
}

pub(crate) fn record(window: WindowId, phase: Phase, start: Option<Instant>) {
    let Some(start) = start else { return };
    static ORIGIN: OnceLock<Instant> = OnceLock::new();
    let end = Instant::now();
    let origin = *ORIGIN.get_or_init(|| start);
    let epoch_ms = SystemTime::UNIX_EPOCH
        .elapsed()
        .unwrap_or_default()
        .as_secs_f64()
        * 1000.;
    if let Ok(mut records) = records().lock() {
        let gap_ms = records.gap(phase, window, end);
        let record = Record {
            phase,
            window,
            time_ms: end.duration_since(origin).as_secs_f64() * 1000.,
            cpu_ms: end.duration_since(start).as_secs_f64() * 1000.,
            gap_ms,
            epoch_ms,
        };
        if mode() == Mode::BufferedReference {
            records.entries.push(record);
        } else {
            records.push(record, RECORD_LIMIT);
        }
    }
}

pub(crate) fn after_present() {
    if mode() == Mode::Frame {
        flush();
    }
}

extern "C" fn flush_at_exit() {
    flush();
}

fn flush() {
    if let Ok(mut records) = records().lock() {
        let mut output = io::BufWriter::new(io::stderr().lock());
        let _ = records.write_and_clear(&mut output);
    }
}

pub(crate) fn attribution_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var("GPUI_FAST_FRAME_ATTRIBUTION").as_deref() == Ok("1")
            || std::env::var("RUSTUI_LATENCY_BREAKDOWN").as_deref() == Ok("1")
    })
}

pub(crate) fn list_offsets_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var("GPUI_FAST_LIST_PAINT_OFFSET").as_deref() == Ok("1")
            || std::env::var("RUSTUI_LATENCY_BREAKDOWN").as_deref() == Ok("1")
    })
}

pub(crate) fn config(window: WindowId, kind: &'static str, values: [f64; 4]) {
    let mut stderr = io::stderr().lock();
    let _ = write_config(
        &mut stderr,
        window,
        crate::fast_latency_tick(),
        kind,
        values,
    );
}

fn write_config(
    output: &mut impl Write,
    window: WindowId,
    tick: u64,
    kind: &'static str,
    [a, b, c, d]: [f64; 4],
) -> io::Result<()> {
    writeln!(
        output,
        "RUSTUI_PX4_LOG {{\"event\":\"config\",\"window\":\"{window:?}\",\"mach\":{tick},\"kind\":\"{kind}\",\"values\":[{a},{b},{c},{d}]}}"
    )
}

#[derive(Default)]
struct Causes(HashMap<WindowId, u8>);

impl Causes {
    fn note(&mut self, window: WindowId, cause: u8) {
        *self.0.entry(window).or_default() |= cause;
    }

    fn take(&mut self, window: WindowId) -> u8 {
        self.0.remove(&window).unwrap_or_default()
    }
}

fn causes() -> &'static Mutex<Causes> {
    static CAUSES: OnceLock<Mutex<Causes>> = OnceLock::new();
    CAUSES.get_or_init(Default::default)
}

pub(crate) fn note_cause(window: WindowId, cause: u8) {
    if attribution_enabled()
        && let Ok(mut causes) = causes().lock()
    {
        causes.note(window, cause);
    }
}

pub(crate) fn drawn(window: WindowId) {
    if attribution_enabled() {
        let mask = causes().lock().map_or(0, |mut causes| causes.take(window));
        config(window, "g53_frame_cause", [f64::from(mask), 0., 0., 0.]);
    }
}

pub(crate) fn close(window: WindowId) {
    if mode() != Mode::Off
        && let Ok(mut records) = records().lock()
    {
        records.last_present.remove(&window);
    }
    if attribution_enabled()
        && let Ok(mut causes) = causes().lock()
    {
        causes.take(window);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_names_match_the_existing_log_readers() {
        let phases = [
            Phase::Setup,
            Phase::Build,
            Phase::Layout,
            Phase::Prepaint,
            Phase::Paint,
        ];
        assert_eq!(
            phases.map(Phase::event),
            ["setup", "build", "layout", "prepaint", "paint"]
        );
    }

    #[test]
    fn draw_and_present_use_the_existing_wire_format_and_per_window_gap() {
        let window = WindowId::from(1_u64);
        let another = WindowId::from(2_u64);
        let mut records = Records::default();
        let start = Instant::now();
        assert_eq!(records.gap(Phase::Present, window, start), None);
        assert_eq!(records.gap(Phase::Draw, window, start), None);
        assert_eq!(records.gap(Phase::Present, another, start), None);
        let gap = records.gap(
            Phase::Present,
            window,
            start + std::time::Duration::from_millis(8),
        );
        assert_eq!(gap, Some(8.));
        let record = Record {
            phase: Phase::Present,
            window,
            time_ms: 9.,
            cpu_ms: 1.,
            gap_ms: gap,
            epoch_ms: 90.,
        };
        let mut bytes = Vec::new();
        record.write(&mut bytes).unwrap();
        assert_eq!(
            String::from_utf8(bytes).unwrap(),
            format!(
                "RUSTUI_FRAME_LOG {{\"event\":\"present\",\"window\":\"{window:?}\",\"time_ms\":9.000000,\"cpu_ms\":1.000000,\"gap_ms\":8.000000,\"epoch_ms\":90.000000}}\n"
            )
        );
    }

    #[test]
    fn recorder_reports_overflow_and_resets_only_the_flushed_records() {
        let window = WindowId::from(1_u64);
        let mut records = Records::default();
        for i in 0..3 {
            records.push(
                Record {
                    phase: Phase::Draw,
                    window,
                    time_ms: f64::from(i),
                    cpu_ms: 0.,
                    gap_ms: None,
                    epoch_ms: 0.,
                },
                1,
            );
        }
        let mut bytes = Vec::new();
        records.write_and_clear(&mut bytes).unwrap();
        let output = String::from_utf8(bytes).unwrap();
        assert_eq!(output.lines().count(), 2);
        assert!(output.contains("\"gap_ms\":null"));
        assert!(output.ends_with("RUSTUI_FRAME_LOG_LOST 2\n"));
        let mut next = Vec::new();
        records.write_and_clear(&mut next).unwrap();
        assert!(next.is_empty());
    }

    #[test]
    fn immediate_cause_combines_per_window_and_is_consumed_by_draw() {
        let window = WindowId::from(1_u64);
        let another = WindowId::from(2_u64);
        let mut causes = Causes::default();
        causes.note(window, 1);
        causes.note(window, 4);
        causes.note(another, 2);
        assert_eq!(causes.take(window), 5);
        assert_eq!(causes.take(window), 0);
        assert_eq!(causes.take(another), 2);
    }

    #[test]
    fn list_offset_config_retains_signed_pixel_coordinates() {
        let window = WindowId::from(1_u64);
        let mut bytes = Vec::new();
        write_config(
            &mut bytes,
            window,
            42,
            "g53_list_paint_offset",
            [2.5, -13., 0., 0.],
        )
        .unwrap();
        let output = String::from_utf8(bytes).unwrap();
        assert!(output.ends_with("\"kind\":\"g53_list_paint_offset\",\"values\":[2.5,-13,0,0]}\n"));
    }

    #[test]
    fn recorder_requires_opt_in_and_selects_one_flush_strategy() {
        assert_eq!(Mode::from_setting(None), Mode::Off);
        assert_eq!(Mode::from_setting(Some("0")), Mode::Off);
        assert_eq!(Mode::from_setting(Some("1")), Mode::Frame);
        assert_eq!(Mode::from_setting(Some("buffered")), Mode::Buffered);
        assert_eq!(
            Mode::from_setting(Some("buffered-reference")),
            Mode::BufferedReference
        );
    }
}
