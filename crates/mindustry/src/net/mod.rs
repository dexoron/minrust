//! Headless networking primitives.
//!
//! This module intentionally stops at deterministic packet framing. Transport,
//! sockets and client/server lifecycle remain outside the simulation core.

use arc::util::io::{Reads, Writes};

pub const PACKET_MAGIC: i32 = 0x4D4E4554; // "MNET"
pub const PACKET_VERSION: i32 = 1;
pub const MAX_PACKET_PAYLOAD: usize = 16 * 1024 * 1024;
const PACKET_HEADER_SIZE: usize = 16;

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
    fn from_id(id: i32) -> Result<Self, String> {
        match id {
            1 => Ok(Self::Hello),
            2 => Ok(Self::Ping),
            3 => Ok(Self::Pong),
            4 => Ok(Self::GameData),
            5 => Ok(Self::Disconnect),
            _ => Err(format!("Unknown packet kind: {id}")),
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
        let kind = PacketKind::from_id(input.i()).unwrap_or_else(|error| panic!("{error}"));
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

/// Incremental decoder for packet frames arriving from a stream transport.
///
/// `push` may be called with arbitrary fragments, including partial headers or
/// multiple frames. It returns every packet that became complete and retains
/// only the unfinished suffix internally.
#[derive(Debug, Default)]
pub struct PacketStream {
    buffer: Vec<u8>,
}

impl PacketStream {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn buffered_bytes(&self) -> usize {
        self.buffer.len()
    }

    pub fn push(&mut self, bytes: &[u8]) -> Result<Vec<Packet>, String> {
        self.buffer.extend_from_slice(bytes);
        let mut packets = Vec::new();

        loop {
            if self.buffer.len() < PACKET_HEADER_SIZE {
                break;
            }
            let mut header = Reads::new(&self.buffer[..PACKET_HEADER_SIZE]);
            let magic = header.i();
            if magic != PACKET_MAGIC {
                return Err(format!("Invalid packet magic: {magic:#x}"));
            }
            let version = header.i();
            if version != PACKET_VERSION {
                return Err(format!("Unsupported packet version: {version}"));
            }
            let kind_id = header.i();
            let length = header.i();
            if length < 0 || length as usize > MAX_PACKET_PAYLOAD {
                return Err(format!("Invalid packet payload length: {length}"));
            }
            let frame_size = PACKET_HEADER_SIZE + length as usize;
            if self.buffer.len() < frame_size {
                break;
            }
            let kind = PacketKind::from_id(kind_id)?;
            let payload = self.buffer[PACKET_HEADER_SIZE..frame_size].to_vec();
            self.buffer.drain(..frame_size);
            packets.push(Packet { kind, payload });
        }
        Ok(packets)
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

    #[test]
    fn stream_decoder_handles_fragments_and_multiple_packets() {
        let first = PacketIO::write(&Packet {
            kind: PacketKind::Ping,
            payload: vec![1, 2],
        });
        let second = PacketIO::write(&Packet {
            kind: PacketKind::Pong,
            payload: vec![3],
        });
        let mut bytes = first.clone();
        bytes.extend_from_slice(&second);
        let mut stream = PacketStream::new();

        assert!(stream.push(&bytes[..5]).unwrap().is_empty());
        assert_eq!(stream.buffered_bytes(), 5);
        assert_eq!(
            stream.push(&bytes[5..first.len()]).unwrap(),
            vec![PacketIO::read(&first)]
        );
        assert_eq!(
            stream.push(&bytes[first.len()..]).unwrap(),
            vec![PacketIO::read(&second)]
        );
        assert_eq!(stream.buffered_bytes(), 0);
    }

    #[test]
    fn stream_decoder_rejects_bad_header() {
        let mut stream = PacketStream::new();
        let error = stream.push(&[0; PACKET_HEADER_SIZE]).unwrap_err();
        assert!(error.contains("Invalid packet magic"));
    }
}
