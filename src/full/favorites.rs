//! Indexed djay favorite bindings and confirmed selection state.

use super::{Address, feedback::Message};

// Canonical CoreMIDI banks and feedback cache addresses.
pub(super) const COUNT: u8 = 64;
const BANKS: [[(u8, u8); 3]; 4] = [
    [(8, 64), (12, 64), (5, 64)],
    [(9, 64), (13, 64), (6, 64)],
    [(10, 64), (14, 64), (7, 64)],
    [(11, 64), (15, 64), (7, 0)],
];

pub(super) const fn address(deck: usize, slot: usize, index: u8) -> Address {
    let (channel, start) = BANKS[deck][slot];
    Address {
        channel,
        number: start + index,
    }
}

pub(super) const fn command(deck: usize, slot: usize, index: u8, core_midi: bool) -> Address {
    let native = address(deck, slot, index);
    if core_midi {
        return native;
    }
    // On BLOOP avoid stem routing commands, track-end replies and mixer PFL replies.
    match (native.channel, native.number) {
        (8..=11, 80..=94) => Address {
            channel: native.channel - 8,
            number: native.number + 26,
        },
        (12..=15, 118) => Address {
            channel: native.channel - 12,
            number: 121,
        },
        (7, 0..=3) => Address {
            channel: 3,
            number: 122 + native.number,
        },
        _ => native,
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Selection {
    first_reported: bool,
    active: u64,
}

impl Selection {
    pub(super) fn step(self, steps: i32) -> Option<u8> {
        if steps == 0 {
            return None;
        }
        let next = match self.active.count_ones() {
            1 => i32::try_from(self.active.trailing_zeros()).ok()? + steps.signum(),
            // This is a request to enter the list, not a confirmed index.
            // djay need not report every mapped index for a short list.
            0 if self.first_reported && steps > 0 => 0,
            _ => return None,
        };
        u8::try_from(next).ok().filter(|&index| index < COUNT)
    }
}

pub(super) fn apply(selections: &mut [[Selection; 3]; 4], message: Message) -> Option<bool> {
    let channel = message.status & 0x0f;
    for (deck, banks) in BANKS.into_iter().enumerate() {
        for (slot, (owner, start)) in banks.into_iter().enumerate() {
            if channel != owner || message.number < start || message.number - start >= COUNT {
                continue;
            }
            let selection = &mut selections[deck][slot];
            let mask = 1_u64 << (message.number - start);
            let before = (selection.first_reported, selection.active);
            if mask == 1 {
                selection.first_reported = matches!(message.value, 1 | 127);
            }
            // djay emits a value of 1 for inactive and 127 for selected.
            if message.value == 127 {
                selection.active |= mask;
            } else {
                selection.active &= !mask;
            }
            return Some(before != (selection.first_reported, selection.active));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::full::{Deck, Translator, feedback::FeedbackState};

    #[test]
    fn turn_from_inactive_feedback_requests_first_favorite() -> anyhow::Result<()> {
        let mut state = Translator::default();
        state.settings.favorites = true;
        let mut feedback = FeedbackState::default();
        for index in [0, 1, 2, 3] {
            let route = address(0, 0, index);
            feedback.apply(
                Message {
                    status: 0xb0 | route.channel,
                    number: route.number,
                    value: 1,
                },
                std::time::Duration::ZERO,
            );
        }
        let mut out = Vec::new();
        state.browse_fx(0, 0, 64, Some(&feedback), &mut out)?;
        state.browse_fx(0, 0, 68, Some(&feedback), &mut out)?;
        assert_eq!(out, [[0x98, 64, 127], [0x88, 64, 0]]);
        out.clear();
        feedback.apply(
            Message {
                status: 0xb8,
                number: 64,
                value: 127,
            },
            std::time::Duration::ZERO,
        );
        state.browse_fx(0, 0, 72, Some(&feedback), &mut out)?;
        assert_eq!(out, [[0x98, 65, 127], [0x88, 65, 0]]);
        Ok(())
    }

    #[test]
    fn grouped_browse_reverses_from_confirmed_index_after_ignored_step() -> anyhow::Result<()> {
        let mut state = Translator::default();
        state.settings.favorites = true;
        state.fx = [Deck::A.bit() | Deck::C.bit(), Deck::B.bit()];
        let mut feedback = FeedbackState::default();
        for (deck, slot, index) in [(0, 0, 3), (2, 0, 1), (1, 1, 2)] {
            let route = address(deck, slot, index);
            feedback.apply(
                Message {
                    status: 0xb0 | route.channel,
                    number: route.number,
                    value: 127,
                },
                std::time::Duration::ZERO,
            );
        }
        let mut out = Vec::new();
        let expected = |deck, slot, index| {
            let addr = address(deck, slot, index);
            [
                [0x90 | addr.channel, addr.number, 127],
                [0x80 | addr.channel, addr.number, 0],
            ]
        };
        state.browse_fx(0, 0, 64, Some(&feedback), &mut out)?;
        assert!(out.is_empty());
        for value in [68, 72, 76] {
            state.browse_fx(0, 0, value, Some(&feedback), &mut out)?;
            assert_eq!(out, [expected(0, 0, 4), expected(2, 0, 2)].concat());
            out.clear();
        }
        state.browse_fx(0, 0, 72, Some(&feedback), &mut out)?;
        assert_eq!(out, [expected(0, 0, 2), expected(2, 0, 0)].concat());
        out.clear();
        state.browse_fx(1, 1, 64, Some(&feedback), &mut out)?;
        state.browse_fx(1, 1, 68, Some(&feedback), &mut out)?;
        assert_eq!(out, expected(1, 1, 3));
        Ok(())
    }

    #[test]
    fn missing_feedback_is_not_a_confirmed_nonfavorite() {
        assert_eq!(Selection::default().step(1), None);
        let nonfavorite = Selection {
            first_reported: true,
            active: 0,
        };
        assert_eq!(nonfavorite.step(1), Some(0));
        assert_eq!(nonfavorite.step(-1), None);
        assert_eq!(
            Selection {
                active: 1,
                ..nonfavorite
            }
            .step(-1),
            None
        );
        assert_eq!(
            Selection {
                active: 1 << 63,
                ..nonfavorite
            }
            .step(1),
            None
        );
    }
}
