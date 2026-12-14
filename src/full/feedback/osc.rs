//! Optional, bounded loop-size display feedback from a loopback OSC sender.

use std::io;
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};

use super::info::State;

const MAX_PACKET: usize = 2048;
const MAX_DATAGRAMS: usize = 64;
const MAX_DEPTH: usize = 4;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Update {
    Unchanged,
    Size(Option<&'static str>, u8),
}

#[derive(Default)]
pub struct Drain {
    pub changed: bool,
    pub traffic: bool,
    pub loop_updates: [u8; 4],
}
const SIZES: [(&str, f32); 22] = [
    ("1/32", 0.03125),
    ("1/16", 0.0625),
    ("1/8", 0.125),
    ("1/4", 0.25),
    ("1/2", 0.5),
    ("1", 1.0),
    ("2", 2.0),
    ("4", 4.0),
    ("8", 8.0),
    ("16", 16.0),
    ("32", 32.0),
    ("64", 64.0),
    ("128", 128.0),
    ("1/3", 0.33),
    ("3/4", 0.75),
    ("1.5", 1.5),
    ("3", 3.0),
    ("6", 6.0),
    ("9", 9.0),
    ("12", 12.0),
    ("5", 5.0),
    ("7", 7.0),
];

/// Owns a nonblocking localhost socket; a failed bind need not stop the bridge.
pub struct Listener {
    socket: UdpSocket,
}

impl Listener {
    pub fn bind(port: u16) -> io::Result<Self> {
        let socket = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, port))?;
        socket.set_nonblocking(true)?;
        Ok(Self { socket })
    }

    /// Process at most 64 datagrams per bridge tick.
    pub fn drain(&self, state: &mut State) -> io::Result<Drain> {
        let mut result = Drain::default();
        let mut bytes = [0; MAX_PACKET + 1];
        for _ in 0..MAX_DATAGRAMS {
            match self.socket.recv_from(&mut bytes) {
                Ok((length, _)) if length <= MAX_PACKET => {
                    let mut updates = [Update::Unchanged; 4];
                    if parse(&bytes[..length], 0, &mut updates).is_some() {
                        result.traffic = true;
                        for (deck, update) in updates.into_iter().enumerate() {
                            if let Update::Size(size, count) = update {
                                result.changed |= state.set_selected_loop_size(deck, size);
                                result.loop_updates[deck] =
                                    result.loop_updates[deck].saturating_add(count);
                            }
                        }
                    }
                }
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => return Err(error),
            }
        }
        Ok(result)
    }
}

fn string(bytes: &[u8]) -> Option<(&str, &[u8])> {
    let end = bytes.iter().position(|byte| *byte == 0)?;
    let padded = end.checked_add(4)? & !3;
    let (head, tail) = bytes.split_at_checked(padded)?;
    if head[end..].iter().any(|byte| *byte != 0) {
        return None;
    }
    Some((std::str::from_utf8(&head[..end]).ok()?, tail))
}

fn parse(bytes: &[u8], depth: usize, updates: &mut [Update; 4]) -> Option<()> {
    if depth >= MAX_DEPTH {
        return None;
    }
    let (address, rest) = string(bytes)?;
    if address == "#bundle" {
        let mut rest = rest.get(8..)?;
        while !rest.is_empty() {
            let length =
                usize::try_from(u32::from_be_bytes(rest.get(..4)?.try_into().ok()?)).ok()?;
            if length == 0 || length % 4 != 0 {
                return None;
            }
            rest = rest.get(4..)?;
            let (packet, next) = rest.split_at_checked(length)?;
            parse(packet, depth + 1, updates)?;
            rest = next;
        }
        return Some(());
    }
    let Some(deck) = (1..=4).find(|deck| address == format!("/djay/turntable{deck}/loop/beats"))
    else {
        return Some(());
    };
    let (tags, payload) = string(rest)?;
    let size = match tags {
        ",s" => {
            let (value, tail) = string(payload)?;
            if !tail.is_empty() {
                return None;
            }
            SIZES
                .iter()
                .find(|(label, beats)| {
                    *label == value
                        || value
                            .parse::<f32>()
                            .is_ok_and(|v| v.to_bits() == beats.to_bits())
                })
                .map(|(label, _)| *label)
        }
        ",f" if payload.len() == 4 => {
            let value = f32::from_bits(u32::from_be_bytes(payload.try_into().ok()?));
            SIZES
                .iter()
                .find(|(_, beats)| value.to_bits() == beats.to_bits())
                .map(|(label, _)| *label)
        }
        _ => return None,
    };
    let update = &mut updates[deck - 1];
    let count = match *update {
        Update::Unchanged => 1,
        Update::Size(_, count) => count.saturating_add(1),
    };
    *update = Update::Size(size, count);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn packet(address: &str, tags: &str, value: &[u8]) -> Vec<u8> {
        let mut result = Vec::new();
        for text in [address, tags] {
            result.extend_from_slice(text.as_bytes());
            result.push(0);
            while result.len() % 4 != 0 {
                result.push(0);
            }
        }
        result.extend_from_slice(value);
        result
    }

    #[test]
    fn parser_routes_sizes_and_rejects_malformed_packets() -> anyhow::Result<()> {
        let mut updates = [Update::Unchanged; 4];
        let first = packet("/djay/turntable3/loop/beats", ",f", &8_f32.to_be_bytes());
        assert_eq!(parse(&first, 0, &mut updates), Some(()));
        assert_eq!(
            updates,
            [
                Update::Unchanged,
                Update::Unchanged,
                Update::Size(Some("8"), 1),
                Update::Unchanged
            ]
        );
        let mut bundle = b"#bundle\0\0\0\0\0\0\0\0\0".to_vec();
        let second = packet("/djay/turntable2/loop/beats", ",s", b"1/4\0");
        bundle.extend_from_slice(&u32::try_from(second.len())?.to_be_bytes());
        bundle.extend_from_slice(&second);
        assert_eq!(parse(&bundle, 0, &mut updates), Some(()));
        assert_eq!(updates[1], Update::Size(Some("1/4"), 1));
        bundle.pop();
        assert_eq!(parse(&bundle, 0, &mut updates), None);
        let unknown = packet("/djay/turntable3/loop/beats", ",f", &3.25_f32.to_be_bytes());
        let mut updates = [Update::Unchanged; 4];
        assert_eq!(parse(&unknown, 0, &mut updates), Some(()));
        assert_eq!(updates[2], Update::Size(None, 1));
        Ok(())
    }

    #[test]
    fn udp_loopback_updates_only_addressed_deck() -> io::Result<()> {
        let listener = Listener::bind(0)?;
        let sender = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        let packet = packet("/djay/turntable4/loop/beats", ",f", &8_f32.to_be_bytes());
        listener.socket.set_nonblocking(false)?;
        listener
            .socket
            .set_read_timeout(Some(Duration::from_secs(2)))?;
        sender.send_to(&packet, listener.socket.local_addr()?)?;
        let mut peek = [0; MAX_PACKET];
        listener.socket.peek_from(&mut peek)?;
        listener.socket.set_nonblocking(true)?;
        let mut state = State::default();
        let result = listener.drain(&mut state)?;
        assert!(result.changed && result.traffic);
        assert_eq!(result.loop_updates, [0, 0, 0, 1]);
        assert_eq!(state.selected_loop_size(3), Some("8"));
        assert_eq!(state.selected_loop_size(0), None);
        Ok(())
    }
}
