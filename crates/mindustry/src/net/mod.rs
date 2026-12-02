//! Headless networking primitives.
//!
//! This module intentionally stops at deterministic packet framing. Transport,
//! sockets and client/server lifecycle remain outside the simulation core.

use arc::util::io::{Reads, Writes};

pub const PACKET_MAGIC: i32 = 0x4D4E4554; // "MNET"
pub const PACKET_VERSION: i32 = 1;
pub const MAX_PACKET_PAYLOAD: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum PacketKind {
    Hello = 1,
    Ping = 2,
    Pong = 3,
    GameData = 4,
    Disconnect = 5,
}

impl PacketKind {
    fn from_id(id: i32) -> Self {
        match id {
            1 => Self::Hello,
            2 => Self::Ping,
            3 => Self::Pong,
            4 => Self::GameData,
            5 => Self::Disconnect,
            _ => panic!("Unknown packet kind: {id}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packet {
    pub kind: PacketKind,
    pub payload: Vec<u8>,
}

pub struct PacketIO;

impl PacketIO {
    /// Encodes one complete packet frame.
    pub fn write(packet: &Packet) -> Vec<u8> {
        if packet.payload.len() > MAX_PACKET_PAYLOAD {
            panic!("Packet payload too large: {}", packet.payload.len());
        }
        let mut output = Writes::with_capacity(16 + packet.payload.len());
        output.i(PACKET_MAGIC);
        output.i(PACKET_VERSION);
        output.i(packet.kind as i32);
        output.i(packet.payload.len() as i32);
        output.bytes_slice(&packet.payload);
        output.into_bytes()
    }

    /// Decodes one complete packet frame and rejects truncation or trailing
    /// bytes. A transport can split/reassemble frames before calling this API.
    pub fn read(bytes: &[u8]) -> Packet {
        let mut input = Reads::new(bytes);
        if input.i() != PACKET_MAGIC {
            panic!("Invalid packet magic");
        }
        let version = input.i();
        if version != PACKET_VERSION {
            panic!("Unsupported packet version: {version}");
        }
        let kind = PacketKind::from_id(input.i());
        let length = input.i();
        if length < 0 || length as usize > MAX_PACKET_PAYLOAD || length as usize > input.remaining()
        {
            panic!("Invalid packet payload length: {length}");
        }
        let payload = input.bytes(length as usize);
        if !input.is_empty() {
            panic!("Trailing bytes after packet");
        }
        Packet { kind, payload }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_roundtrip_preserves_kind_and_payload() {
        let packet = Packet {
            kind: PacketKind::GameData,
            payload: vec![0, 1, 255],
        };
        assert_eq!(PacketIO::read(&PacketIO::write(&packet)), packet);
    }

    #[test]
    #[should_panic(expected = "Unknown packet kind")]
    fn unknown_kind_is_rejected() {
        let mut bytes = PacketIO::write(&Packet {
            kind: PacketKind::Ping,
            payload: Vec::new(),
        });
        bytes[11] = 99;
        PacketIO::read(&bytes);
    }

    #[test]
    #[should_panic(expected = "Trailing bytes after packet")]
    fn trailing_bytes_are_rejected() {
        let mut bytes = PacketIO::write(&Packet {
            kind: PacketKind::Ping,
            payload: Vec::new(),
        });
        bytes.push(1);
        PacketIO::read(&bytes);
    }
}
