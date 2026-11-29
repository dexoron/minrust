//! Mirrors `arc.util.Interval`.

use crate::util::time::Time;

/// A set of named timer slots.
#[derive(Clone, Debug)]
pub struct Interval {
    times: Vec<f32>,
}

impl Interval {
    pub fn with_capacity(capacity: usize) -> Self {
        Interval { times: vec![0.0; capacity] }
    }

    pub fn new() -> Self {
        Interval::with_capacity(1)
    }

    pub fn get(&mut self, time: f32) -> bool {
        self.get_at(0, time)
    }

    pub fn get_at(&mut self, id: usize, time: f32) -> bool {
        if id >= self.times.len() {
            panic!("Out of bounds! Max timer size is {}!", self.times.len());
        }
        let got = self.check(id, time);
        if got {
            self.times[id] = Time::time();
        }
        got
    }

    pub fn check(&self, id: usize, time: f32) -> bool {
        Time::time() - self.times[id] >= time || Time::time() < self.times[id]
    }

    pub fn reset(&mut self, id: usize, time: f32) {
        self.times[id] = Time::time() - time;
    }

    pub fn clear(&mut self) {
        for t in &mut self.times {
            *t = 0.0;
        }
    }

    pub fn get_time(&self, id: usize) -> f32 {
        Time::time() - self.times[id]
    }

    pub fn times(&self) -> &[f32] {
        &self.times
    }
}

impl Default for Interval {
    fn default() -> Self {
        Interval::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_gates_repeat() {
        Time::set_internal_time(0.0);
        let mut i = Interval::with_capacity(2);
        // first call passes (time 0 - 0 >= 5 is false, but 0 < 0 false -> check
        // returns false). set the clock so it passes.
        Time::set_internal_time(10.0);
        assert!(i.get_at(0, 5.0));
        // immediately after, should not pass again
        assert!(!i.get_at(0, 5.0));
        Time::set_internal_time(16.0);
        assert!(i.get_at(0, 5.0));
        assert_eq!(i.times().len(), 2);
    }
}
