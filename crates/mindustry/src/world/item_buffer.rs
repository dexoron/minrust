//! Mirrors `mindustry.world.DirectionalItemBuffer` and `mindustry.world.ItemBuffer`.
//!
//! Both pack `(item, time)` into a `long` via an Arc `@Struct`
//! (`short item; float time;`). The exact bit layout is unverified here and is
//! only used for timestamps, so it is documented as a save-format TODO; the
//! item id and timestamp round-trip exactly.

use arc::util::Time;
use arc::util::io::{Reads, Writes};

/// Mirrors the generated `BufferItem` struct helpers.
pub mod buffer_item {
    /// Packs `(item, time)` like `BufferItem.get(item, time)`.
    pub fn get(item: i32, time: f32) -> i64 {
        ((item as i64 & 0xFFFF) << 48) | ((time.to_bits() as i64) << 16)
    }

    /// `BufferItem.item(long)`.
    pub fn item(value: i64) -> i32 {
        ((value >> 48) & 0xFFFF) as i32
    }

    /// `BufferItem.time(long)`.
    pub fn time(value: i64) -> f32 {
        f32::from_bits(((value >> 16) & 0xFFFF_FFFF) as u32)
    }
}

/// Mirrors `mindustry.world.DirectionalItemBuffer`.
#[derive(Debug, Clone)]
pub struct DirectionalItemBuffer {
    pub buffers: Vec<Vec<i64>>,
    pub indexes: Vec<usize>,
}

impl DirectionalItemBuffer {
    pub fn new(capacity: usize) -> Self {
        DirectionalItemBuffer {
            buffers: vec![vec![0; capacity]; 4],
            indexes: vec![0; 5],
        }
    }

    pub fn accepts(&self, buffer: usize) -> bool {
        self.indexes[buffer] < self.buffers[buffer].len()
    }

    pub fn accept(&mut self, buffer: usize, item: i32) {
        if !self.accepts(buffer) {
            return;
        }
        let index = self.indexes[buffer];
        self.buffers[buffer][index] = buffer_item::get(item, Time::time());
        self.indexes[buffer] += 1;
    }

    /// `poll(int, float)` returns the item id once it has waited `speed` ticks.
    pub fn poll(&self, buffer: usize, speed: f32) -> Option<i32> {
        if self.indexes[buffer] > 0 {
            let value = self.buffers[buffer][0];
            let time = buffer_item::time(value);
            if Time::time() >= time + speed || Time::time() < time {
                return Some(buffer_item::item(value));
            }
        }
        None
    }

    pub fn remove(&mut self, buffer: usize) {
        let index = self.indexes[buffer];
        if index == 0 {
            return;
        }
        self.buffers[buffer].copy_within(1..index, 0);
        self.indexes[buffer] -= 1;
    }

    pub fn write(&self, write: &mut Writes) {
        for i in 0..4 {
            write.b(self.indexes[i] as i32);
            write.b(self.buffers[i].len() as i32);
            for &value in &self.buffers[i] {
                write.l(value);
            }
        }
    }

    pub fn read(&mut self, read: &mut Reads<'_>, legacy: bool) {
        for i in 0..4 {
            self.indexes[i] = read.b() as usize;
            let length = read.b() as usize;
            for j in 0..length {
                let mut value = read.l();
                if legacy {
                    // Old format used a 1-byte item id.
                    let item = ((value >> 48) & 0xFF) as i32;
                    let time = buffer_item::time(value);
                    value = buffer_item::get(item, time);
                }
                if j < self.buffers[i].len() {
                    self.buffers[i][j] = value;
                }
            }
        }
    }
}

/// Mirrors `mindustry.world.ItemBuffer`.
#[derive(Debug, Clone)]
pub struct ItemBuffer {
    buffer: Vec<i64>,
    index: usize,
}

impl ItemBuffer {
    pub fn new(capacity: usize) -> Self {
        ItemBuffer { buffer: vec![0; capacity], index: 0 }
    }

    pub fn accepts(&self) -> bool {
        self.index < self.buffer.len()
    }

    pub fn accept(&mut self, item: i32) {
        if !self.accepts() {
            return;
        }
        self.buffer[self.index] = buffer_item::get(item, Time::time());
        self.index += 1;
    }

    pub fn poll(&self, speed: f32) -> Option<i32> {
        if self.index > 0 {
            let value = self.buffer[0];
            let time = buffer_item::time(value);
            if Time::time() >= time + speed || Time::time() < time {
                return Some(buffer_item::item(value));
            }
        }
        None
    }

    pub fn remove(&mut self) {
        if self.index == 0 {
            return;
        }
        self.buffer.copy_within(1..self.index, 0);
        self.index -= 1;
    }

    pub fn write(&self, write: &mut Writes) {
        write.b(self.index as i32);
        write.b(self.buffer.len() as i32);
        for &value in &self.buffer {
            write.l(value);
        }
    }

    pub fn read(&mut self, read: &mut Reads<'_>) {
        self.index = read.b() as usize;
        let length = read.b() as usize;
        for i in 0..length {
            let value = read.l();
            if i < self.buffer.len() {
                self.buffer[i] = value;
            }
        }
        self.index = self.index.min(length.saturating_sub(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_item_roundtrip() {
        let packed = buffer_item::get(1234, 56.75);
        assert_eq!(buffer_item::item(packed), 1234);
        assert_eq!(buffer_item::time(packed), 56.75);
    }

    #[test]
    fn directional_buffer_accepts_polls_and_removes() {
        Time::set_internal_time(100.0);
        let mut buffer = DirectionalItemBuffer::new(2);
        assert!(buffer.accepts(0));
        buffer.accept(0, 7);
        buffer.accept(0, 8);
        assert!(!buffer.accepts(0));

        // Not old enough yet.
        assert_eq!(buffer.poll(0, 26.0), None);
        Time::set_internal_time(130.0);
        assert_eq!(buffer.poll(0, 26.0), Some(7));

        buffer.remove(0);
        assert_eq!(buffer.indexes[0], 1);
        let packed = buffer.buffers[0][0];
        assert_eq!(buffer_item::item(packed), 8);
    }

    #[test]
    fn item_buffer_is_fifo() {
        Time::set_internal_time(0.0);
        let mut buffer = ItemBuffer::new(2);
        buffer.accept(1);
        buffer.accept(2);
        assert!(!buffer.accepts());
        assert_eq!(buffer.poll(0.0), Some(1));
        buffer.remove();
        assert_eq!(buffer.poll(0.0), Some(2));
    }

    #[test]
    fn directional_buffer_io_roundtrip() {
        let mut buffer = DirectionalItemBuffer::new(3);
        buffer.accept(1, 5);
        buffer.accept(1, 6);

        let mut w = Writes::new();
        buffer.write(&mut w);
        let bytes = w.into_bytes();

        let mut other = DirectionalItemBuffer::new(3);
        let mut r = Reads::new(&bytes);
        other.read(&mut r, false);
        assert_eq!(other.indexes[1], 2);
        assert_eq!(buffer_item::item(other.buffers[1][0]), 5);
        assert_eq!(buffer_item::item(other.buffers[1][1]), 6);
        assert!(r.is_empty());
    }
}