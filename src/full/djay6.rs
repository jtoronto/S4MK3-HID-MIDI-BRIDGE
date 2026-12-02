//! Gesture ownership for the fixed Djay 6 physical trial.

use super::{
    Address, Control, Deck, PadMode, Translator,
    catalog::{
        DJAY6_INSTANT, DJAY6_MIXER_CHANNEL, DJAY6_SCHEDULE_PADS, DJAY6_SCHEDULE_PLAY, MixerEffect,
    },
    pressed, pulse, side_name,
};

const MIXER_BUTTONS: [(&str, MixerEffect); 2] = [
    ("mixer_fx_filter", MixerEffect::Filter),
    ("mixer_fx_1", MixerEffect::Echo),
];
const DECK_ON: [(Deck, &str); 4] = [
    (Deck::A, "mixer_ch1_fx_select"),
    (Deck::B, "mixer_ch2_fx_select"),
    (Deck::C, "mixer_ch3_fx_select"),
    (Deck::D, "mixer_ch4_fx_select"),
];

#[derive(Clone, Copy, Default)]
enum Recall {
    #[default]
    Idle,
    Tap,
    Chord,
    Shifted,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prototype() -> Translator {
        Translator {
            djay6_mixer: Some(Mixer::default()),
            ..Translator::default()
        }
    }

    fn run(state: &mut Translator, edges: &[Control]) -> anyhow::Result<Vec<[u8; 3]>> {
        let mut output = Vec::new();
        state.translate(edges, None, &mut output)?;
        Ok(output)
    }

    #[test]
    fn mixer_tap_recalls_globally_only_on_release() -> anyhow::Result<()> {
        let mut state = prototype();
        for (name, note) in [("mixer_fx_filter", 74), ("mixer_fx_1", 75)] {
            assert!(run(&mut state, &[Control::Button(name, true)])?.is_empty());
            assert_eq!(
                run(&mut state, &[Control::Button(name, false)])?,
                [[0x94, note, 127], [0x84, note, 0]]
            );
        }
        Ok(())
    }

    #[test]
    fn used_mixer_chord_targets_only_each_pressed_on_and_never_recalls_globally()
    -> anyhow::Result<()> {
        let mut state = prototype();
        let first = [
            Control::Button("mixer_ch3_fx_select", true),
            Control::Button("mixer_fx_1", true),
        ];
        assert_eq!(run(&mut state, &first)?, [[0x92, 75, 127], [0x82, 75, 0]]);
        assert!(run(&mut state, &first)?.is_empty());
        assert_eq!(
            run(&mut state, &[Control::Button("mixer_ch4_fx_select", true)])?,
            [[0x93, 75, 127], [0x83, 75, 0]]
        );
        assert!(run(&mut state, &[Control::Button("mixer_fx_1", false)])?.is_empty());
        Ok(())
    }

    #[test]
    fn instant_fx_releases_its_press_snapshot_after_rearming() -> anyhow::Result<()> {
        use Control::Button;
        let mut state = prototype();
        assert!(run(&mut state, &[Button("mixer_fx_2", true)])?.is_empty());
        assert!(
            run(
                &mut state,
                &[
                    Button("mixer_ch1_fx_select", true),
                    Button("left_shift", true)
                ]
            )?
            .is_empty()
        );
        assert!(
            run(
                &mut state,
                &[Button("left_shift", false), Button("mixer_fx_2", true)]
            )?
            .is_empty()
        );
        assert!(
            run(
                &mut state,
                &[
                    Button("mixer_fx_2", false),
                    Button("mixer_ch1_fx_select", false)
                ]
            )?
            .is_empty()
        );
        assert_eq!(
            run(&mut state, &[Button("mixer_fx_2", true)])?,
            [[0x90, 16, 127]]
        );
        assert!(
            run(
                &mut state,
                &[
                    Button("mixer_ch1_fx_select", true),
                    Button("mixer_ch4_fx_select", true),
                    Button("right_shift", true),
                ]
            )?
            .is_empty()
        );
        assert_eq!(
            run(
                &mut state,
                &[Button("mixer_fx_2", false), Button("right_shift", false)]
            )?,
            [[0x80, 16, 0]]
        );
        assert_eq!(
            run(&mut state, &[Button("mixer_fx_2", true)])?,
            [[0x93, 16, 127]]
        );
        let mut stop = Vec::new();
        state.release_all(&mut stop);
        assert_eq!(stop, [[0x83, 16, 0]]);
        Ok(())
    }

    #[test]
    fn magic_toggle_requires_hotcue_mode_already_selected() -> anyhow::Result<()> {
        use Control::Button;
        let mut state = prototype();
        assert!(run(&mut state, &[Button("right_samples_mode", true)])?.is_empty());
        assert!(run(&mut state, &[Button("right_hotcue_mode", true)])?.is_empty());
        assert!(run(&mut state, &[Button("right_hotcue_mode", false)])?.is_empty());
        assert_eq!(
            run(&mut state, &[Button("right_hotcue_mode", true)])?,
            [[0x91, 76, 127], [0x81, 76, 0]]
        );
        assert!(run(&mut state, &[Button("right_hotcue_mode", true)])?.is_empty());
        Ok(())
    }

    #[test]
    fn rec_schedules_every_visible_cue_and_play_without_canceling_on_release() -> anyhow::Result<()>
    {
        use Control::Button;
        let mut state = prototype();
        let physical = [
            "left_pad_1",
            "left_pad_2",
            "left_pad_3",
            "left_pad_4",
            "left_pad_5",
            "left_pad_6",
            "left_pad_7",
            "left_pad_8",
            "left_play",
        ];
        for (name, note) in physical.into_iter().zip((78..=85).chain([77])) {
            assert_eq!(
                run(
                    &mut state,
                    &[Button(name, true), Button("left_record_mode", true)]
                )?,
                [[0x90, note, 127], [0x80, note, 0]]
            );
            assert!(
                run(
                    &mut state,
                    &[Button("left_record_mode", false), Button(name, false)]
                )?
                .is_empty()
            );
        }
        assert_eq!(
            run(&mut state, &[Button("left_play", true)])?,
            [[0x90, 0, 127]]
        );
        Ok(())
    }

    #[test]
    fn rec_does_not_override_shift_clear_or_other_pad_modes() -> anyhow::Result<()> {
        use Control::Button;
        let mut state = prototype();
        assert!(run(&mut state, &[Button("left_record_mode", true)])?.is_empty());
        assert_eq!(
            run(
                &mut state,
                &[Button("left_pad_1", true), Button("left_shift", true)]
            )?,
            [[0x98, 40, 127]]
        );
        assert_eq!(
            run(
                &mut state,
                &[Button("left_pad_1", false), Button("left_shift", false)]
            )?,
            [[0x88, 40, 0]]
        );
        assert_eq!(
            run(
                &mut state,
                &[
                    Button("left_pad_1", true),
                    Button("left_samples_mode", true)
                ]
            )?,
            [[0x90, 48, 127]]
        );
        Ok(())
    }

    #[test]
    fn shifted_move_preserves_confirmed_loop_size_and_never_overrides_unknown() -> anyhow::Result<()>
    {
        let mut state = prototype();
        let gesture = [
            Control::Button("left_shift", true),
            Control::Encoder("left_move_encoder", 1),
        ];
        assert_eq!(run(&mut state, &gesture)?, [[0xb0, 2, 65]]);
        let mut feedback = super::super::feedback::FeedbackState::default();
        assert!(feedback.info.apply(super::super::feedback::Message {
            status: 0xb0,
            number: 116,
            value: 127
        }));
        state.sync_front_panel(&feedback, &mut Vec::new())?;
        assert_eq!(
            run(&mut state, &gesture)?,
            [
                [0x90, 67, 127],
                [0x80, 67, 0],
                [0xb0, 2, 65],
                [0x90, 88, 127],
                [0x80, 88, 0],
            ]
        );
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Mixer {
    pending: [Recall; 2],
    armed: [bool; 4],
}

impl Translator {
    pub(super) fn djay6_led_state(&self) -> Option<super::leds::Djay6Mixer> {
        self.djay6_mixer.as_ref().map(|mixer| {
            let mut firing = [false; 4];
            if let Some(addresses) = self.held.get(DJAY6_INSTANT.input) {
                for address in addresses {
                    firing[usize::from(address.channel)] = true;
                }
            }
            super::leds::Djay6Mixer {
                armed: mixer.armed,
                firing,
            }
        })
    }

    pub(super) fn djay6_release(&mut self, name: &str, output: &mut Vec<[u8; 3]>) {
        let Some(mixer) = &mut self.djay6_mixer else {
            return;
        };
        for ((input, effect), pending) in MIXER_BUTTONS.into_iter().zip(&mut mixer.pending) {
            if input == name && matches!(std::mem::take(pending), Recall::Tap) {
                pulse(
                    Address {
                        channel: DJAY6_MIXER_CHANNEL,
                        number: effect.binding(false).number,
                    },
                    output,
                );
            }
        }
    }

    pub(super) fn djay6_mixer_presses(&mut self, controls: &[Control], output: &mut Vec<[u8; 3]>) {
        let Some(mixer) = &mut self.djay6_mixer else {
            return;
        };
        let shifted = self.shifted.contains(&true);
        for ((name, _), pending) in MIXER_BUTTONS.into_iter().zip(&mut mixer.pending) {
            if pressed(controls, name) && matches!(pending, Recall::Idle) {
                // The prototype has no assignment menu. Shifted FX strikes
                // consume the press without changing anything.
                *pending = if shifted {
                    Recall::Shifted
                } else {
                    Recall::Tap
                };
            }
        }
        for (deck, name) in DECK_ON {
            if !pressed(controls, name) || self.held.contains_key(name) {
                continue;
            }
            self.held.insert(name, Vec::new());
            if shifted {
                let armed = &mut mixer.armed[usize::from(deck.channel())];
                *armed = !*armed;
            } else {
                // If both Mixer FX buttons are held, Echo takes precedence.
                // Consume every eligible held tap so neither release goes global.
                let mut selected = None;
                for ((_, effect), pending) in MIXER_BUTTONS.into_iter().zip(&mut mixer.pending) {
                    if matches!(pending, Recall::Tap | Recall::Chord) {
                        *pending = Recall::Chord;
                        selected = Some(effect);
                    }
                }
                if let Some(effect) = selected {
                    pulse(
                        Address {
                            channel: deck.channel(),
                            number: effect.binding(true).number,
                        },
                        output,
                    );
                }
            }
        }
        if pressed(controls, DJAY6_INSTANT.input) && !self.held.contains_key(DJAY6_INSTANT.input) {
            let mut addresses = Vec::new();
            if !shifted {
                for (deck, armed) in DECK_ON.map(|(deck, _)| deck).into_iter().zip(mixer.armed) {
                    if armed {
                        let address = Address {
                            channel: deck.channel(),
                            number: DJAY6_INSTANT.number,
                        };
                        output.push(address.press());
                        addresses.push(address);
                    }
                }
            }
            // Store the exact press targets, including an empty snapshot.
            self.held.insert(DJAY6_INSTANT.input, addresses);
        }
    }

    pub(super) fn djay6_deck_press(
        &mut self,
        name: &'static str,
        output: &mut Vec<[u8; 3]>,
    ) -> bool {
        if self.djay6_mixer.is_none() {
            return false;
        }
        let Some((side, suffix)) = side_name(name) else {
            return matches!(
                name,
                "mixer_fx_1" | "mixer_fx_2" | "mixer_fx_3" | "mixer_fx_4" | "mixer_fx_filter"
            );
        };
        if suffix == "record_mode" {
            return true;
        }
        // REC is side-local and its physical state was sampled before any
        // press in this report. Shift+pad keeps its existing clear route.
        if !self.led_held[side * 5] {
            return false;
        }
        let binding = if suffix == "play" {
            DJAY6_SCHEDULE_PLAY
        } else if self.pads[side] == PadMode::Hotcue
            && !self.shifted[side]
            && let Some(binding) = DJAY6_SCHEDULE_PADS
                .iter()
                .find(|binding| binding.input == suffix)
        {
            *binding
        } else {
            return false;
        };
        pulse(
            Address {
                channel: self.decks[side].channel(),
                number: binding.number,
            },
            output,
        );
        self.held.insert(name, Vec::new());
        true
    }
}
