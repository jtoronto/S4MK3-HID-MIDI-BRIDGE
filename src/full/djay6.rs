//! Gesture ownership for the fixed Djay 6 physical trial.

use super::{
    Address, Control, Deck, PadMode, Translator,
    catalog::{
        DJAY6_INSTANT, DJAY6_MIXER_CHANNEL, DJAY6_SCHEDULE_PADS, DJAY6_SCHEDULE_PLAY, MixerEffect,
    },
    pressed, pulse, side_name,
};
use anyhow::Context as _;
use std::{
    io::Write as _,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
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

    fn finish_pending_save(state: &mut Translator) -> anyhow::Result<()> {
        let assignments = state
            .djay6_mixer
            .as_mut()
            .and_then(|mixer| mixer.assignments.as_mut())
            .ok_or_else(|| anyhow::anyhow!("missing assignments"))?;
        let (chosen, result) = assignments
            .writer
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("missing writer"))?
            .results
            .recv_timeout(std::time::Duration::from_secs(5))?;
        assignments.finish_save(chosen, result);
        Ok(())
    }

    #[test]
    fn reassign_reselects_only_confirmed_decks_after_save() -> anyhow::Result<()> {
        use super::super::feedback::{FeedbackState, Message};
        use Control::{Button, Encoder};
        for (channels, success, expected) in [
            (
                &[0, 1, 2, 3][..],
                true,
                &[[0x94, 93, 127], [0x84, 93, 0]][..],
            ),
            (&[1][..], true, &[[0x91, 93, 127], [0x81, 93, 0]][..]),
            (&[][..], true, &[][..]),
            (&[0, 1, 2, 3][..], false, &[][..]),
        ] {
            let (requests, incoming) = std::sync::mpsc::channel();
            let (outgoing, results) = std::sync::mpsc::channel();
            let mut mixer = Mixer::new(true);
            mixer
                .assignments
                .as_mut()
                .context("missing assignments")?
                .writer = Some(ConfigWriter {
                requests,
                results,
                pending: false,
            });
            let mut state = Translator {
                djay6_mixer: Some(mixer),
                ..Translator::default()
            };
            let mut feedback = FeedbackState::default();
            for &channel in channels {
                feedback.apply(
                    Message {
                        status: 0xb0 | channel,
                        number: 41,
                        value: 127,
                    },
                    std::time::Duration::ZERO,
                );
            }
            let mut output = Vec::new();
            state.translate_with_feedback(
                &[Button("left_shift", true), Button("mixer_fx_1", true)],
                None,
                Some(&feedback),
                &mut output,
            )?;
            state.translate_with_feedback(
                &[
                    Button("left_shift", false),
                    Button("mixer_fx_1", false),
                    Encoder("left_move_encoder", 1),
                    Button("left_loop_encoder_press", true),
                ],
                None,
                Some(&feedback),
                &mut output,
            )?;
            assert!(output.is_empty());
            let chosen = incoming.try_recv()?;
            assert_eq!(chosen[1], 7);
            outgoing
                .send((
                    chosen,
                    if success {
                        Ok(())
                    } else {
                        Err(anyhow::anyhow!("save failed"))
                    },
                ))
                .map_err(|_| anyhow::anyhow!("missing save receiver"))?;
            state.translate_with_feedback(&[], None, Some(&feedback), &mut output)?;
            assert_eq!(output, expected);
            output.clear();
            state.translate_with_feedback(&[], None, Some(&feedback), &mut output)?;
            assert!(output.is_empty(), "recall must not repeat");
        }
        Ok(())
    }

    #[test]
    fn shutdown_drains_confirmation_before_returning() -> anyhow::Result<()> {
        use Control::{Button, Encoder};
        let dir = std::env::temp_dir().join(format!("s4-fx-drain-{}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let path = dir.join("choices.json");
        let mut state = Translator {
            djay6_mixer: Some(Mixer::with_config(true, Some(&path))?),
            ..Translator::default()
        };
        run(
            &mut state,
            &[Button("left_shift", true), Button("mixer_fx_1", true)],
        )?;
        run(
            &mut state,
            &[
                Button("left_shift", false),
                Button("mixer_fx_1", false),
                Encoder("left_move_encoder", -3),
                Button("left_loop_encoder_press", true),
            ],
        )?;
        let (done, result) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            if let Some(mixer) = &mut state.djay6_mixer {
                mixer.drain_config();
            }
            if let Err(error) = done.send(()) {
                eprintln!("shutdown test receiver dropped: {error}");
            }
        });
        result.recv_timeout(std::time::Duration::from_secs(5))?;
        assert_eq!(load_config(&path)?, Some([1, 1, 3, 0, 0]));
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn confirmed_assignment_survives_restart_and_cancel_does_not_write() -> anyhow::Result<()> {
        use Control::{Button, Encoder};
        let dir = std::env::temp_dir().join(format!("s4-fx-test-{}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let path = dir.join("choices.json");
        let result = (|| -> anyhow::Result<()> {
            let mut state = Translator {
                djay6_mixer: Some(Mixer::with_config(true, Some(&path))?),
                ..Translator::default()
            };
            run(
                &mut state,
                &[Button("left_shift", true), Button("mixer_fx_1", true)],
            )?;
            run(
                &mut state,
                &[
                    Button("left_shift", false),
                    Button("mixer_fx_1", false),
                    Encoder("left_move_encoder", -3),
                    Button("left_loop_encoder_press", true),
                ],
            )?;
            finish_pending_save(&mut state)?;
            let saved = std::fs::read(&path)?;
            let mut restarted = Translator {
                djay6_mixer: Some(Mixer::with_config(true, Some(&path))?),
                ..Translator::default()
            };
            run(&mut restarted, &[Button("mixer_fx_1", true)])?;
            assert_eq!(
                run(&mut restarted, &[Button("mixer_fx_1", false)])?,
                [[0x94, 74, 127], [0x84, 74, 0]]
            );
            run(
                &mut restarted,
                &[Button("left_shift", true), Button("mixer_fx_1", true)],
            )?;
            run(
                &mut restarted,
                &[
                    Button("left_shift", false),
                    Button("mixer_fx_1", false),
                    Encoder("left_move_encoder", 1),
                    Button("left_move_encoder_press", true),
                ],
            )?;
            assert_eq!(std::fs::read(&path)?, saved);
            let mut again = Translator {
                djay6_mixer: Some(Mixer::with_config(true, Some(&path))?),
                ..Translator::default()
            };
            run(&mut again, &[Button("mixer_fx_1", true)])?;
            assert_eq!(
                run(&mut again, &[Button("mixer_fx_1", false)])?,
                [[0x94, 74, 127], [0x84, 74, 0]]
            );
            Ok(())
        })();
        std::fs::remove_dir_all(&dir)?;
        result
    }

    #[test]
    fn failed_save_retains_previous_assignment_and_translation_continues() -> anyhow::Result<()> {
        use Control::{Button, Encoder};
        let dir = std::env::temp_dir().join(format!("s4-fx-failure-{}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let path = dir.join("choices.json");
        let mut state = Translator {
            djay6_mixer: Some(Mixer::with_config(true, Some(&path))?),
            ..Translator::default()
        };
        std::fs::write(&path, b"invalid")?;
        run(
            &mut state,
            &[Button("left_shift", true), Button("mixer_fx_1", true)],
        )?;
        run(
            &mut state,
            &[
                Button("left_shift", false),
                Button("mixer_fx_1", false),
                Encoder("left_move_encoder", -1),
                Button("left_loop_encoder_press", true),
            ],
        )?;
        finish_pending_save(&mut state)?;
        run(
            &mut state,
            &[
                Button("left_loop_encoder_press", false),
                Button("mixer_fx_1", true),
            ],
        )?;
        assert_eq!(
            run(&mut state, &[Button("mixer_fx_1", false)])?,
            [[0x94, 75, 127], [0x84, 75, 0]]
        );
        assert_eq!(std::fs::read(&path)?, b"invalid");
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn invalid_existing_config_is_reported_and_retained() -> anyhow::Result<()> {
        let dir = std::env::temp_dir().join(format!("s4-fx-invalid-{}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let path = dir.join("choices.json");
        let invalid = b"{\"version\":1,\"choices\":[\"invalid\"]}";
        std::fs::write(&path, invalid)?;
        let error = match Mixer::with_config(true, Some(&path)) {
            Ok(_) => anyhow::bail!("invalid config unexpectedly accepted"),
            Err(error) => error,
        };
        assert!(error.to_string().contains("invalid FX config"));
        assert_eq!(std::fs::read(&path)?, invalid);
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn screenless_bloop_keeps_deck_and_encoder_controls_out_of_menus() -> anyhow::Result<()> {
        use crate::{full::screens::Output, midi_transport::Backend};
        use Control::{Button, Encoder};
        let screens = Output::new(false);
        assert!(screens.allows_menus(Backend::CoreMidi));
        assert!(Output::new(true).allows_menus(Backend::Bloop));
        for (side, shift, turn, press) in [
            (
                0,
                "left_shift",
                "left_move_encoder",
                "left_loop_encoder_press",
            ),
            (
                1,
                "right_shift",
                "right_move_encoder",
                "right_loop_encoder_press",
            ),
        ] {
            let mut state = Translator {
                core_midi_addresses: false,
                djay6_mixer: Some(
                    Mixer::new(true).with_menus(screens.allows_menus(Backend::Bloop)),
                ),
                ..Translator::default()
            };
            let buttons = super::super::settings::BUTTONS[side];
            for (name, deck) in buttons {
                let channel = deck.channel();
                assert_eq!(
                    run(&mut state, &[Button(name, true)])?,
                    [[0x95, channel, 127], [0x85, channel, 0]]
                );
                assert_eq!(state.decks[side], deck);
            }
            assert!(state.settings.side().is_none());
            for (name, _) in buttons {
                assert!(run(&mut state, &[Button(name, false)])?.is_empty());
            }
            for (name, _) in FX_BUTTONS {
                assert!(run(&mut state, &[Button(shift, true), Button(name, true)])?.is_empty());
                assert!(run(&mut state, &[Button(shift, false), Button(name, false)])?.is_empty());
                assert!(
                    state
                        .djay6_mixer
                        .as_ref()
                        .and_then(|m| m.menu_page(side))
                        .is_none()
                );
            }
            let channel = buttons[1].1.channel();
            assert_eq!(
                run(&mut state, &[Encoder(turn, 1)])?,
                [[0xb0 | channel, 2, 65]]
            );
            assert_eq!(
                run(&mut state, &[Button(press, true)])?,
                [[0x90 | channel, 6, 127]]
            );
            assert_eq!(
                run(&mut state, &[Button(press, false)])?,
                [[0x80 | channel, 6, 0]]
            );
            assert!(run(&mut state, &[Button("mixer_fx_1", true)])?.is_empty());
            assert_eq!(
                run(&mut state, &[Button("mixer_fx_1", false)])?,
                [[0x94, 75, 127], [0x84, 75, 0]]
            );
        }
        Ok(())
    }

    #[test]
    fn assignment_knobs_are_local_and_confirmation_changes_next_press() -> anyhow::Result<()> {
        use Control::{Button, Encoder};
        let mut state = Translator {
            djay6_mixer: Some(Mixer::new(true)),
            ..Translator::default()
        };
        assert!(
            run(
                &mut state,
                &[Button("left_shift", true), Button("mixer_fx_1", true),],
            )?
            .is_empty()
        );
        assert!(
            run(
                &mut state,
                &[
                    Button("left_shift", false),
                    Button("mixer_fx_1", false),
                    Encoder("left_move_encoder", -1),
                    Button("left_move_encoder_press", true),
                    Button("left_loop_encoder_press", true),
                ],
            )?
            .is_empty()
        );
        run(
            &mut state,
            &[
                Button("left_move_encoder_press", false),
                Button("left_loop_encoder_press", false),
                Button("mixer_fx_1", true),
            ],
        )?;
        assert_eq!(
            run(&mut state, &[Button("mixer_fx_1", false)])?,
            [[0x94, 75, 127], [0x84, 75, 0]]
        );
        assert!(!state.move_selecting[0]);

        assert!(
            run(
                &mut state,
                &[Button("right_shift", true), Button("mixer_fx_1", true),],
            )?
            .is_empty()
        );
        assert!(
            run(
                &mut state,
                &[
                    Button("right_shift", false),
                    Button("mixer_fx_1", false),
                    Encoder("right_move_encoder", -3),
                    Button("right_loop_encoder_press", true),
                ],
            )?
            .is_empty()
        );
        assert!(
            run(
                &mut state,
                &[
                    Button("right_loop_encoder_press", false),
                    Button("mixer_fx_1", true),
                ],
            )?
            .is_empty()
        );
        assert_eq!(
            run(&mut state, &[Button("mixer_fx_1", false)])?,
            [[0x94, 74, 127], [0x84, 74, 0]]
        );
        Ok(())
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
    menus_enabled: bool,
    pending: [Recall; 2],
    armed: [bool; 4],
    assignments: Option<Assignments>,
}

const FX_BUTTONS: [(&str, &str); 5] = [
    ("mixer_fx_filter", "FILTER"),
    ("mixer_fx_1", "FX 1"),
    ("mixer_fx_2", "FX 2"),
    ("mixer_fx_3", "FX 3"),
    ("mixer_fx_4", "FX 4"),
];

#[derive(Clone, Copy)]
enum Choice {
    Off,
    Mixer(MixerEffect),
    Instant(u8),
}

impl Choice {
    const ALL: [Self; 20] = [
        Self::Off,
        Self::Mixer(MixerEffect::Filter),
        Self::Mixer(MixerEffect::Echo),
        Self::Instant(16),
        Self::Instant(17),
        Self::Instant(18),
        Self::Instant(19),
        Self::Mixer(MixerEffect::Reverb),
        Self::Mixer(MixerEffect::Gate),
        Self::Mixer(MixerEffect::Noise),
        Self::Mixer(MixerEffect::Crush),
        Self::Mixer(MixerEffect::Bandpass),
        Self::Mixer(MixerEffect::Drift),
        Self::Mixer(MixerEffect::Pulse),
        Self::Mixer(MixerEffect::Freeze),
        Self::Mixer(MixerEffect::Vocalpass),
        Self::Mixer(MixerEffect::LegacyEcho),
        Self::Mixer(MixerEffect::LegacyReverb),
        Self::Mixer(MixerEffect::Alarm),
        Self::Mixer(MixerEffect::NeuralMix),
    ];
    // Menu order is independent of the saved choice keys and defaults.
    const MENU_ORDER: [usize; Self::ALL.len()] = [
        0, 1, 15, 11, 2, 7, 8, 9, 10, 12, 13, 14, 16, 17, 18, 19, 3, 4, 5, 6,
    ];
    const MENU_POSITION: [usize; Self::ALL.len()] = {
        let mut positions = [0; Self::ALL.len()];
        let mut pos = 0;
        while pos < positions.len() {
            positions[Self::MENU_ORDER[pos]] = pos;
            pos += 1;
        }
        positions
    };
    const LABELS: [&str; Self::ALL.len()] = [
        "UNASSIGNED",
        "FILTER",
        "ECHO FX",
        "INSTANT FX 1",
        "INSTANT FX 2",
        "INSTANT FX 3",
        "INSTANT FX 4",
        "REVERB FX",
        "GATE FX",
        "NOISE FX",
        "CRUSH FX",
        "BANDPASS",
        "MACRO DRIFT",
        "MACRO PULSE",
        "MACRO FREEZE",
        "VOCALPASS",
        "ECHO",
        "REVERB",
        "ALARM",
        "NEURAL MIX",
    ];
}

struct Menu {
    side: usize,
    button: usize,
    candidate: usize,
}

struct Assignments {
    chosen: [usize; 5],
    selected_slots: [Option<usize>; 4],
    recalls: [Option<(MixerEffect, bool)>; 5],
    menu: Option<Menu>,
    writer: Option<ConfigWriter>,
}

struct ConfigWriter {
    requests: std::sync::mpsc::Sender<[usize; 5]>,
    results: std::sync::mpsc::Receiver<([usize; 5], anyhow::Result<()>)>,
    pending: bool,
}

impl Assignments {
    fn lights(&self, armed: [bool; 4]) -> super::leds::Djay6Mixer {
        super::leds::Djay6Mixer {
            armed,
            selected_slots: Some(self.selected_slots),
            assignments: assignment_lights(self.chosen),
        }
    }

    fn recall_reassignment(
        &mut self,
        chosen: [usize; 5],
        feedback: Option<&super::feedback::FeedbackState>,
        output: &mut Vec<[u8; 3]>,
    ) {
        let Some(feedback) = feedback else { return };
        let Some(slot) = (0..chosen.len()).find(|&slot| chosen[slot] != self.chosen[slot]) else {
            return;
        };
        let Choice::Mixer(effect) = Choice::ALL[chosen[slot]] else {
            return;
        };
        let old = self.lights([false; 4]);
        let targets: [bool; 4] =
            std::array::from_fn(|deck| old.confirmed_slot(feedback, deck) == Some(slot));
        if targets.iter().all(|&target| target) {
            pulse(
                Address {
                    channel: DJAY6_MIXER_CHANNEL,
                    number: effect.binding(false).number,
                },
                output,
            );
        } else {
            for (target, (deck, _)) in targets.into_iter().zip(DECK_ON) {
                if target {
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
        for (selected, target) in self.selected_slots.iter_mut().zip(targets) {
            if target {
                *selected = Some(slot);
            }
        }
    }

    fn finish_save(&mut self, chosen: [usize; 5], result: anyhow::Result<()>) {
        if let Some(writer) = &mut self.writer {
            writer.pending = false;
        }
        match result {
            Ok(()) => self.chosen = chosen,
            Err(error) => {
                tracing::error!(%error, "DJAY6_FX_CONFIG_SAVE_FAILED: previous assignment retained");
            }
        }
    }
}

fn assignment_lights(chosen: [usize; 5]) -> [Option<super::leds::FxButtonLight>; 5] {
    use super::leds::FxButtonLight;
    chosen.map(|index| match Choice::ALL[index] {
        Choice::Off => None,
        Choice::Mixer(effect) => Some(FxButtonLight::Mixer(effect)),
        Choice::Instant(_) => Some(FxButtonLight::Instant),
    })
}

const CHOICE_KEYS: [&str; Choice::ALL.len()] = [
    "off",
    "filter",
    "echo",
    "instant_1",
    "instant_2",
    "instant_3",
    "instant_4",
    "reverb",
    "gate",
    "noise",
    "crush",
    "bandpass",
    "macro_drift",
    "macro_pulse",
    "macro_freeze",
    "vocalpass",
    "legacy_echo",
    "legacy_reverb",
    "alarm",
    "neural_mix",
];

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct FxConfig {
    version: u8,
    choices: [String; 5],
}

fn load_config(path: &Path) -> anyhow::Result<Option<[usize; 5]>> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if path.symlink_metadata().is_ok() {
                anyhow::bail!("FX config {} is a dangling symlink", path.display());
            }
            return Ok(None);
        }
        Err(error) => {
            return Err(error).with_context(|| format!("read FX config {}", path.display()));
        }
    };
    let config: FxConfig = serde_json::from_slice(&bytes)
        .with_context(|| format!("invalid FX config {} (file retained)", path.display()))?;
    anyhow::ensure!(
        config.version == 1,
        "unsupported FX config version in {} (file retained)",
        path.display()
    );
    let mut chosen = [0; 5];
    for (slot, key) in chosen.iter_mut().zip(config.choices) {
        *slot = CHOICE_KEYS
            .iter()
            .position(|candidate| *candidate == key)
            .with_context(|| {
                format!(
                    "unknown FX choice {key:?} in {} (file retained)",
                    path.display()
                )
            })?;
    }
    Ok(Some(chosen))
}

pub(super) fn validate_config(path: &Path) -> anyhow::Result<()> {
    load_config(path).map(|_| ())
}

fn save_config(path: &Path, chosen: [usize; 5]) -> anyhow::Result<()> {
    // Never replace a malformed file, including one edited after startup.
    load_config(path)?;
    let config = FxConfig {
        version: 1,
        choices: chosen.map(|index| CHOICE_KEYS[index].to_owned()),
    };
    let bytes = serde_json::to_vec_pretty(&config)?;
    write_config_atomically(path, &bytes)
}

pub(super) fn write_config_atomically(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let (temp, mut file) = loop {
        let name = format!(
            ".s4-fx-{}-{}.tmp",
            std::process::id(),
            NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
        );
        let temp = parent.join(name);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
        {
            Ok(file) => break (temp, file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => {
                return Err(error).with_context(|| {
                    format!("create temporary FX config in {}", parent.display())
                });
            }
        }
    };
    let result = (|| -> anyhow::Result<()> {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temp, path)?;
        Ok(())
    })();
    if result.is_err()
        && let Err(error) = std::fs::remove_file(&temp)
    {
        tracing::warn!(path = %temp.display(), %error, "failed to remove temporary FX config");
    }
    result.with_context(|| format!("save FX config {}", path.display()))
}

impl Mixer {
    pub(super) const fn menus_enabled(&self) -> bool {
        self.menus_enabled && self.assignments.is_some()
    }

    pub(super) const fn with_menus(mut self, enabled: bool) -> Self {
        self.menus_enabled = enabled;
        self
    }
    pub(super) fn drain_config(&mut self) {
        let Some(state) = &mut self.assignments else {
            return;
        };
        let Some(writer) = state.writer.as_ref().filter(|writer| writer.pending) else {
            return;
        };
        match writer.results.recv() {
            Ok((chosen, result)) => state.finish_save(chosen, result),
            Err(error) => state.finish_save(state.chosen, Err(error.into())),
        }
    }

    pub(super) fn reset_gestures(&mut self) {
        self.pending = Default::default();
        self.armed = Default::default();
        if let Some(state) = &mut self.assignments {
            state.recalls.fill(None);
            state.menu = None;
        }
    }

    pub(super) fn new(assignable: bool) -> Self {
        Self {
            menus_enabled: true,
            assignments: assignable.then_some(Assignments {
                chosen: [1, 2, 3, 0, 0],
                selected_slots: [None; 4],
                recalls: [None; 5],
                menu: None,
                writer: None,
            }),
            ..Self::default()
        }
    }

    pub(super) fn with_config(assignable: bool, path: Option<&Path>) -> anyhow::Result<Self> {
        let mut mixer = Self::new(assignable);
        if let (Some(state), Some(path)) = (&mut mixer.assignments, path) {
            if let Some(chosen) = load_config(path)? {
                state.chosen = chosen;
            }
            let path = path.to_owned();
            let (requests, incoming) = std::sync::mpsc::channel::<[usize; 5]>();
            let (outgoing, results) = std::sync::mpsc::channel();
            std::thread::Builder::new()
                .name("djay6-fx-config".into())
                .spawn(move || {
                    while let Ok(chosen) = incoming.recv() {
                        let result = save_config(&path, chosen);
                        if outgoing.send((chosen, result)).is_err() {
                            break;
                        }
                    }
                })
                .context("start FX config writer")?;
            state.writer = Some(ConfigWriter {
                requests,
                results,
                pending: false,
            });
        }
        Ok(mixer)
    }

    pub(super) fn menu_page(
        &self,
        side: usize,
    ) -> Option<s4mk3_hid_midi_bridge::screens::page::Page> {
        use s4mk3_hid_midi_bridge::screens::page::Page;
        let state = self.assignments.as_ref()?;
        let menu = state.menu.as_ref().filter(|menu| menu.side == side)?;
        Some(Page::FxAssignment {
            button: FX_BUTTONS[menu.button].1,
            current: Choice::LABELS[state.chosen[menu.button]],
            previous: menu
                .candidate
                .checked_sub(1)
                .map(|i| Choice::LABELS[Choice::MENU_ORDER[i]]),
            candidate: Choice::LABELS[Choice::MENU_ORDER[menu.candidate]],
            next: Choice::MENU_ORDER
                .get(menu.candidate + 1)
                .map(|&i| Choice::LABELS[i]),
        })
    }
}

impl Translator {
    pub(super) fn set_menu_availability(&mut self, active: bool) {
        let Some(mixer) = self.djay6_mixer.as_mut() else {
            return;
        };
        if mixer.menus_enabled && !active {
            self.settings.reset_gestures();
            if let Some(assignments) = &mut mixer.assignments {
                assignments.menu = None;
            }
        }
        mixer.menus_enabled = active;
    }

    pub(super) fn use_fx_menu(
        &mut self,
        controls: &[Control],
        feedback: Option<&super::feedback::FeedbackState>,
        output: &mut Vec<[u8; 3]>,
    ) -> Option<usize> {
        let state = self
            .djay6_mixer
            .as_mut()
            .and_then(|mixer| mixer.assignments.as_mut())?;
        let result = state
            .writer
            .as_mut()
            .filter(|writer| writer.pending)
            .map(|writer| writer.results.try_recv());
        match result {
            Some(Ok((chosen, result))) => {
                if result.is_ok() {
                    state.recall_reassignment(chosen, feedback, output);
                }
                state.finish_save(chosen, result);
            }
            Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => {
                state.finish_save(state.chosen, Err(anyhow::anyhow!("writer stopped")));
            }
            Some(Err(std::sync::mpsc::TryRecvError::Empty)) | None => {}
        }
        let menu = state.menu.as_mut()?;
        let side = menu.side;
        let mut confirm = false;
        let mut cancel = false;
        for control in controls {
            match *control {
                Control::Encoder(name, delta)
                    if side_name(name) == Some((side, "move_encoder")) =>
                {
                    menu.candidate = menu
                        .candidate
                        .saturating_add_signed(isize::try_from(delta).unwrap_or_default())
                        .min(Choice::ALL.len() - 1);
                }
                Control::Button(name, true)
                    if side_name(name) == Some((side, "loop_encoder_press")) =>
                {
                    confirm |= !self.held.contains_key(name);
                    self.held.entry(name).or_default();
                }
                Control::Button(name, true)
                    if side_name(name) == Some((side, "move_encoder_press")) =>
                {
                    cancel |= !self.held.contains_key(name);
                    self.held.entry(name).or_default();
                }
                _ => {}
            }
        }
        if confirm && !cancel {
            let mut chosen = state.chosen;
            chosen[menu.button] = Choice::MENU_ORDER[menu.candidate];
            if let Some(writer) = &mut state.writer {
                if writer.pending {
                    tracing::warn!("DJAY6_FX_CONFIG_SAVE_PENDING: previous assignment retained");
                } else if let Err(error) = writer.requests.send(chosen) {
                    tracing::error!(%error, "DJAY6_FX_CONFIG_SAVE_FAILED: previous assignment retained");
                } else {
                    writer.pending = true;
                }
            } else {
                state.recall_reassignment(chosen, feedback, output);
                state.chosen = chosen;
            }
        }
        if confirm || cancel {
            state.menu = None;
        }
        Some(side)
    }

    pub(super) fn djay6_led_state(&self) -> Option<super::leds::Djay6Mixer> {
        self.djay6_mixer.as_ref().map(|mixer| {
            mixer.assignments.as_ref().map_or_else(
                || super::leds::Djay6Mixer {
                    armed: mixer.armed,
                    selected_slots: None,
                    assignments: assignment_lights([1, 2, 3, 0, 0]),
                },
                |state| state.lights(mixer.armed),
            )
        })
    }

    pub(super) fn djay6_release(&mut self, name: &str, output: &mut Vec<[u8; 3]>) {
        let Some(mixer) = &mut self.djay6_mixer else {
            return;
        };
        if let Some(state) = &mut mixer.assignments {
            if let Some(index) = FX_BUTTONS.iter().position(|(input, _)| *input == name)
                && let Some((effect, false)) = state.recalls[index].take()
            {
                state.selected_slots.fill(Some(index));
                pulse(
                    Address {
                        channel: DJAY6_MIXER_CHANNEL,
                        number: effect.binding(false).number,
                    },
                    output,
                );
            }
            return;
        }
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
        if self
            .djay6_mixer
            .as_ref()
            .is_some_and(|mixer| mixer.assignments.is_some())
        {
            self.assignable_mixer_presses(controls, output);
            return;
        }
        self.fixed_mixer_presses(controls, output);
    }

    fn assignable_mixer_presses(&mut self, controls: &[Control], output: &mut Vec<[u8; 3]>) {
        let Some(mixer) = &mut self.djay6_mixer else {
            return;
        };
        let shifted = self.shifted.contains(&true);
        if let Some(state) = &mut mixer.assignments {
            for (index, (name, _)) in FX_BUTTONS.into_iter().enumerate() {
                if !pressed(controls, name) || self.held.contains_key(name) {
                    continue;
                }
                let mut addresses = Vec::new();
                if state.menu.is_none() {
                    if let Some(side) = self.shifted.iter().position(|&value| value) {
                        if mixer.menus_enabled && self.settings.side().is_none() {
                            state.recalls.fill(None);
                            state.menu = Some(Menu {
                                side,
                                button: index,
                                candidate: Choice::MENU_POSITION[state.chosen[index]],
                            });
                        }
                    } else {
                        match Choice::ALL[state.chosen[index]] {
                            Choice::Off => {}
                            Choice::Mixer(effect) => state.recalls[index] = Some((effect, false)),
                            Choice::Instant(number) => {
                                for (deck, armed) in DECK_ON.iter().zip(mixer.armed) {
                                    if armed {
                                        let address = Address {
                                            channel: deck.0.channel(),
                                            number,
                                        };
                                        output.push(address.press());
                                        addresses.push(address);
                                    }
                                }
                            }
                        }
                    }
                }
                self.held.insert(name, addresses);
            }
            for (deck, name) in DECK_ON {
                if !pressed(controls, name) || self.held.contains_key(name) {
                    continue;
                }
                self.held.insert(name, Vec::new());
                if state.menu.is_some() {
                    continue;
                }
                if shifted {
                    let armed = &mut mixer.armed[usize::from(deck.channel())];
                    *armed = !*armed;
                } else if let Some((slot, &(effect, _))) = state
                    .recalls
                    .iter()
                    .enumerate()
                    .rev()
                    .find_map(|(slot, entry)| entry.as_ref().map(|entry| (slot, entry)))
                {
                    // Preserve the held chord for other decks; suppress global on release.
                    state.selected_slots[usize::from(deck.channel())] = Some(slot);
                    pulse(
                        Address {
                            channel: deck.channel(),
                            number: effect.binding(true).number,
                        },
                        output,
                    );
                    for (_, used) in state.recalls.iter_mut().flatten() {
                        *used = true;
                    }
                } else {
                    pulse(
                        Address {
                            channel: deck.channel(),
                            number: super::catalog::MIXER_ENABLE.number,
                        },
                        output,
                    );
                }
            }
        }
    }

    fn fixed_mixer_presses(&mut self, controls: &[Control], output: &mut Vec<[u8; 3]>) {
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
