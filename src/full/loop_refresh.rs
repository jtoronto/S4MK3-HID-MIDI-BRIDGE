//! One startup pass over paused decks with missing OSC loop-size feedback.

use std::time::Duration;

use super::{catalog::LOOP_LENGTH_CC, feedback::FeedbackState, feedback::osc::Drain};

const START_WINDOW: Duration = Duration::from_secs(5);
const REPLY_WINDOW: Duration = Duration::from_millis(350);
const QUIET: Duration = Duration::from_millis(80);
const LADDER: [&str; 13] = [
    "1/32", "1/16", "1/8", "1/4", "1/2", "1", "2", "4", "8", "16", "32", "64", "128",
];

#[derive(Default)]
pub(super) struct Refresh {
    started: Option<Duration>,
    saw_osc: bool,
    tried: [bool; 4],
    pending: Option<Pending>,
}

struct Pending {
    deck: u8,
    deadline: Duration,
    phase: Phase,
}

enum Phase {
    Increment,
    Settle {
        original: &'static str,
        until: Duration,
    },
    Reverse {
        original: &'static str,
    },
}

impl Refresh {
    pub(super) fn step(
        &mut self,
        now: Duration,
        feedback: &FeedbackState,
        osc: &Drain,
        sync: &super::FxSync,
    ) -> Option<[u8; 3]> {
        let started = *self.started.get_or_insert(now);
        self.saw_osc |= osc.traffic;
        if let Some(mut pending) = self.pending.take() {
            let deck = usize::from(pending.deck);
            let count = osc.loop_updates[deck];
            let size = feedback.info.selected_loop_size(deck);
            if !eligible(feedback, deck) || now >= pending.deadline || count > 1 {
                tracing::warn!(
                    deck = deck + 1,
                    "DJAY6_LOOP_REFRESH_UNCONFIRMED: check loop length"
                );
                return None;
            }
            match pending.phase {
                Phase::Increment if count == 1 => {
                    let Some(original) = size.and_then(|s| {
                        LADDER
                            .iter()
                            .position(|&entry| entry == s)
                            .and_then(|index| index.checked_sub(1))
                            .map(|index| LADDER[index])
                    }) else {
                        tracing::warn!(
                            deck = deck + 1,
                            ?size,
                            "DJAY6_LOOP_REFRESH_UNSUPPORTED: check loop length"
                        );
                        return None;
                    };
                    pending.phase = Phase::Settle {
                        original,
                        until: now + QUIET,
                    };
                    pending.deadline = now + REPLY_WINDOW;
                }
                Phase::Settle { .. } if count != 0 => {
                    tracing::warn!(
                        deck = deck + 1,
                        "DJAY6_LOOP_REFRESH_MULTIPLE_UPDATES: check loop length"
                    );
                    return None;
                }
                Phase::Settle { original, until } if now >= until => {
                    let wire = [0xb0 | pending.deck, LOOP_LENGTH_CC, 63];
                    pending.phase = Phase::Reverse { original };
                    pending.deadline = now + REPLY_WINDOW;
                    self.pending = Some(pending);
                    return Some(wire);
                }
                Phase::Reverse { original } if count == 1 => {
                    if size == Some(original) {
                        tracing::debug!(
                            deck = deck + 1,
                            size = original,
                            "DJAY6_LOOP_REFRESH_CONFIRMED"
                        );
                    } else {
                        tracing::warn!(
                            deck = deck + 1,
                            ?size,
                            expected = original,
                            "DJAY6_LOOP_REFRESH_RESTORE_MISMATCH: check loop length"
                        );
                    }
                    return None;
                }
                _ => {}
            }
            self.pending = Some(pending);
            return None;
        }
        // Waiting for the correct BLOOP profile must not extend the startup
        // window or consume a deck's attempt.
        if sync.awaiting_profile || now.saturating_sub(started) >= START_WINDOW || !self.saw_osc {
            return None;
        }
        let deck = (0_u8..4).find(|&deck| {
            let i = usize::from(deck);
            !self.tried[i]
                && eligible(feedback, i)
                && feedback.info.selected_loop_size(i).is_none()
                && osc.loop_updates[i] == 0
        })?;
        self.tried[usize::from(deck)] = true;
        self.pending = Some(Pending {
            deck,
            deadline: now + REPLY_WINDOW,
            phase: Phase::Increment,
        });
        Some([0xb0 | deck, LOOP_LENGTH_CC, 65])
    }

    pub(super) fn cancel(&mut self) {
        if let Some(pending) = self.pending.take() {
            tracing::warn!(
                deck = pending.deck + 1,
                "DJAY6_LOOP_REFRESH_INTERRUPTED: check loop length"
            );
        }
        self.tried.fill(true);
    }
}

fn eligible(feedback: &FeedbackState, deck: usize) -> bool {
    feedback.playing[deck] == Some(false) && feedback.notes[deck][6] == Some(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::full::feedback::Message;

    fn observe(feedback: &mut FeedbackState, channel: u8, number: u8, value: u8) {
        feedback.apply(
            Message {
                status: channel,
                number,
                value,
            },
            Duration::ZERO,
        );
    }

    fn paused(feedback: &mut FeedbackState, deck: u8) {
        observe(feedback, 0xb6, 4 + deck, 0);
        observe(feedback, 0x90 | deck, 6, 0);
    }

    #[test]
    fn waits_for_osc_and_stable_reply_then_reverses_once_on_same_deck() {
        let sync = super::super::FxSync::default();
        let mut refresh = Refresh::default();
        let mut feedback = FeedbackState::default();
        paused(&mut feedback, 2);
        let tick = Duration::from_millis;
        let quiet = Drain::default();
        let live = Drain {
            traffic: true,
            ..Drain::default()
        };
        assert_eq!(refresh.step(tick(0), &feedback, &quiet, &sync), None);
        assert_eq!(
            refresh.step(tick(1), &feedback, &live, &sync),
            Some([0xb2, 1, 65])
        );
        assert_eq!(refresh.step(tick(2), &feedback, &quiet, &sync), None);
        feedback.info.set_selected_loop_size(2, Some("16"));
        let reply = Drain {
            loop_updates: [0, 0, 1, 0],
            ..live
        };
        assert_eq!(refresh.step(tick(3), &feedback, &reply, &sync), None);
        assert_eq!(refresh.step(tick(82), &feedback, &quiet, &sync), None);
        assert_eq!(
            refresh.step(tick(83), &feedback, &quiet, &sync),
            Some([0xb2, 1, 63])
        );
        feedback.info.set_selected_loop_size(2, Some("8"));
        assert_eq!(refresh.step(tick(84), &feedback, &reply, &sync), None);
        assert_eq!(refresh.step(tick(85), &feedback, &quiet, &sync), None);
    }

    #[test]
    fn never_reverses_after_ambiguous_reply_timeout_or_playback() {
        let sync = super::super::FxSync::default();
        for (updates, timeout, playing) in [(2, false, false), (0, true, false), (1, false, true)] {
            let mut refresh = Refresh::default();
            let mut feedback = FeedbackState::default();
            paused(&mut feedback, 0);
            let live = Drain {
                traffic: true,
                ..Drain::default()
            };
            assert_eq!(
                refresh.step(Duration::ZERO, &feedback, &live, &sync),
                Some([0xb0, 1, 65])
            );
            if playing {
                observe(&mut feedback, 0xb6, 4, 127);
            }
            feedback.info.set_selected_loop_size(0, Some("16"));
            let reply = Drain {
                loop_updates: [updates, 0, 0, 0],
                ..live
            };
            let now = if timeout {
                REPLY_WINDOW
            } else {
                Duration::from_millis(5)
            };
            assert_eq!(refresh.step(now, &feedback, &reply, &sync), None);
            assert_eq!(
                refresh.step(now + QUIET, &feedback, &Drain::default(), &sync),
                None
            );
        }
    }

    #[test]
    fn skips_unknown_playing_active_and_already_known_decks() {
        let mut refresh = Refresh::default();
        let mut feedback = FeedbackState::default();
        observe(&mut feedback, 0x90, 6, 0);
        paused(&mut feedback, 1);
        observe(&mut feedback, 0xb6, 5, 127);
        paused(&mut feedback, 2);
        observe(&mut feedback, 0x92, 6, 127);
        paused(&mut feedback, 3);
        feedback.info.set_selected_loop_size(3, Some("8"));
        assert_eq!(
            refresh.step(
                Duration::ZERO,
                &feedback,
                &Drain {
                    traffic: true,
                    ..Drain::default()
                },
                &super::super::FxSync::default(),
            ),
            None
        );
    }
}
