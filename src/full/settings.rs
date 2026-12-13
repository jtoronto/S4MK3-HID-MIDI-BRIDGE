use super::{
    Address, Control, Deck, Translator, catalog, feedback::FeedbackState, pulse, side_name,
};
use s4mk3_hid_midi_bridge::screens::page::{Page, SettingsPage};
use std::path::PathBuf;
use std::time::Duration;

const FAST_TURN_WINDOW: Duration = Duration::from_millis(55);
const FAST_TURN_MULTIPLIER: i32 = 4;
const SAVED_DURATION: Duration = Duration::from_millis(1100);

pub(super) const CHANNEL: u8 = 4;
pub(super) const INPUT: u8 = 30;
pub(super) const OUTPUT: u8 = 32;
pub(super) const KEY: &str = "mixer.filterResonance";

pub(super) const BUTTONS: [[(&str, Deck); 2]; 2] = [
    [
        ("left_deck_switch_a", Deck::A),
        ("left_deck_switch_c", Deck::C),
    ],
    [
        ("right_deck_switch_b", Deck::B),
        ("right_deck_switch_d", Deck::D),
    ],
];

#[derive(Default)]
pub(super) struct Settings {
    held: [[bool; 2]; 2],
    chord: [bool; 2],
    menu: Option<Menu>,
    pub(super) favorites: bool,
    preference: Option<PathBuf>,
}

struct Menu {
    side: usize,
    deck: Deck,
    level: Level,
    saved_until: Option<Duration>,
}

enum Level {
    Root {
        global: bool,
    },
    FxRow,
    DeckFx {
        favorites: bool,
    },
    Resonance {
        edit: Option<u8>,
        last_turn: Option<(Duration, i32)>,
    },
}

impl Settings {
    pub(super) fn load(preference: Option<PathBuf>) -> anyhow::Result<Self> {
        let favorites = if let Some(path) = &preference {
            match std::fs::read(path) {
                Ok(bytes) => serde_json::from_slice(&bytes)?,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
                Err(error) => return Err(error.into()),
            }
        } else {
            false
        };
        Ok(Self {
            favorites,
            preference,
            ..Self::default()
        })
    }

    pub(super) fn reset_gestures(&mut self) {
        self.menu = None;
        self.held = Default::default();
        self.chord = Default::default();
    }

    pub(super) fn side(&self) -> Option<usize> {
        self.menu.as_ref().map(|menu| menu.side)
    }

    pub(super) fn page(
        &self,
        side: usize,
        feedback: &FeedbackState,
        now: Duration,
    ) -> Option<Page> {
        let menu = self.menu.as_ref().filter(|menu| menu.side == side)?;
        Some(Page::Settings(match menu.level {
            Level::Root { .. } | Level::FxRow => SettingsPage::Root {
                deck: menu.deck.channel(),
                stems_eq: feedback.eq_mode[usize::from(menu.deck.channel())],
                global: matches!(menu.level, Level::Root { global: true }),
                fx_selected: matches!(menu.level, Level::FxRow),
                favorites: self.favorites,
            },
            Level::DeckFx { favorites } => SettingsPage::DeckFx { favorites },
            Level::Resonance { edit, .. } => SettingsPage::Resonance {
                reported: feedback.resonance,
                edit,
                saved: menu.saved_until.is_some_and(|until| now < until),
            },
        }))
    }
}

impl Translator {
    pub(super) fn settings_chords_enabled(&self) -> bool {
        self.djay6_mixer
            .as_ref()
            .is_some_and(super::djay6::Mixer::menus_enabled)
    }

    pub(super) fn settings_input(
        &mut self,
        controls: &[Control],
        feedback: Option<&FeedbackState>,
        output: &mut Vec<[u8; 3]>,
    ) -> Option<usize> {
        if !self.settings_chords_enabled() {
            return None;
        }
        let opened = self.settings_chords(controls, output);
        let menu = self.settings.menu.as_mut()?;
        let side = menu.side;
        let mut confirmed = None;
        if menu.input(
            controls,
            feedback,
            &mut self.held,
            output,
            (
                (!opened).then_some(self.jog_now),
                self.settings.favorites,
                &mut confirmed,
            ),
        ) {
            self.settings.menu = None;
        }
        if let Some(favorites) = confirmed {
            let saved = self.settings.preference.as_ref().map_or(Ok(()), |path| {
                super::djay6::write_config_atomically(
                    path,
                    if favorites { b"true" } else { b"false" },
                )
            });
            match saved {
                Ok(()) => self.settings.favorites = favorites,
                Err(error) => tracing::error!(%error, "could not save Deck FX Selection"),
            }
        }
        Some(side)
    }

    fn settings_chords(&mut self, controls: &[Control], output: &mut Vec<[u8; 3]>) -> bool {
        let mut opened = false;
        for (side, buttons) in BUTTONS.into_iter().enumerate() {
            let before = self.settings.held[side];
            let mut after = before;
            for (i, (button, _)) in buttons.into_iter().enumerate() {
                for control in controls {
                    if let Control::Button(name, down) = *control
                        && name == button
                    {
                        after[i] = down;
                    }
                }
            }
            self.settings.held[side] = after;
            if after == [true; 2] && !self.settings.chord[side] {
                self.settings.chord[side] = true;
                let fx_open = self
                    .djay6_mixer
                    .as_ref()
                    .is_some_and(|mixer| (0..2).any(|owner| mixer.menu_page(owner).is_some()));
                if self.settings.menu.is_none() && !fx_open {
                    self.settings.menu = Some(Menu {
                        side,
                        deck: self.decks[side],
                        level: Level::Root { global: false },
                        saved_until: None,
                    });
                    opened = true;
                }
            }
            if self.settings.chord[side] {
                if after == [false; 2] {
                    self.settings.chord[side] = false;
                }
            } else {
                for (i, (_, deck)) in buttons.into_iter().enumerate() {
                    if before[i] && !after[i] {
                        self.select_deck(side, deck, output);
                    }
                }
            }
        }
        opened
    }
}

impl Menu {
    fn input(
        &mut self,
        controls: &[Control],
        feedback: Option<&FeedbackState>,
        held: &mut std::collections::HashMap<&'static str, Vec<Address>>,
        output: &mut Vec<[u8; 3]>,
        (input_time, current, confirmed): (Option<Duration>, bool, &mut Option<bool>),
    ) -> bool {
        let menu = self;
        let side = menu.side;
        let mut back = false;
        let mut select = false;
        for control in controls {
            match *control {
                Control::Button(name, true) if matches!(side_name(name), Some((owner, "move_encoder_press" | "loop_encoder_press")) if owner == side) =>
                {
                    if !held.contains_key(name) && input_time.is_some() {
                        if name.ends_with("move_encoder_press") {
                            back = true;
                        } else {
                            select = true;
                        }
                    }
                    held.entry(name).or_default();
                }
                Control::Encoder(name, delta)
                    if delta != 0 && side_name(name) == Some((side, "move_encoder")) =>
                {
                    let Some(now) = input_time else { continue };
                    match &mut menu.level {
                        Level::Root { global } => {
                            let row = (i32::from(*global).saturating_add(delta)).clamp(0, 2);
                            menu.level = if row == 2 {
                                Level::FxRow
                            } else {
                                Level::Root { global: row == 1 }
                            };
                        }
                        Level::FxRow if delta < 0 => {
                            menu.level = Level::Root {
                                global: delta == -1,
                            };
                        }
                        Level::FxRow => {}
                        Level::DeckFx { favorites } => *favorites = delta > 0,
                        Level::Resonance { edit, last_turn } => {
                            menu.saved_until = None;
                            *edit = resonance_turn(
                                edit.or_else(|| feedback.and_then(|f| f.resonance)),
                                last_turn,
                                now,
                                delta,
                            );
                        }
                    }
                }
                _ => {}
            }
        }
        if back {
            menu.saved_until = None;
            match menu.level {
                Level::Root { .. } | Level::FxRow => return true,
                Level::DeckFx { .. } => menu.level = Level::FxRow,
                Level::Resonance { .. } => menu.level = Level::Root { global: true },
            }
        } else if let Some(now) = input_time.filter(|_| select) {
            match menu.level {
                Level::Root { global: false } => pulse(
                    Address {
                        channel: menu.deck.channel(),
                        number: catalog::EQ_MODE_NOTE,
                    },
                    output,
                ),
                Level::Root { global: true } => {
                    menu.level = Level::Resonance {
                        edit: None,
                        last_turn: None,
                    }
                }
                Level::FxRow => menu.level = Level::DeckFx { favorites: current },
                Level::DeckFx { favorites } => {
                    *confirmed = Some(favorites);
                    menu.level = Level::FxRow;
                }
                Level::Resonance {
                    edit: Some(value), ..
                } => {
                    output.push([0xb0 | CHANNEL, INPUT, value]);
                    menu.saved_until = Some(now + SAVED_DURATION);
                    menu.level = Level::Resonance {
                        edit: None,
                        last_turn: None,
                    };
                }
                Level::Resonance { edit: None, .. } => {}
            }
        }
        false
    }
}

fn resonance_turn(
    value: Option<u8>,
    last_turn: &mut Option<(Duration, i32)>,
    now: Duration,
    delta: i32,
) -> Option<u8> {
    let direction = delta.signum();
    let fast = last_turn.is_some_and(|(previous, prior_direction)| {
        direction == prior_direction
            && now
                .checked_sub(previous)
                .is_some_and(|elapsed| elapsed <= FAST_TURN_WINDOW)
    });
    *last_turn = Some((now, direction));
    let step = if fast {
        delta.saturating_mul(FAST_TURN_MULTIPLIER)
    } else {
        delta
    };
    u8::try_from(
        i32::from(value.unwrap_or(64))
            .saturating_add(step)
            .clamp(0, 127),
    )
    .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use Control::{Button, Encoder};

    fn drive(
        translator: &mut Translator,
        feedback: &FeedbackState,
        controls: &[Control],
    ) -> anyhow::Result<Vec<[u8; 3]>> {
        let mut output = Vec::new();
        translator.translate_with_feedback(controls, None, Some(feedback), &mut output)?;
        Ok(output)
    }

    #[test]
    fn deck_fx_selection_persists_only_after_confirmation() -> anyhow::Result<()> {
        let dir = std::env::temp_dir().join(format!("s4-deck-fx-{}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let path = dir.join("selection.json");
        let mut state = Translator {
            djay6_mixer: Some(super::super::djay6::Mixer::new(true)),
            settings: Settings::load(Some(path.clone()))?,
            ..Translator::default()
        };
        let feedback = FeedbackState::default();
        let mut send = |controls: &[Control]| -> anyhow::Result<()> {
            assert!(drive(&mut state, &feedback, controls)?.is_empty());
            Ok(())
        };
        send(&[Button(BUTTONS[0][0].0, true), Button(BUTTONS[0][1].0, true)])?;
        send(&[
            Encoder("left_move_encoder", 2),
            Button("left_loop_encoder_press", true),
        ])?;
        send(&[
            Button("left_loop_encoder_press", false),
            Encoder("left_move_encoder", 1),
        ])?;
        assert!(!path.exists());
        send(&[Button("left_loop_encoder_press", true)])?;
        assert!(state.settings.favorites);
        state.settings.reset_gestures();
        assert!(state.settings.favorites);
        assert!(Settings::load(Some(path))?.favorites);
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn chord_owns_both_buttons_without_switching_or_writing() -> anyhow::Result<()> {
        let feedback = FeedbackState::default();
        for (side, buttons) in BUTTONS.into_iter().enumerate() {
            for order in [[0, 1], [1, 0]] {
                let mut state = Translator {
                    djay6_mixer: Some(super::super::djay6::Mixer::new(true)),
                    ..Translator::default()
                };
                let expected = state.decks[side];
                for i in order {
                    assert!(
                        drive(&mut state, &feedback, &[Button(buttons[i].0, true)])?.is_empty()
                    );
                }
                for i in order.into_iter().rev() {
                    assert!(
                        drive(&mut state, &feedback, &[Button(buttons[i].0, false)])?.is_empty()
                    );
                }
                assert_eq!(state.decks[side], expected);
                assert_eq!(state.settings.side(), Some(side));
                let loop_press = ["left_loop_encoder_press", "right_loop_encoder_press"][side];
                let channel = expected.channel();
                assert_eq!(
                    drive(&mut state, &feedback, &[Button(loop_press, true)])?,
                    [
                        [0x90 | channel, catalog::EQ_MODE_NOTE, 127],
                        [0x80 | channel, catalog::EQ_MODE_NOTE, 0]
                    ]
                );
                assert_eq!(
                    state.settings.page(side, &feedback, state.jog_now),
                    Some(Page::Settings(SettingsPage::Root {
                        deck: channel,
                        stems_eq: None,
                        global: false,
                        fx_selected: false,
                        favorites: false,
                    }))
                );
            }
        }
        Ok(())
    }

    #[test]
    fn resonance_accelerates_only_rapid_turns_in_the_same_direction() -> anyhow::Result<()> {
        let mut state = Translator {
            djay6_mixer: Some(super::super::djay6::Mixer::new(true)),
            ..Translator::default()
        };
        let mut feedback = FeedbackState::default();
        feedback.resonance = Some(38);
        for controls in [
            &[Button(BUTTONS[0][0].0, true), Button(BUTTONS[0][1].0, true)][..],
            &[
                Encoder("left_move_encoder", 1),
                Button("left_loop_encoder_press", true),
            ],
            &[Button("left_loop_encoder_press", false)],
        ] {
            assert!(drive(&mut state, &feedback, controls)?.is_empty());
        }
        for (ms, delta, expected) in [(100, 1, 39), (130, 2, 47), (145, -1, 46), (220, -1, 45)] {
            state.jog_now = Duration::from_millis(ms);
            assert!(
                drive(
                    &mut state,
                    &feedback,
                    &[Encoder("left_move_encoder", delta)]
                )?
                .is_empty()
            );
            assert_eq!(
                state.settings.page(0, &feedback, state.jog_now),
                Some(Page::Settings(SettingsPage::Resonance {
                    reported: Some(38),
                    edit: Some(expected),
                    saved: false,
                }))
            );
        }
        assert_eq!(
            drive(
                &mut state,
                &feedback,
                &[Button("left_loop_encoder_press", true)]
            )?,
            [[0xb0 | CHANNEL, INPUT, 45]]
        );
        state.jog_now = Duration::from_millis(240);
        assert!(drive(&mut state, &feedback, &[Encoder("left_move_encoder", -1)])?.is_empty());
        assert_eq!(
            state.settings.page(0, &feedback, state.jog_now),
            Some(Page::Settings(SettingsPage::Resonance {
                reported: Some(38),
                edit: Some(37),
                saved: false,
            }))
        );
        Ok(())
    }

    #[test]
    fn resonance_edit_is_local_until_confirm_and_cancel_writes_nothing() -> anyhow::Result<()> {
        let mut state = Translator {
            djay6_mixer: Some(super::super::djay6::Mixer::new(true)),
            ..Translator::default()
        };
        let mut feedback = FeedbackState::default();
        for controls in [
            &[Button(BUTTONS[0][0].0, true), Button(BUTTONS[0][1].0, true)][..],
            &[
                Encoder("left_move_encoder", 1),
                Button("left_loop_encoder_press", true),
            ],
            &[
                Button("left_loop_encoder_press", false),
                Encoder("left_move_encoder", 100),
            ],
        ] {
            assert!(drive(&mut state, &feedback, controls)?.is_empty());
        }
        assert_eq!(
            drive(
                &mut state,
                &feedback,
                &[Button("left_loop_encoder_press", true)]
            )?,
            [[0xb0 | CHANNEL, INPUT, 127]]
        );
        assert_eq!(
            state.settings.page(0, &feedback, state.jog_now),
            Some(Page::Settings(SettingsPage::Resonance {
                reported: None,
                edit: None,
                saved: true,
            }))
        );
        feedback.apply(
            super::super::feedback::Message {
                status: 0xb0 | CHANNEL,
                number: OUTPUT,
                value: 127,
            },
            std::time::Duration::ZERO,
        );
        assert_eq!(
            state
                .settings
                .page(0, &feedback, SAVED_DURATION - Duration::from_millis(1)),
            Some(Page::Settings(SettingsPage::Resonance {
                reported: Some(127),
                edit: None,
                saved: true,
            }))
        );
        assert_eq!(
            state.settings.page(0, &feedback, SAVED_DURATION),
            Some(Page::Settings(SettingsPage::Resonance {
                reported: Some(127),
                edit: None,
                saved: false,
            }))
        );
        assert!(
            drive(
                &mut state,
                &feedback,
                &[
                    Encoder("left_move_encoder", -10),
                    Button("left_move_encoder_press", true)
                ]
            )?
            .is_empty()
        );
        assert_eq!(
            state.settings.page(0, &feedback, state.jog_now),
            Some(Page::Settings(SettingsPage::Root {
                deck: 0,
                stems_eq: None,
                global: true,
                fx_selected: false,
                favorites: false,
            }))
        );
        Ok(())
    }
}
