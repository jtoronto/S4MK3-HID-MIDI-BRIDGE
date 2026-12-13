//! One feedback address partition, shared by the generator and callback ingress.

use crate::full::feedback::Message;
use crate::midi_transport::Backend;

/// Extra assignable replies are admitted only on the matching BLOOP profile.
/// The shared djay 5 routes (including stem CC 51-69) keep their wire addresses.
pub const fn normalize_profile(
    backend: Backend,
    assignable: bool,
    mut message: Message,
) -> Option<Message> {
    if !assignable || !matches!(backend, Backend::Bloop) {
        return normalize(backend, message);
    }
    let channel = message.status & 15;
    let family = message.status & 0xf0;
    let n = message.number;
    let (canonical, number) = match (channel, family, n) {
        (12..=15, 0x80 | 0x90, 118) | (12..=15, 0xb0, 114..=117) => (channel - 12, n),
        (12..=15, 0xb0, 5..=20) => (channel - 12, n + 34),
        (4, 0xb0, 32) | (5..=6 | 8..=11, 0xb0, 64..=127) | (7, 0xb0, _) => (channel, n),
        (0..=3, 0xb0, 46..=103) => (channel + 12, n + 18),
        (0..=3, 0xb0, 110..=115) => (channel + 12, n + 12),
        _ => return normalize(backend, message),
    };
    message.status = family | canonical;
    message.number = number;
    if family == 0x80 {
        message.value = 0;
    }
    Some(message)
}

/// Channels are zero based. Unsupported wire addresses never reach the cache.
pub const fn normalize(backend: Backend, mut message: Message) -> Option<Message> {
    match backend {
        Backend::CoreMidi => Some(message),
        Backend::Loopbe | Backend::Bloop => {
            let channel = message.status & 0x0f;
            let family = message.status & 0xf0;
            let number = message.number;
            if let (12..=15, 0xb0, 51..=69) = (channel, family, number) {
                message.number = number - 19;
                return Some(message);
            }
            let canonical = match (channel, family, number) {
                (12..=15, 0x80 | 0x90, 0..=4 | 6 | 8 | 15..=20 | 32..=35 | 40..=63)
                | (12..=15, 0xb0, 21 | 22 | 32..=37 | 80..=113) => channel - 12,
                (7, 0x80 | 0x90, 0..=3) => 4,
                (6, 0x80 | 0x90, 0..=3) | (6, 0xb0, 0..=9) => 6,
                _ => return None,
            };
            message.status = family | canonical;
            if family == 0x80 {
                message.value = 0;
            }
            Some(message)
        }
    }
}

pub const fn feedback_address(channel: u8, kind: u8, number: u8) -> Option<(u8, u8)> {
    match (channel, kind, number) {
        (12..=15, 3, 32..=50) => Some((channel, number + 19)),
        // Mixer FX replies must not overlap the Windows stem routing bank.
        (0..=3, 3, 39..=54) => Some((channel + 12, number - 34)),
        // Slot two Favorites would overlap deck feedback. Skip snapshot commands 104-109.
        (12..=15, 3, 64..=121) => Some((channel - 12, number - 18)),
        (12..=15, 3, 122..=127) => Some((channel - 12, number - 12)),
        (4, 3, 32) | (5..=6 | 8..=11, 3, 64..=127) | (7, 3, _) => Some((channel, number)),
        (0..=3, _, _) => Some((channel + 12, number)),
        (4, _, _) => Some((7, number)),
        (6, _, _) => Some((6, number)),
        _ => None,
    }
}
