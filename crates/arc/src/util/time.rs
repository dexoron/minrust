//! Mirrors `arc.util.Time`.
//!
//! The original reads its delta from `Core.graphics`; the headless core uses a
//! settable provider that defaults to a fixed delta of `1.0` (one tick).

use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, Ordering};

/// Mirrors `arc.util.Time`.
pub struct Time;

static DELTA: AtomicU32 = AtomicU32::new(0x3F80_0000); // 1.0f
static TIME: AtomicU32 = AtomicU32::new(0);
static GLOBAL_TIME: AtomicU32 = AtomicU32::new(0);

thread_local! {
    static TIME_RAW: RefCell<f64> = const { RefCell::new(0.0) };
    static GLOBAL_TIME_RAW: RefCell<f64> = const { RefCell::new(0.0) };
    static RUNS: RefCell<Vec<DelayRun>> = const { RefCell::new(Vec::new()) };
    static MARKS: RefCell<Vec<i64>> = const { RefCell::new(Vec::new()) };
    static DELTA_PROVIDER: RefCell<fn() -> f32> = const { RefCell::new(default_delta_provider) };
}

fn default_delta_provider() -> f32 {
    1.0
}

/// Counterpart of `Time.DelayRun`.
pub struct DelayRun {
    pub delay: f32,
    pub finish: Option<Box<dyn FnOnce()>>,
}

impl DelayRun {
    pub fn new() -> Self {
        DelayRun { delay: 0.0, finish: None }
    }
}

impl Default for DelayRun {
    fn default() -> Self {
        DelayRun::new()
    }
}

impl Time {
    /// Conversion factors for ticks to other unit values.
    pub const TO_SECONDS: f32 = 60.0;
    pub const TO_MINUTES: f32 = 60.0 * 60.0;
    pub const TO_HOURS: f32 = 60.0 * 60.0 * 60.0;
    pub const NANOS_PER_MILLI: i64 = 1_000_000;

    /// Global delta value. Do not change directly.
    pub fn delta() -> f32 {
        f32::from_bits(DELTA.load(Ordering::Relaxed))
    }

    /// Global time value.
    pub fn time() -> f32 {
        f32::from_bits(TIME.load(Ordering::Relaxed))
    }

    /// Global (total) time value.
    pub fn global_time() -> f32 {
        f32::from_bits(GLOBAL_TIME.load(Ordering::Relaxed))
    }

    pub fn set_delta(v: f32) {
        DELTA.store(v.to_bits(), Ordering::Relaxed);
    }

    fn set_time(v: f32) {
        TIME.store(v.to_bits(), Ordering::Relaxed);
    }

    fn set_global_time(v: f32) {
        GLOBAL_TIME.store(v.to_bits(), Ordering::Relaxed);
    }

    /// Runs a task with a delay of several ticks.
    pub fn run(delay: f32, r: impl FnOnce() + 'static) {
        RUNS.with(|runs| {
            runs.borrow_mut().push(DelayRun { delay, finish: Some(Box::new(r)) });
        });
    }

    /// Pushes the current system time onto the mark stack.
    pub fn mark() {
        MARKS.with(|m| m.borrow_mut().push(Time::nanos()));
    }

    /// A value of `-1` means `mark()` wasn't called beforehand.
    pub fn elapsed() -> f32 {
        MARKS.with(|m| {
            let mut m = m.borrow_mut();
            match m.pop() {
                None => -1.0,
                Some(t) => Time::time_since_nanos(t) as f32 / 1_000_000.0,
            }
        })
    }

    pub fn update_global() {
        GLOBAL_TIME_RAW.with(|g| {
            let mut g = g.borrow_mut();
            *g += Time::delta() as f64 * 60.0;
            Time::set_global_time(*g as f32);
        });
        let provider = DELTA_PROVIDER.with(|p| *p.borrow());
        Time::set_delta(provider());
    }

    pub fn update() {
        let delta = Time::delta() as f64;
        TIME_RAW.with(|t| {
            let mut t = t.borrow_mut();
            *t += delta;
            if !t.is_finite() {
                *t = 0.0;
            }
            Time::set_time(*t as f32);
        });
        let gt = GLOBAL_TIME_RAW.with(|g| *g.borrow());
        Time::set_global_time(gt as f32);

        RUNS.with(|runs| {
            let mut runs = runs.borrow_mut();
            let mut i = 0;
            while i < runs.len() {
                runs[i].delay -= Time::delta();
                if runs[i].delay <= 0.0 {
                    if let Some(f) = runs[i].finish.take() {
                        f();
                    }
                    runs.remove(i);
                } else {
                    i += 1;
                }
            }
        });
    }

    pub fn internal_time() -> f64 {
        TIME_RAW.with(|t| *t.borrow())
    }

    pub fn set_internal_time(time_internal: f64) {
        TIME_RAW.with(|t| *t.borrow_mut() = time_internal);
        Time::set_time(time_internal as f32);
    }

    pub fn clear() {
        RUNS.with(|r| r.borrow_mut().clear());
    }

    pub fn set_delta_provider(impl_: fn() -> f32) {
        DELTA_PROVIDER.with(|p| *p.borrow_mut() = impl_);
        Time::set_delta(impl_());
    }

    /// The current value of the system timer, in nanoseconds.
    pub fn nanos() -> i64 {
        // System.nanoTime() equivalent.
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as i64)
            .unwrap_or(0)
    }

    /// Milliseconds since the Unix epoch.
    pub fn millis() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
    }

    pub fn nanos_to_millis(nanos: i64) -> i64 {
        nanos / Time::NANOS_PER_MILLI
    }

    pub fn millis_to_nanos(millis: i64) -> i64 {
        millis * Time::NANOS_PER_MILLI
    }

    pub fn time_since_nanos(prev_time: i64) -> i64 {
        Time::nanos() - prev_time
    }

    pub fn time_since_millis(prev_time: i64) -> i64 {
        Time::millis() - prev_time
    }
}
