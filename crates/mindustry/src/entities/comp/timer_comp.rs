//! Mirrors `mindustry.entities.comp.TimerComp`; generated interface `Timerc`.

use arc::util::Interval;

/// Timer interface (generated `Timerc`).
pub trait Timerc {
    fn timer_interval(&mut self) -> &mut Interval;

    fn timer(&mut self, index: usize, time: f32) -> bool {
        if time.is_infinite() {
            return false;
        }
        self.timer_interval().get_at(index, time)
    }
}

/// The fields owned by `TimerComp`.
#[derive(Debug)]
pub struct TimerComp {
    pub timer: Interval,
}

impl TimerComp {
    pub fn new() -> Self {
        TimerComp { timer: Interval::with_capacity(6) }
    }
}

impl Default for TimerComp {
    fn default() -> Self {
        TimerComp::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct DemoTimer(TimerComp);

    impl Timerc for DemoTimer {
        fn timer_interval(&mut self) -> &mut Interval {
            &mut self.0.timer
        }
    }

    #[test]
    fn infinite_never_fires() {
        let mut d = DemoTimer(TimerComp::new());
        assert!(!d.timer(0, f32::INFINITY));
    }

    #[test]
    fn timer_gates() {
        let mut d = DemoTimer(TimerComp::new());
        // time - 0 >= 0 -> first call passes
        assert!(d.timer(0, 0.0));
        // immediately after, needs 1s
        assert!(!d.timer(0, 1.0));
    }
}
