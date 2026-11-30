//! Mirrors `arc.util.io.Reads` — a wrapper for `DataInput` with concise names.
//!
//! Reads are big-endian, matching `java.io.DataInputStream`. Unlike Java, a
//! truncated input **panics** with [`ArcRuntimeException`] instead of throwing,
//! which is the same observable outcome (Java rethrows as `RuntimeException`).

use crate::util::ArcRuntimeException;

/// Buffered reader with Java `DataInput` semantics.
#[derive(Debug, Clone)]
pub struct Reads<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reads<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Reads { buf, pos: 0 }
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.pos)
    }

    pub fn is_empty(&self) -> bool {
        self.remaining() == 0
    }

    fn take(&mut self, n: usize) -> &'a [u8] {
        if self.remaining() < n {
            panic!("{}", ArcRuntimeException::new("Unexpected end of input"));
        }
        let slice = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        slice
    }

    /// `checkEOF()`: `-1` if EOF, otherwise the next byte (consumed).
    pub fn check_eof(&mut self) -> i32 {
        if self.is_empty() {
            -1
        } else {
            let b = self.buf[self.pos];
            self.pos += 1;
            b as i32
        }
    }

    /// read long
    pub fn l(&mut self) -> i64 {
        let b = self.take(8);
        i64::from_be_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
    }

    /// read int
    pub fn i(&mut self) -> i32 {
        let b = self.take(4);
        i32::from_be_bytes([b[0], b[1], b[2], b[3]])
    }

    /// read short
    pub fn s(&mut self) -> i16 {
        let b = self.take(2);
        i16::from_be_bytes([b[0], b[1]])
    }

    /// read unsigned short
    pub fn us(&mut self) -> i32 {
        self.s() as u16 as i32
    }

    /// read byte
    pub fn b(&mut self) -> i8 {
        self.take(1)[0] as i8
    }

    /// allocate & read a byte array
    pub fn bytes(&mut self, length: usize) -> Vec<u8> {
        self.take(length).to_vec()
    }

    /// read into an existing byte array
    pub fn bytes_into(&mut self, array: &mut [u8]) {
        let src = self.take(array.len());
        array.copy_from_slice(src);
    }

    /// read unsigned byte
    pub fn ub(&mut self) -> i32 {
        self.take(1)[0] as i32
    }

    /// read boolean (`DataInput.readBoolean`: non-zero is true)
    pub fn bool(&mut self) -> bool {
        self.ub() != 0
    }

    /// read float
    pub fn f(&mut self) -> f32 {
        let b = self.take(4);
        f32::from_be_bytes([b[0], b[1], b[2], b[3]])
    }

    /// read double
    pub fn d(&mut self) -> f64 {
        let b = self.take(8);
        f64::from_be_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
    }

    /// read string (2-byte length + UTF-8).
    pub fn str(&mut self) -> String {
        self.str_limited(0)
    }

    /// read string with an optional max byte length (Java `str(int maxLen)`).
    pub fn str_limited(&mut self, max_len: usize) -> String {
        let utflen = self.us() as usize;
        if max_len > 0 && utflen > max_len {
            panic!("String too long: {}", max_len);
        }
        let bytes = self.take(utflen);
        String::from_utf8_lossy(bytes).into_owned()
    }

    /// Reads an `Option<String>` written by
    /// [`Writes::opt_str`](super::Writes::opt_str).
    pub fn opt_str(&mut self) -> Option<String> {
        if self.bool() {
            Some(self.str())
        } else {
            None
        }
    }

    /// skip bytes
    pub fn skip(&mut self, amount: usize) {
        let amount = amount.min(self.remaining());
        self.pos += amount;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::io::Writes;

    #[test]
    fn roundtrip_primitives() {
        let mut w = Writes::new();
        w.l(1234567890123);
        w.i(-42);
        w.s(1234);
        w.b(200);
        w.bool(true);
        w.bool(false);
        w.f(3.5);
        w.d(-2.25);
        w.str("hello");
        let bytes = w.into_bytes();

        let mut r = Reads::new(&bytes);
        assert_eq!(r.l(), 1234567890123);
        assert_eq!(r.i(), -42);
        assert_eq!(r.s(), 1234);
        assert_eq!(r.ub(), 200);
        assert!(r.bool());
        assert!(!r.bool());
        assert_eq!(r.f(), 3.5);
        assert_eq!(r.d(), -2.25);
        assert_eq!(r.str(), "hello");
        assert!(r.is_empty());
        assert_eq!(r.check_eof(), -1);
    }

    #[test]
    fn optional_strings_and_skip() {
        let mut w = Writes::new();
        w.opt_str(Some("a"));
        w.opt_str(None);
        w.i(7);
        let bytes = w.into_bytes();

        let mut r = Reads::new(&bytes);
        assert_eq!(r.opt_str(), Some("a".to_string()));
        assert_eq!(r.opt_str(), None);
        assert_eq!(r.remaining(), 4);
        assert_eq!(r.i(), 7);

        // `skip` clamps at EOF, like reading past the end does not.
        let mut r = Reads::new(&bytes);
        r.skip(1000);
        assert!(r.is_empty());
    }

    #[test]
    #[should_panic(expected = "Unexpected end of input")]
    fn truncated_input_panics() {
        let bytes = [0u8, 1];
        let mut r = Reads::new(&bytes);
        r.i();
    }
}
