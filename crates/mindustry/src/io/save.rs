//! Minimal, versioned headless save container.

use arc::util::io::{Reads, Writes};

pub const SAVE_MAGIC: i32 = 0x4D4E5356; // "MNSV"

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveVersion(pub i32);

impl SaveVersion {
    pub const CURRENT: Self = Self(1);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveData {
    pub version: SaveVersion,
    pub payload: Vec<u8>,
}

pub struct SaveIO;

impl SaveIO {
    pub fn write(data: &SaveData) -> Vec<u8> {
        let mut out = Writes::with_capacity(12 + data.payload.len());
        out.i(SAVE_MAGIC);
        out.i(data.version.0);
        out.i(data.payload.len() as i32);
        out.bytes_slice(&data.payload);
        out.into_bytes()
    }

    pub fn read(bytes: &[u8]) -> SaveData {
        let mut input = Reads::new(bytes);
        let magic = input.i();
        if magic != SAVE_MAGIC {
            panic!("Invalid save magic: {magic:#x}");
        }
        let version = SaveVersion(input.i());
        let length = input.i();
        if length < 0 || length as usize > input.remaining() {
            panic!("Invalid save payload length: {length}");
        }
        let payload = input.bytes(length as usize);
        if !input.is_empty() {
            panic!("Trailing bytes after save payload");
        }
        SaveData { version, payload }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_roundtrip_preserves_version_and_payload() {
        let data = SaveData {
            version: SaveVersion::CURRENT,
            payload: vec![1, 2, 255],
        };
        assert_eq!(SaveIO::read(&SaveIO::write(&data)), data);
    }

    #[test]
    #[should_panic(expected = "Invalid save magic")]
    fn invalid_magic_is_rejected() {
        SaveIO::read(&[0, 0, 0, 0]);
    }
}
