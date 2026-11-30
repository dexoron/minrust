//! Mirrors `arc.math.WindowedMean`.

/// Keeps the mean of the last `window_size` samples.
#[derive(Clone, Debug)]
pub struct WindowedMean {
    values: Vec<f32>,
    added_values: usize,
    last_value: usize,
    mean: f32,
    dirty: bool,
}

impl WindowedMean {
    pub fn new(window_size: usize) -> Self {
        WindowedMean {
            values: vec![0.0; window_size],
            added_values: 0,
            last_value: 0,
            mean: 0.0,
            dirty: true,
        }
    }

    pub fn reset(&mut self) {
        self.added_values = 0;
        self.last_value = 0;
        self.mean = 0.0;
    }

    pub fn get(&self, index: usize) -> f32 {
        let len = self.values.len();
        self.values[(index + self.last_value) % len]
    }

    /// Whether the value returned will be meaningful.
    pub fn has_enough_data(&self) -> bool {
        self.added_values >= self.values.len()
    }

    pub fn clear(&mut self) {
        self.added_values = 0;
        self.last_value = 0;
        for v in &mut self.values {
            *v = 0.0;
        }
        self.dirty = true;
    }

    pub fn fill(&mut self, value: f32) {
        self.dirty = true;
        for v in &mut self.values {
            *v = value;
        }
        self.added_values = self.values.len();
    }

    /// Adds a sample, replacing the oldest one when the window is full.
    pub fn add(&mut self, value: f32) {
        if self.added_values < self.values.len() {
            self.added_values += 1;
        }
        self.values[self.last_value] = value;
        self.last_value += 1;
        if self.last_value > self.values.len() - 1 {
            self.last_value = 0;
        }
        self.dirty = true;
    }

    /// The mean of all samples; only meaningful once the window is full.
    pub fn mean(&mut self) -> f32 {
        if self.has_enough_data() {
            if self.dirty {
                let mut mean = 0.0;
                for &v in &self.values {
                    mean += v;
                }
                self.mean = mean / self.values.len() as f32;
                self.dirty = false;
            }
            self.mean
        } else {
            0.0
        }
    }

    /// Raw mean; can be used before the window has enough data.
    pub fn raw_mean(&mut self) -> f32 {
        if self.has_enough_data() {
            self.mean()
        } else if self.added_values == 0 {
            0.0
        } else {
            let mut sum = 0.0;
            for i in 0..self.last_value {
                sum += self.values[i];
            }
            sum / self.added_values as f32
        }
    }

    pub fn oldest(&self) -> f32 {
        if self.added_values < self.values.len() {
            self.values[0]
        } else {
            self.values[self.last_value]
        }
    }

    pub fn latest(&self) -> f32 {
        let index = if self.last_value == 0 { self.values.len() - 1 } else { self.last_value - 1 };
        self.values[index]
    }

    pub fn standard_deviation(&mut self) -> f32 {
        if !self.has_enough_data() {
            return 0.0;
        }
        let mean = self.mean();
        let mut sum = 0.0;
        for &v in &self.values {
            sum += (v - mean) * (v - mean);
        }
        (sum / self.values.len() as f32).sqrt()
    }

    pub fn lowest(&self) -> f32 {
        self.values.iter().copied().fold(f32::MAX, f32::min)
    }

    pub fn highest(&self) -> f32 {
        self.values.iter().copied().fold(f32::MIN_POSITIVE, f32::max)
    }

    pub fn count(&self) -> usize {
        self.added_values
    }

    pub fn window_size(&self) -> usize {
        self.values.len()
    }

    /// All values currently in the window, oldest to latest.
    pub fn window_values(&self) -> Vec<f32> {
        let mut window = Vec::with_capacity(self.added_values);
        if self.has_enough_data() {
            for i in 0..self.added_values {
                window.push(self.values[(i + self.last_value) % self.values.len()]);
            }
        } else {
            window.extend_from_slice(&self.values[..self.added_values]);
        }
        window
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_needs_full_window() {
        let mut w = WindowedMean::new(4);
        for v in [1.0, 2.0, 3.0] {
            w.add(v);
        }
        assert!(!w.has_enough_data());
        assert_eq!(w.mean(), 0.0);
        assert_eq!(w.raw_mean(), 2.0);
        w.add(4.0);
        assert!(w.has_enough_data());
        assert_eq!(w.mean(), 2.5);
        w.add(5.0); // replaces 1.0
        assert_eq!(w.mean(), 3.5);
        assert_eq!(w.latest(), 5.0);
        assert_eq!(w.count(), 4);
    }
}
