//! Mirrors `arc.util.io.Writes` — a wrapper for `DataOutput` with concise names.
//!
//! Java writes through `java.io.DataOutputStream`, which is **big-endian**; this
//! port keeps that byte order so saves stay comparable with upstream.
//!
//! `writeUTF` is reimplemented as a 2-byte length prefix plus UTF-8 (Java uses
//! *modified* UTF-8; the difference only shows up for `\0` and lone surrogates,
//! neither of which appear in Mindustry save data).

/// Buffered writer with Java `DataOutput` semantics.
#[derive(Debug, Default)]
pub struct Writes {
    buf: Vec<u8>,
}

impl Writes {
    pub fn new() -> Self {
        Writes::default()
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Writes { buf: Vec::with_capacity(capacity) }
    }

    /// Wraps an existing buffer (appends to it).
    pub fn from_vec(buf: Vec<u8>) -> Self {
        Writes { buf }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.buf
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    /// write long
    pub fn l(&mut self, value: i64) {
        self.buf.extend_from_slice(&value.to_be_bytes());
    }

    /// write int
    pub fn i(&mut self, value: i32) {
        self.buf.extend_from_slice(&value.to_be_bytes());
    }

    /// write byte (`DataOutput.writeByte` writes the low 8 bits)
    pub fn b(&mut self, value: i32) {
        self.buf.push(value as u8);
    }

    /// write raw bytes
    pub fn bytes_slice(&mut self, array: &[u8]) {
        self.buf.extend_from_slice(array);
    }

    /// write raw bytes with an offset
    pub fn bytes_slice_at(&mut self, array: &[u8], offset: usize, length: usize) {
        self.buf.extend_from_slice(&array[offset..offset + length]);
    }

    /// write boolean (a single 0/1 byte, like `DataOutput.writeBoolean`)
    pub fn bool(&mut self, value: bool) {
        self.b(true_value(value));
    }

    /// write short (low 16 bits, as `DataOutput.writeShort`)
    pub fn s(&mut self, value: i32) {
        self.buf.extend_from_slice(&(value as i16).to_be_bytes());
    }

    /// write float
    pub fn f(&mut self, value: f32) {
        self.buf.extend_from_slice(&value.to_be_bytes());
    }

    /// write double
    pub fn d(&mut self, value: f64) {
        self.buf.extend_from_slice(&value.to_be_bytes());
    }

    /// Writes a string as a 2-byte length followed by UTF-8 bytes
    /// (`DataOutput.writeUTF`).
    pub fn str(&mut self, value: &str) {
        let bytes = value.as_bytes();
        debug_assert!(bytes.len() <= u16::MAX as usize, "string too long for writeUTF");
        self.s(bytes.len() as i32);
        self.buf.extend_from_slice(bytes);
    }

    /// Writes an `Option<&str>` the way upstream writes nullable strings
    /// (a presence byte, then the string).
    pub fn opt_str(&mut self, value: Option<&str>) {
        match value {
            Some(v) => {
                self.b(1);
                self.str(v);
            }
            None => self.b(0),
        }
    }
}

fn true_value(value: bool) -> i32 {
    if value {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primitives_are_big_endian() {
        let mut w = Writes::new();
        w.i(0x0102_0304);
        assert_eq!(w.bytes(), &[1, 2, 3, 4]);

        let mut w = Writes::new();
        w.s(0x0102);
        assert_eq!(w.bytes(), &[1, 2]);

        let mut w = Writes::new();
        w.l(0x0102_0304_0506_0708);
        assert_eq!(w.bytes(), &[1, 2, 3, 4, 5, 6, 7, 8]);

        let mut w = Writes::new();
        w.b(0x1ff); // truncated to a byte
        assert_eq!(w.bytes(), &[0xff]);
    }

    #[test]
    fn bools_and_strings() {
        let mut w = Writes::new();
        w.bool(true);
        w.bool(false);
        w.str("hi");
        w.str("");
        assert_eq!(w.bytes(), &[1, 0, 0, 2, b'h', b'i', 0, 0]);
    }

    #[test]
    fn floats_and_doubles() {
        let mut w = Writes::new();
        w.f(1.0);
        assert_eq!(w.bytes(), &1.0f32.to_be_bytes());
        let mut w = Writes::new();
        w.d(1.0);
        assert_eq!(w.bytes(), &1.0f64.to_be_bytes());
    }
}
