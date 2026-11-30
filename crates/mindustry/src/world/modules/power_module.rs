//! Mirrors `mindustry.world.modules.PowerModule`.

use arc::util::io::{Reads, Writes};

use super::block_module::BlockModule;

/// A module holding power state, links and the graph reference.
///
/// Java stores a `PowerGraph` object; here the graph lives in the world's graph
/// arena and this module keeps its index (`None` before the building is added
/// to a graph).
#[derive(Clone, Debug)]
pub struct PowerModule {
    /// Supply fraction for unbuffered consumers / buffer fill for buffered ones.
    pub status: f32,
    /// Whether this module has been registered with its graph.
    pub init: bool,
    /// Index into the world's power graph arena.
    pub graph: Option<u32>,
    /// Packed positions of explicitly connected buildings (`IntSeq links`).
    pub links: Vec<i32>,
}

impl PowerModule {
    pub fn new() -> Self {
        PowerModule { status: 0.0, init: false, graph: None, links: Vec::new() }
    }
}

impl Default for PowerModule {
    fn default() -> Self {
        PowerModule::new()
    }
}

impl BlockModule for PowerModule {
    fn write(&self, write: &mut Writes) {
        write.s(self.links.len() as i32);
        for &link in &self.links {
            write.i(link);
        }
        write.f(self.status);
    }

    fn read_current(&mut self, read: &mut Reads<'_>) {
        self.links.clear();
        let amount = read.s() as i32;
        for _ in 0..amount {
            self.links.push(read.i());
        }
        self.status = read.f();
        if !self.status.is_finite() {
            self.status = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_and_read_roundtrip() {
        let mut m = PowerModule::new();
        m.status = 0.75;
        m.links.push(42);
        m.links.push(-7);

        let mut w = Writes::new();
        BlockModule::write(&m, &mut w);
        let bytes = w.into_bytes();
        assert_eq!(bytes.len(), 2 + 2 * 4 + 4);

        let mut m2 = PowerModule::new();
        let mut r = Reads::new(&bytes);
        BlockModule::read(&mut m2, &mut r, false);
        assert_eq!(m2.status, 0.75);
        assert_eq!(m2.links, vec![42, -7]);
        assert!(r.is_empty());
    }

    #[test]
    fn non_finite_status_resets_to_zero() {
        let mut w = Writes::new();
        w.s(0);
        w.f(f32::NAN);
        let bytes = w.into_bytes();
        let mut m = PowerModule::new();
        let mut r = Reads::new(&bytes);
        BlockModule::read(&mut m, &mut r, false);
        assert_eq!(m.status, 0.0);

        let mut w = Writes::new();
        w.s(0);
        w.f(f32::NEG_INFINITY);
        let bytes = w.into_bytes();
        let mut r = Reads::new(&bytes);
        BlockModule::read(&mut m, &mut r, false);
        assert_eq!(m.status, 0.0);
    }
}