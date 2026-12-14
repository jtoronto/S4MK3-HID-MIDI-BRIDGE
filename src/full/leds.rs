//! Pure button and pad LED rendering for the full S4 MK3 profile.

use std::path::Path;

use anyhow::{Context as _, ensure};
use serde::Deserialize;

use super::catalog::PadMode;
use super::feedback::FeedbackState;
use super::tempo_pickup::Indication;

const REPORT_LEN: usize = 95;
const MIXER_ROW: usize = 4;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Color {
    Red,
    Carrot,
    Orange,
    Honey,
    Yellow,
    Lime,
    Green,
    Aqua,
    Cyan,
    Sky,
    Blue,
    Purple,
    Fuchsia,
    Magenta,
    Azalea,
    Salmon,
    White,
}

impl Color {
    /// Return this color's S4 MK3 palette base byte.
    pub const fn base(self) -> u8 {
        match self {
            Self::Red => 4,
            Self::Carrot => 8,
            Self::Orange => 12,
            Self::Honey => 16,
            Self::Yellow => 20,
            Self::Lime => 24,
            Self::Green => 28,
            Self::Aqua => 32,
            Self::Cyan => 36,
            Self::Sky => 40,
            Self::Blue => 44,
            Self::Purple => 48,
            Self::Fuchsia => 52,
            Self::Magenta => 56,
            Self::Azalea => 60,
            Self::Salmon => 64,
            Self::White => 68,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum HotcueColors {
    #[default]
    Djay,
    FixedSlots,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum InactiveDisplay {
    #[default]
    Dim,
    Dark,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum QuantizeMixed {
    #[default]
    Dim,
    Dark,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LedConfig {
    pub deck_colors: [Color; 4],
    pub stem_colors: [Color; 4],
    pub djay_pad_colors: [Color; 8],
    pub djay_white: Color,
    pub hotcue_colors: HotcueColors,
    pub fixed_hotcue_colors: [Color; 8],
    pub active_brightness: u8,
    pub inactive_brightness: u8,
    #[serde(rename = "inactive_display")]
    pub(super) _legacy_inactive_display: InactiveDisplay,
    pub palette_active_intensity: u8,
    pub palette_inactive_intensity: u8,
    pub stem_mute_bright: bool,
    pub mute_color: Color,
    #[serde(rename = "quantize_mixed")]
    pub(super) _legacy_quantize_mixed: QuantizeMixed,
    pub tempo_center_tolerance: Option<f32>,
    pub loop_enabled: bool,
    pub loop_color: Color,
    pub track_end_enabled: bool,
    pub track_end_colors: [Color; 3],
    pub chase_period_ms: u64,
    pub meter_brightness: u8,
    pub meter_gamma: f32,
    pub meter_stale_ms: u64,
}

impl Default for LedConfig {
    fn default() -> Self {
        Self {
            deck_colors: [Color::Red, Color::Blue, Color::Yellow, Color::Purple],
            stem_colors: [Color::Red, Color::Yellow, Color::Green, Color::Blue],
            // User-verified Djay hotcue correspondence, October 6, 2026.
            djay_pad_colors: [
                Color::Red,
                Color::Orange,
                Color::Blue,
                Color::Yellow,
                Color::Green,
                Color::Azalea,
                Color::Cyan,
                Color::Purple,
            ],
            // Retained fallback; white is not offered by Djay's hotcue picker.
            djay_white: Color::White,
            hotcue_colors: HotcueColors::Djay,
            fixed_hotcue_colors: [
                Color::Red,
                Color::Orange,
                Color::Yellow,
                Color::Green,
                Color::Cyan,
                Color::Blue,
                Color::Purple,
                Color::White,
            ],
            active_brightness: 127,
            inactive_brightness: 16,
            _legacy_inactive_display: InactiveDisplay::Dark,
            palette_active_intensity: 2,
            palette_inactive_intensity: 0,
            stem_mute_bright: true,
            mute_color: Color::Red,
            _legacy_quantize_mixed: QuantizeMixed::Dim,
            tempo_center_tolerance: None,
            loop_enabled: true,
            loop_color: Color::Green,
            track_end_enabled: true,
            track_end_colors: [Color::Cyan, Color::Orange, Color::Magenta],
            chase_period_ms: 2000,
            meter_brightness: 127,
            meter_gamma: 1.0,
            meter_stale_ms: 500,
        }
    }
}

impl LedConfig {
    pub fn load(path: Option<&Path>) -> anyhow::Result<Self> {
        let config = match path {
            Some(path) => {
                let source = std::fs::read(path)
                    .with_context(|| format!("read LED config {}", path.display()))?;
                serde_json::from_slice(&source)
                    .with_context(|| format!("parse LED config {}", path.display()))?
            }
            None => Self::default(),
        };
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> anyhow::Result<()> {
        ensure!(
            (1..=127).contains(&self.active_brightness),
            "active_brightness must be in 1..=127"
        );
        ensure!(
            self.inactive_brightness <= 127,
            "inactive_brightness must be at most 127"
        );
        ensure!(
            self.palette_active_intensity <= 3 && self.palette_inactive_intensity <= 3,
            "palette intensities must be in 0..=3"
        );
        if let Some(tolerance) = self.tempo_center_tolerance {
            ensure!(
                tolerance.is_finite() && (0.0..=0.1).contains(&tolerance) && tolerance > 0.0,
                "tempo_center_tolerance must be finite and in (0, 0.1]"
            );
        }
        ensure!(
            (250..=10000).contains(&self.chase_period_ms),
            "chase_period_ms must be in 250..=10000"
        );
        ensure!(
            matches!(self.meter_brightness, 0 | 125 | 127),
            "meter_brightness must be 0, 125 (dim), or 127 (bright)"
        );
        ensure!(
            self.meter_gamma.is_finite() && (0.1..=5.0).contains(&self.meter_gamma),
            "meter_gamma must be finite and in 0.1..=5"
        );
        ensure!(
            (100..=5000).contains(&self.meter_stale_ms),
            "meter_stale_ms must be in 100..=5000"
        );
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Djay6Mixer {
    pub(super) armed: [bool; 4],
    pub(super) assignments: [Option<FxButtonLight>; 5],
    pub(super) selected_slots: Option<[Option<usize>; 4]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FxButtonLight {
    Mixer(super::catalog::MixerEffect),
    Instant,
}

const MIXER_SLOT_COLORS: [Color; 5] = [
    Color::Cyan,
    Color::Red,
    Color::Green,
    Color::Yellow,
    Color::Blue,
];

impl Djay6Mixer {
    pub(super) fn confirmed_slot(&self, feedback: &FeedbackState, deck: usize) -> Option<usize> {
        let selected = self.selected_slots?;
        let assignment = Some(FxButtonLight::Mixer(feedback.mixer_effect(deck)?));
        selected[deck]
            .filter(|slot| self.assignments[*slot] == assignment)
            .or_else(|| {
                self.assignments
                    .iter()
                    .position(|entry| *entry == assignment)
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalState {
    /// Zero-based deck index: A=0, B=1, C=2, D=3.
    pub decks: [usize; 2],
    pub shifted: [bool; 2],
    pub pads: [PadMode; 2],
    /// Zero-based deck targeted by each FX strip.
    pub fx: [u8; 2],
    /// Independently armed Instant FX targets, A-D.
    pub quick: [bool; 4],
    pub vinyl: [bool; 2],
    pub motor_enabled: [bool; 2],
    /// Physical wheel phase in native ring units, independent of deck/playback state.
    pub ring_positions: [u16; 2],
    pub ring_counters: [Option<u32>; 2],
    /// Original logical owner of each physical wheel's Scratch movement.
    pub scratch_decks: [Option<usize>; 2],
    pub grid: [bool; 2],
    /// side * 5 + REC, library view, playlist, star, preview; index 10 is filter.
    pub held: [bool; 11],
    /// Physical tempo-fader positions normalized to 0.0..=1.0.
    pub tempo: [Option<f32>; 2],
    pub(super) tempo_indication: [Indication; 2],
    /// Jump-size selection belongs to logical decks, not physical sides.
    pub move_selecting: [bool; 4],
    pub eq_selecting: bool,
    pub(super) djay6_mixer: Option<Djay6Mixer>,
    pub(super) stem_fx_slot: [Option<u8>; 2],
    /// Parameter knobs 1-3 and dry/wet, by physical FX strip.
    pub fx_positions: [[Option<u8>; 4]; 2],
    /// Per-slot acquisition gates, by physical FX strip.
    pub fx_acquired: [[bool; 6]; 4],
}

impl Default for LocalState {
    fn default() -> Self {
        Self {
            decks: [0, 1],
            shifted: [false; 2],
            pads: [PadMode::Hotcue; 2],
            fx: [1, 2],
            quick: [true, false, false, false],
            vinyl: [true; 2],
            motor_enabled: [false; 2],
            ring_positions: [0; 2],
            ring_counters: [None; 2],
            scratch_decks: [None; 2],
            grid: [false; 2],
            held: [false; 11],
            tempo: [None; 2],
            tempo_indication: [Indication::Off; 2],
            move_selecting: [false; 4],
            eq_selecting: false,
            djay6_mixer: None,
            stem_fx_slot: [None; 2],
            fx_positions: [[None; 4]; 2],
            fx_acquired: [[false; 6]; 4],
        }
    }
}

/// Some(true) is mismatched, Some(false) matched, None lacks actual state.
pub fn fx_pickup(
    feedback: &FeedbackState,
    local: &LocalState,
    side: usize,
    deck: usize,
) -> [Option<bool>; 4] {
    let values = &feedback.fx_values[deck];
    std::array::from_fn(|knob| {
        let physical = local.fx_positions[side][knob]?;
        if knob < 3 {
            let value = values[knob]?;
            return Some(!local.fx_acquired[deck][knob] && value.abs_diff(physical) > 1);
        }
        if (3..6).any(|slot| {
            !local.fx_acquired[deck][slot]
                && values[slot].is_some_and(|value| value.abs_diff(physical) > 1)
        }) {
            Some(true)
        } else if values[3..].iter().all(Option::is_some) {
            Some(false)
        } else {
            None
        }
    })
}

/// Render the complete `0x80` buttons report without mutating cached state.
pub fn render_buttons(
    config: &LedConfig,
    feedback: &FeedbackState,
    local: &LocalState,
) -> [u8; REPORT_LEN] {
    let mut renderer = ButtonRenderer {
        config,
        feedback,
        local,
        report: [0; REPORT_LEN],
    };
    renderer.report[0] = 0x80;
    for side in 0..2 {
        renderer.deck_lights(side);
        renderer.momentary_lights(side);
        renderer.pads(side);
        renderer.fx_strip(side);
    }
    renderer.mixer();
    renderer.report
}

struct ButtonRenderer<'a> {
    config: &'a LedConfig,
    feedback: &'a FeedbackState,
    local: &'a LocalState,
    report: [u8; REPORT_LEN],
}

impl ButtonRenderer<'_> {
    const fn set(&mut self, offset: usize, value: u8) {
        self.report[offset + 1] = value;
    }

    const fn palette(&self, color: Color, active: bool) -> u8 {
        let intensity = if active {
            self.config.palette_active_intensity
        } else {
            match color {
                Color::White => self.config.palette_inactive_intensity,
                _ => self.config.palette_inactive_intensity.saturating_sub(1),
            }
        };
        color.base() + intensity
    }

    fn state_palette(&self, color: Color, value: Option<u8>) -> u8 {
        value.map_or(0, |value| self.palette(color, value != 0))
    }

    fn deck_lights(&mut self, side: usize) {
        let deck = self.local.decks[side];
        let color = self.config.deck_colors[deck];
        for (offsets, note, color) in [
            ([8, 31], 1, Color::Orange),
            ([14, 37], 2, color),
            ([15, 38], 8, color),
        ] {
            self.set(
                offsets[side],
                self.state_palette(color, self.feedback.notes[deck][note]),
            );
        }
        for (offsets, note) in [([55, 66], 0), ([60, 71], 3), ([61, 72], 4)] {
            let state = self.feedback.notes[deck][note];
            let play_trough = note == 0
                && state == Some(0)
                && self.feedback.playing[deck] == Some(false)
                && self.config.palette_active_intensity == self.config.palette_inactive_intensity;
            self.set(
                offsets[side],
                if play_trough {
                    0
                } else {
                    self.state_palette(Color::White, state)
                },
            );
        }
        for (offsets, mode, color) in [
            (
                [9, 32],
                PadMode::Hotcue,
                self.hotcue_color(side, deck, color),
            ),
            ([57, 68], PadMode::Samples, Color::Cyan),
            (
                [10, 33],
                PadMode::Stems,
                if self.local.stem_fx_slot[side].is_some() {
                    Color::Purple
                } else {
                    Color::Green
                },
            ),
        ] {
            self.set(
                offsets[side],
                self.palette(color, self.local.pads[side] == mode),
            );
        }
        // The physical MUTE lamps are white-only; the hue bits cannot make them cyan.
        let mute = match self.feedback.mute_fx {
            Some(true) => self.palette(Color::White, true),
            Some(false) => self.palette(Color::White, false),
            None => 0,
        };
        self.set([58, 69][side], mute);
        for slot in 0..2 {
            let selected = [[0, 2], [1, 3]][side][slot];
            self.set(
                [[12, 13], [35, 36]][side][slot],
                self.palette(self.config.deck_colors[selected], deck == selected),
            );
        }
        self.set(
            [16, 39][side],
            self.palette(
                if self.local.vinyl[side] {
                    Color::Red
                } else {
                    Color::Blue
                },
                true,
            ),
        );
        self.set(
            [17, 40][side],
            self.palette(Color::Red, self.local.motor_enabled[side]),
        );
        self.set(
            [59, 70][side],
            self.palette(Color::White, self.local.shifted[side]),
        );
        self.set(
            [18, 41][side],
            self.palette(Color::White, self.local.grid[side]),
        );
        let detent = match self.local.tempo_indication[side] {
            Indication::Mismatch(_) => Some(Color::Red),
            Indication::Center => Some(Color::Blue),
            Indication::Off => self
                .config
                .tempo_center_tolerance
                .zip(self.local.tempo[side])
                .filter(|(tolerance, position)| (position - 0.5).abs() <= *tolerance)
                .map(|_| Color::White),
        };
        if let Some(color) = detent {
            self.set([11, 34][side], self.palette(color, true));
        }
    }

    fn hotcue_color(&self, side: usize, deck: usize, fallback: Color) -> Color {
        if self.local.djay6_mixer.is_none() || self.local.pads[side] != PadMode::Hotcue {
            return fallback;
        }
        match self.feedback.magic_cue[deck] {
            Some(true) => Color::Cyan,
            Some(false) => Color::White,
            None => fallback,
        }
    }

    fn momentary_lights(&mut self, side: usize) {
        for slot in 0..5 {
            let offset = [[56, 19, 20, 21, 22], [67, 42, 43, 44, 45]][side][slot];
            self.set(
                offset,
                self.palette(Color::White, self.local.held[side * 5 + slot]),
            );
        }
    }

    fn pads(&mut self, side: usize) {
        let deck = self.local.decks[side];
        if let Some(slot) = self.local.stem_fx_slot[side] {
            let routing = self.feedback.stem_fx[deck];
            let flags = routing.routes[usize::from(slot)];
            let count = routing.layout().unwrap_or(0);
            for pad in 0..8 {
                let value = match pad {
                    0..=3 if pad < count => {
                        self.state_palette(Color::Purple, flags[pad + 1].map(u8::from))
                    }
                    4..=6 => self.palette(Color::White, pad - 4 == usize::from(slot)),
                    7 if count != 0 => self.state_palette(Color::Purple, flags[0].map(u8::from)),
                    _ => 0,
                };
                self.set([0, 23][side] + pad, value);
            }
            return;
        }
        let mode = self.local.pads[side];
        for pad in 0..8 {
            let note = match mode {
                PadMode::Hotcue => 40,
                PadMode::Samples => 48,
                PadMode::Stems => 56,
            } + pad;
            let value = self.feedback.notes[deck][note];
            let rendered = match mode {
                PadMode::Hotcue => cue_color(self.config, pad, value),
                PadMode::Samples => self.state_palette(Color::Cyan, value),
                PadMode::Stems => value.map_or(0, |raw| {
                    let stem = self.config.stem_colors[pad % 4];
                    let active = if pad < 4 {
                        (raw != 0) == self.config.stem_mute_bright
                    } else {
                        raw != 0
                    };
                    let color = if pad < 4 && raw != 0 && active {
                        self.config.mute_color
                    } else {
                        stem
                    };
                    self.palette(color, active)
                }),
            };
            self.set([0, 23][side] + pad, rendered);
        }
    }

    fn fx_strip(&mut self, side: usize) {
        for effect in 0..4 {
            let states = (0..4)
                .filter(|&deck| self.local.fx[side] & (1 << deck) != 0)
                .filter_map(|deck| {
                    self.feedback.notes[deck][32 + effect].map(|value| (deck, value))
                });
            let state = states
                .clone()
                .find(|&(_, value)| value != 0)
                .or_else(|| states.into_iter().next());
            self.set(
                [62, 73][side] + effect,
                state.map_or(0, |(deck, value)| {
                    self.palette(self.config.deck_colors[deck], value != 0)
                }),
            );
        }
    }

    fn mixer(&mut self) {
        for channel in 0..4 {
            self.set(
                77 + channel * 4,
                self.state_palette(Color::White, self.feedback.notes[MIXER_ROW][channel]),
            );
            self.set(
                78 + channel * 4,
                self.palette(Color::White, self.local.fx[0] & (1 << channel) != 0),
            );
            self.set(
                79 + channel * 4,
                self.palette(Color::White, self.local.fx[1] & (1 << channel) != 0),
            );
            let ext = if self.feedback.thru[channel] == Some(true) {
                self.palette(Color::White, true)
            } else {
                0
            };
            self.set(80 + channel * 4, ext);
            let quick = if let Some(mixer) = self.local.djay6_mixer {
                if self.local.shifted.contains(&true) {
                    if mixer.armed[channel] {
                        self.palette(Color::Orange, true)
                    } else {
                        self.palette(Color::White, false)
                    }
                } else if mixer.selected_slots.is_some()
                    && self.feedback.active_instant_fx(channel).is_some()
                {
                    self.palette(Color::Orange, true)
                } else {
                    mixer
                        .confirmed_slot(self.feedback, channel)
                        .zip(self.feedback.mixer_enabled[channel])
                        .map_or(0, |(slot, enabled)| {
                            self.palette(MIXER_SLOT_COLORS[slot], enabled)
                        })
                }
            } else if let Some(effect) = self.feedback.active_instant_fx(channel) {
                self.palette(
                    [Color::Red, Color::Green, Color::Blue, Color::Yellow][effect],
                    true,
                )
            } else {
                self.feedback.eq_mode[channel].map_or(0, |neural| {
                    let color = if neural { Color::Cyan } else { Color::White };
                    self.palette(color, self.local.quick[channel])
                })
            };
            self.set(46 + channel, quick);
        }
        self.mixer_effect_buttons();
        let values: [Option<u8>; 4] = std::array::from_fn(|deck| self.feedback.notes[deck][15]);
        let quantize = if values.iter().any(Option::is_none) {
            0
        } else if values
            .iter()
            .all(|value| value.is_some_and(|value| value != 0))
        {
            self.palette(Color::White, true)
        } else {
            self.palette(Color::White, false)
        };
        self.set(93, quantize);
    }

    fn mixer_effect_buttons(&mut self) {
        if let Some(mixer) = self.local.djay6_mixer {
            for (index, (assignment, color)) in mixer
                .assignments
                .into_iter()
                .zip(MIXER_SLOT_COLORS)
                .enumerate()
            {
                let light = match assignment {
                    Some(FxButtonLight::Mixer(_)) => self.palette(
                        color,
                        (0..4).all(|deck| mixer.confirmed_slot(self.feedback, deck) == Some(index)),
                    ),
                    Some(FxButtonLight::Instant) => self.palette(Color::Orange, true),
                    None => 0,
                };
                self.set(if index == 0 { 54 } else { 49 + index }, light);
            }
            return;
        }
        for effect in 0..4 {
            let color = [Color::Red, Color::Green, Color::Blue, Color::Yellow][effect];
            let mut state = None;
            let mut unknown = false;
            for deck in 0..4 {
                if self.local.quick[deck] {
                    match self.feedback.notes[deck][16 + effect] {
                        Some(value) if value != 0 => {
                            state = Some(value);
                            break;
                        }
                        Some(0) => state = Some(0),
                        _ => unknown = true,
                    }
                }
            }
            self.set(
                50 + effect,
                self.state_palette(
                    color,
                    if unknown && state == Some(0) {
                        None
                    } else {
                        state
                    },
                ),
            );
        }
        self.set(54, self.palette(Color::Cyan, false));
    }
}

fn cue_color(config: &LedConfig, pad: usize, value: Option<u8>) -> u8 {
    let Some(token) = value else {
        return 0;
    };
    if token == 0 {
        return 0;
    }
    if config.hotcue_colors == HotcueColors::FixedSlots {
        return config.fixed_hotcue_colors.get(pad).map_or(0, |color| {
            color.base().saturating_add(config.palette_active_intensity)
        });
    }
    match token {
        1..=8 => config
            .djay_pad_colors
            .get(usize::from(token - 1))
            .map_or(0, |color| {
                color.base().saturating_add(config.palette_active_intensity)
            }),
        9 => config
            .djay_white
            .base()
            .saturating_add(config.palette_active_intensity),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magic_cue_hotcue_lamp_follows_confirmed_bank_of_focused_deck() {
        use super::super::{catalog::DJAY6_MAGIC_CC, feedback::Decoder};

        let config = LedConfig::default();
        let bright = |color: Color| color.base() + config.palette_active_intensity;
        let mut local = super::super::Translator {
            djay6_mixer: Some(super::super::djay6::Mixer::new(true)),
            ..super::super::Translator::default()
        }
        .local_led_state();
        let mut feedback = FeedbackState::default();
        let mut decoder = Decoder::default();
        let lamps = |feedback: &FeedbackState, local: &LocalState| {
            let report = render_buttons(&config, feedback, local);
            [report[10], report[33]]
        };
        assert_eq!(
            lamps(&feedback, &local),
            [bright(config.deck_colors[0]), bright(config.deck_colors[1])]
        );

        for (deck, value) in [(0, 127), (1, 0), (2, 0)] {
            decoder.feed(&[0xb0 | deck, DJAY6_MAGIC_CC, value], |message| {
                feedback.apply(message, std::time::Duration::ZERO);
            });
        }
        assert_eq!(
            lamps(&feedback, &local),
            [bright(Color::Cyan), bright(Color::White)]
        );
        local.decks[0] = 2;
        assert_eq!(lamps(&feedback, &local)[0], bright(Color::White));
        decoder.feed(&[0xb2, DJAY6_MAGIC_CC, 127, DJAY6_MAGIC_CC, 1], |message| {
            feedback.apply(message, std::time::Duration::ZERO);
        });
        assert_eq!(lamps(&feedback, &local)[0], bright(Color::Cyan));
        local.pads[0] = PadMode::Stems;
        let outside_hotcue = lamps(&feedback, &local);
        local.djay6_mixer = None;
        assert_eq!(lamps(&feedback, &local)[0], outside_hotcue[0]);
        local.pads[0] = PadMode::Hotcue;
        assert_eq!(
            lamps(&feedback, &local),
            [bright(config.deck_colors[2]), bright(config.deck_colors[1])]
        );
    }

    #[test]
    fn ext_lamps_follow_only_actual_thru_feedback_on_their_fixed_channels() {
        for inactive in [InactiveDisplay::Dim, InactiveDisplay::Dark] {
            // Given unrelated deck/FX selections and visible idle lamps.
            let config = LedConfig {
                active_brightness: 64,
                inactive_brightness: 50,
                palette_active_intensity: 2,
                _legacy_inactive_display: inactive,
                ..config()
            };
            let local = LocalState {
                decks: [2, 3],
                fx: [8, 4],
                quick: [false, true, false, false],
                ..LocalState::default()
            };
            let mut feedback = feedback();
            let mut decoder = super::super::feedback::Decoder::default();
            let mut expected = [0; 4];
            let report = render_buttons(&config, &feedback, &local);
            assert_eq!([report[81], report[85], report[89], report[93]], expected);
            for deck in 0_u8..4 {
                // When one deck receives real positive/negative THRU output.
                for value in [127, 0] {
                    decoder.feed(
                        &[0xb0 | deck, super::super::catalog::EXT_THRU_CC, value],
                        |message| {
                            feedback.apply(message, std::time::Duration::ZERO);
                        },
                    );
                    expected[usize::from(deck)] = if value == 0 { 0 } else { 0x46 };
                    // Then only that physical EXT lamp changes; known-off stays dark.
                    let report = render_buttons(&config, &feedback, &local);
                    assert_eq!([report[81], report[85], report[89], report[93]], expected);
                }
            }
        }
    }

    #[test]
    fn fx_pickup_uses_actual_target_and_keeps_partial_wet_feedback_unknown() {
        // Given physical positions and independently received per-deck FX values.
        let mut local = LocalState {
            fx_positions: [[Some(64); 4]; 2],
            ..LocalState::default()
        };
        let mut feedback = FeedbackState::default();
        super::super::feedback::Decoder::default().feed(
            &[0xb0, 32, 63, 33, 66, 34, 64, 35, 64, 36, 65],
            |message| {
                feedback.apply(message, std::time::Duration::ZERO);
            },
        );
        // When comparison covers matching tolerance, mismatch and incomplete state.
        assert_eq!(
            fx_pickup(&feedback, &local, 0, 0),
            [Some(false), Some(true), Some(false), None]
        );
        // Acquired controls stay clear while their own feedback echoes lag.
        local.fx_acquired[0][1] = true;
        assert_eq!(
            fx_pickup(&feedback, &local, 0, 0),
            [Some(false), Some(false), Some(false), None]
        );
        feedback.fx_values[0][5] = Some(64);
        assert_eq!(fx_pickup(&feedback, &local, 0, 0)[3], Some(false));
        feedback.fx_values[0][4] = Some(0);
        feedback.fx_values[0][5] = None;
        assert_eq!(fx_pickup(&feedback, &local, 0, 0)[3], Some(true));
        // Then retargeting uses the new deck, never the old matching values.
        local.fx[0] = 4;
        assert_eq!(fx_pickup(&feedback, &local, 0, 2), [None; 4]);
        local.fx[1] = 1;
        local.fx_acquired[0][1] = false;
        assert_eq!(fx_pickup(&feedback, &local, 1, 0)[1], Some(true));
    }

    fn feedback() -> FeedbackState {
        FeedbackState::default()
    }

    fn config() -> LedConfig {
        LedConfig::default()
    }

    #[test]
    fn fixed_color_lamps_encode_mode_and_modifier_intensity() -> anyhow::Result<()> {
        // Given the user's saved brightness levels and C/D selected on the two sides.
        let config = LedConfig {
            active_brightness: 127,
            inactive_brightness: 50,
            ..config()
        };
        for (active, expected, idle, colored_idle) in [
            (false, 0x44, 0, 0x04),
            (false, 0x45, 1, 0x04),
            (false, 0x46, 2, 0x05),
            (false, 0x47, 3, 0x06),
            (true, 0x46, 0, 0x04),
        ] {
            let config = LedConfig {
                palette_inactive_intensity: idle,
                ..config.clone()
            };
            let mut local = LocalState {
                decks: [2, 3],
                shifted: [active; 2],
                ..LocalState::default()
            };
            let mut feedback = feedback();
            let mut decoder = super::super::feedback::Decoder::default();
            for deck in local.decks {
                for note in [0, 3, 4] {
                    decoder.feed(
                        &[
                            0x90 | u8::try_from(deck)?,
                            note,
                            if active { 127 } else { 0 },
                        ],
                        |message| {
                            feedback.apply(message, std::time::Duration::ZERO);
                        },
                    );
                }
            }
            // When real feedback and physical Shift state reach the native report renderer.
            let report = render_buttons(&config, &feedback, &local);
            // Then fixed-color Play/Shift/REV/FLX use NI white-base intensity bytes,
            // not raw MIDI-like brightness values that obscure the mode distinction.
            for offset in [55, 59, 60, 61, 66, 70, 71, 72] {
                assert_eq!(report[1 + offset], expected, "lamp payload offset {offset}");
            }
            assert_eq!(report[1 + 16], Color::Red.base() + 2);
            assert_eq!(report[1 + 39], Color::Red.base() + 2);
            assert_eq!(report[1 + 17], colored_idle);
            assert_eq!(report[1 + 40], colored_idle);
            // Selecting decks without feedback cannot inherit C/D's REV or FLX state.
            local.decks = [0, 1];
            let unknown = render_buttons(&config, &feedback, &local);
            for offset in [60, 61, 71, 72] {
                assert_eq!(unknown[1 + offset], 0);
            }
        }
        Ok(())
    }

    #[test]
    fn jog_vinyl_and_turntable_motor_lamps_are_independent() {
        let config = LedConfig::default();
        let mut local = LocalState::default();
        let inactive = render_buttons(&config, &FeedbackState::default(), &local);
        assert_eq!(inactive[17], Color::Red.base() + 2);
        assert_eq!(inactive[40], Color::Red.base() + 2);
        assert_eq!(inactive[18], Color::Red.base());
        assert_eq!(inactive[41], Color::Red.base());

        local.motor_enabled = [true, true];
        let report = render_buttons(&config, &FeedbackState::default(), &local);
        assert_eq!(report[17], Color::Red.base() + 2);
        assert_eq!(report[40], Color::Red.base() + 2);
        assert_eq!(report[18], Color::Red.base() + 2);
        assert_eq!(report[41], Color::Red.base() + 2);

        local.vinyl = [false, false];
        let report = render_buttons(&config, &FeedbackState::default(), &local);
        assert_eq!(report[17], Color::Blue.base() + 2);
        assert_eq!(report[40], Color::Blue.base() + 2);
        assert_eq!(report[18], Color::Red.base() + 2);
        assert_eq!(report[41], Color::Red.base() + 2);
    }

    #[test]
    fn known_off_software_state_uses_idle_backlight_but_unknown_stays_dark() {
        let mut feedback = feedback();
        let mut local = LocalState::default();
        feedback.notes[0][0] = Some(0);
        let report = render_buttons(&config(), &feedback, &local);
        assert_eq!(report[1 + 55], 0x44);
        assert_eq!(report[1 + 66], 0);

        local.pads[0] = PadMode::Samples;
        feedback.notes[0][48] = Some(0);
        let report = render_buttons(&config(), &feedback, &local);
        assert_eq!(report[1], Color::Cyan.base());
        assert_eq!(report[2], 0);
    }

    #[test]
    fn hidden_deck_selection_uses_its_cached_feedback() {
        let mut feedback = feedback();
        feedback.notes[2][0] = Some(127);
        let mut local = LocalState::default();
        local.decks[0] = 2;
        let report = render_buttons(&config(), &feedback, &local);
        assert_eq!(report[1 + 55], 0x46);
        assert_eq!(report[1 + 12], Color::Red.base());
        assert_eq!(report[1 + 13], Color::Yellow.base() + 2);
    }

    #[test]
    fn hotcue_tokens_and_unrecognized_token_render_without_guessing() {
        let mut feedback = feedback();
        feedback.notes[0][40] = Some(1);
        feedback.notes[0][41] = Some(9);
        feedback.notes[0][42] = Some(127);
        let report = render_buttons(&config(), &feedback, &LocalState::default());
        assert_eq!(report[1], Color::Red.base() + 2);
        assert_eq!(report[2], Color::White.base() + 2);
        assert_eq!(report[3], 0);
    }

    #[test]
    fn calibrated_hotcue_tokens_render_identically_with_builtin_and_bundled_defaults()
    -> anyhow::Result<()> {
        // Given the shipped JSON and the independent built-in defaults.
        let bundled: LedConfig =
            serde_json::from_str(include_str!("../../examples/led-config.json"))?;
        bundled.validate()?;
        // When Djay's eight selectable tokens pass through the real decoder and renderer.
        for config in [config(), bundled] {
            let mut feedback = feedback();
            let mut decoder = super::super::feedback::Decoder::default();
            for token in 1_u8..=8 {
                decoder.feed(&[0x90, 39 + token, token], |message| {
                    feedback.apply(message, std::time::Duration::ZERO);
                });
            }
            let report = render_buttons(&config, &feedback, &LocalState::default());
            // Then the physical pad bytes match the calibrated palette at active intensity 2.
            assert_eq!(&report[1..=8], &[6, 14, 46, 22, 30, 62, 38, 50]);
        }
        Ok(())
    }

    #[test]
    fn fixed_slot_override_and_pad_layers_use_their_own_cached_state() {
        let mut feedback = feedback();
        feedback.notes[0][40] = Some(6);
        feedback.notes[0][48] = Some(127);
        feedback.notes[0][56] = Some(127);
        let mut local = LocalState::default();
        local.pads[0] = PadMode::Samples;
        let report = render_buttons(&config(), &feedback, &local);
        assert_eq!(report[1], Color::Cyan.base() + 2);

        local.pads[0] = PadMode::Stems;
        let report = render_buttons(&config(), &feedback, &local);
        assert_eq!(report[1], Color::Red.base() + 2);
        assert_eq!(report[1 + 10], Color::Green.base() + 2);
        assert_eq!(report[1 + 58], 0);

        let mut fixed = config();
        fixed.hotcue_colors = HotcueColors::FixedSlots;
        fixed.fixed_hotcue_colors[0] = Color::Yellow;
        local.pads[0] = PadMode::Hotcue;
        let report = render_buttons(&fixed, &feedback, &local);
        assert_eq!(report[1], Color::Yellow.base() + 2);
    }

    #[test]
    fn tempo_detent_filters_delayed_feedback_and_marks_the_synced_center() {
        use std::time::Duration;

        use super::super::{Deck, Translator, feedback::Decoder};

        let config = config();
        let mut translator = Translator {
            decks: [Deck::C, Deck::D],
            ..Translator::default()
        };
        let mut feedback = FeedbackState::default();
        let mut decoder = Decoder::default();
        let red = Color::Red.base() + config.palette_active_intensity;
        let blue = Color::Blue.base() + config.palette_active_intensity;
        for (ms, cc, wire, expected) in [
            (
                0,
                61_u8,
                &[0x96, 2, 127, 0xb2, 113, 64, 0xb3, 113, 127][..],
                blue,
            ),
            (5, 66, &[][..], blue),
            (10, 72, &[][..], 0),
            (12, 80, &[0xb2, 113, 72][..], 0),
            (14, 91, &[0xb2, 113, 80][..], 0),
            (16, 91, &[0xb2, 113, 91][..], 0),
            (100, 91, &[][..], 0),
            (105, 91, &[0xb2, 113, 127][..], 0),
            (179, 91, &[][..], 0),
            (180, 91, &[][..], red),
            (182, 64, &[][..], red), // At the detent, but software is not centered.
            (185, 64, &[0xb2, 113, 64][..], blue),
        ] {
            let now = Duration::from_millis(ms);
            decoder.feed(wire, |message| {
                feedback.apply(message, now);
            });
            translator.tempos = [Some(f32::from(cc) / 127.0), Some(0.5)];
            translator.update_tempo_pickup(&feedback, now);
            let report = render_buttons(&config, &feedback, &translator.local_led_state());
            assert_eq!([report[12], report[35]], [expected, 0], "at {ms} ms");
        }
    }

    #[test]
    fn both_mute_leds_follow_global_djay_feedback_in_different_pad_modes() {
        let config = config();
        let dim_white = Color::White.base() + config.palette_inactive_intensity;
        let bright_white = Color::White.base() + config.palette_active_intensity;
        let mut feedback = FeedbackState::default();
        let mut decoder = super::super::feedback::Decoder::default();
        let local = LocalState {
            decks: [2, 3],
            pads: [PadMode::Stems, PadMode::Samples],
            ..LocalState::default()
        };
        let render = |feedback: &FeedbackState, local: &LocalState| {
            let report = render_buttons(&config, feedback, local);
            [report[1 + 58], report[1 + 69]]
        };
        assert_eq!(render(&feedback, &local), [0; 2]);
        for (bytes, expected) in [
            ([0x94, 4, 127], 0),
            ([0xb6, 9, 0], dim_white),
            ([0xb6, 9, 127], bright_white),
            ([0xb0, 9, 0], bright_white),
            ([0xb6, 9, 0], dim_white),
        ] {
            decoder.feed(&bytes, |message| {
                feedback.apply(message, std::time::Duration::ZERO);
            });
            assert_eq!(render(&feedback, &local), [expected; 2]);
        }
    }

    #[test]
    fn fx_leds_follow_their_target_instead_of_the_displayed_deck() {
        let mut feedback = feedback();
        feedback.notes[2][32] = Some(127);
        feedback.notes[0][32] = Some(0);
        let mut local = LocalState::default();
        local.decks[0] = 0;
        local.fx[0] = 5;
        let report = render_buttons(&config(), &feedback, &local);
        assert_eq!(report[1 + 62], Color::Yellow.base() + 2);
    }

    #[test]
    fn quick_on_mode_and_arming_follow_received_eq_feedback() {
        // Given all four known EQ modes and dark inactive preferences.
        let config = LedConfig {
            _legacy_inactive_display: InactiveDisplay::Dark,
            ..LedConfig::default()
        };
        let mut feedback = feedback();
        feedback.eq_mode = [Some(false), Some(true), Some(false), Some(true)];
        for quick in [
            [true, false, false, false],
            [true, false, true, false],
            [false; 4],
            [true; 4],
        ] {
            let local = LocalState {
                quick,
                ..LocalState::default()
            };
            // When the four ON lamps are rendered.
            let report = render_buttons(&config, &feedback, &local);
            // Then each uses its mode color with brightness indicating FX arming.
            for deck in 0..4 {
                let color = if deck % 2 == 0 {
                    Color::White
                } else {
                    Color::Cyan
                };
                assert_eq!(
                    report[47 + deck],
                    color.base()
                        + if quick[deck] {
                            config.palette_active_intensity
                        } else {
                            config.palette_inactive_intensity
                        }
                );
            }
        }
    }

    #[test]
    fn djay6_mixer_slot_lamps_follow_readback_and_deck_enable() {
        use super::super::{catalog::MixerEffect, feedback::Message};
        let config = config();
        let mut feedback = feedback();
        let local = LocalState {
            djay6_mixer: Some(Djay6Mixer {
                armed: [false; 4],
                selected_slots: Some([None, Some(3), None, None]),
                assignments: [
                    Some(FxButtonLight::Mixer(MixerEffect::Filter)),
                    Some(FxButtonLight::Mixer(MixerEffect::Echo)),
                    Some(FxButtonLight::Mixer(MixerEffect::Reverb)),
                    Some(FxButtonLight::Mixer(MixerEffect::Echo)),
                    None,
                ],
            }),
            ..LocalState::default()
        };
        for (channel, cc, value) in [
            (0, 41, 127),
            (0, 39, 127),
            (1, 41, 127),
            (1, 39, 0),
            (2, 42, 127),
            (3, 39, 127),
        ] {
            feedback.apply(
                Message {
                    status: 0xb0 | channel,
                    number: cc,
                    value,
                },
                std::time::Duration::ZERO,
            );
        }
        let report = render_buttons(&config, &feedback, &local);
        assert_eq!(
            report[47..51],
            [
                Color::Red.base() + config.palette_active_intensity,
                Color::Yellow.base() + config.palette_inactive_intensity,
                0,
                0,
            ]
        );
        for message in [
            Message {
                status: 0xb0,
                number: 41,
                value: 0,
            },
            Message {
                status: 0xb1,
                number: 41,
                value: 0,
            },
            Message {
                status: 0xb0,
                number: 42,
                value: 127,
            },
            Message {
                status: 0xb1,
                number: 42,
                value: 127,
            },
            Message {
                status: 0xb3,
                number: 42,
                value: 127,
            },
        ] {
            feedback.apply(message, std::time::Duration::ZERO);
        }
        let report = render_buttons(&config, &feedback, &local);
        assert_eq!(
            report[52],
            Color::Green.base() + config.palette_active_intensity
        );
        assert_eq!(
            report[47],
            Color::Green.base() + config.palette_active_intensity
        );
        assert_eq!(
            report[48],
            Color::Green.base() + config.palette_inactive_intensity
        );
    }

    #[test]
    fn djay6_shift_shows_deck_arming_and_orange_marks_instant_assignments() {
        let config = config();
        let feedback = feedback();
        let mut local = LocalState {
            djay6_mixer: Some(Djay6Mixer {
                armed: [true, false, true, false],
                selected_slots: Some([None; 4]),
                assignments: [
                    Some(FxButtonLight::Mixer(
                        super::super::catalog::MixerEffect::Filter,
                    )),
                    Some(FxButtonLight::Mixer(
                        super::super::catalog::MixerEffect::Echo,
                    )),
                    Some(FxButtonLight::Mixer(
                        super::super::catalog::MixerEffect::Echo,
                    )),
                    Some(FxButtonLight::Mixer(
                        super::super::catalog::MixerEffect::Echo,
                    )),
                    Some(FxButtonLight::Mixer(
                        super::super::catalog::MixerEffect::Echo,
                    )),
                ],
            }),
            ..LocalState::default()
        };
        let orange = Color::Orange.base() + config.palette_active_intensity;
        let normal = render_buttons(&config, &feedback, &local);
        assert_eq!(normal[47..51], [0; 4]);
        assert_eq!(
            normal[51..56],
            [
                Color::Red,
                Color::Green,
                Color::Yellow,
                Color::Blue,
                Color::Cyan
            ]
            .map(|color| color.base() + config.palette_inactive_intensity)
        );
        if let Some(mixer) = &mut local.djay6_mixer {
            mixer.assignments[3] = Some(FxButtonLight::Instant);
        }
        for shifted in [[true, false], [false, true]] {
            local.shifted = shifted;
            let report = render_buttons(&config, &feedback, &local);
            let white = Color::White.base() + config.palette_inactive_intensity;
            assert_eq!(report[47..51], [orange, white, orange, white]);
            assert_eq!(report[53], orange);
            assert_eq!(report[51..53], normal[51..53]);
            assert_eq!(report[54..56], normal[54..56]);
        }
    }

    #[test]
    fn instant_fx_buttons_aggregate_only_armed_deck_feedback() {
        let config = config();
        let mut feedback = feedback();
        feedback.notes[0][16] = Some(0);
        feedback.notes[1][16] = Some(127);
        let mut local = LocalState {
            quick: [true, true, false, false],
            ..LocalState::default()
        };

        let report = render_buttons(&config, &feedback, &local);
        assert_eq!(report[51], Color::Red.base() + 2);

        // An effect on a disarmed deck cannot light the shared button.
        local.quick[1] = false;
        let report = render_buttons(&config, &feedback, &local);
        assert_eq!(report[51], Color::Red.base());

        // Missing feedback cannot assert that every armed deck is off.
        local.quick[2] = true;
        let report = render_buttons(&config, &feedback, &local);
        assert_eq!(report[51], 0);

        // Known active wins over missing feedback from another armed deck.
        local.quick[1] = true;
        let report = render_buttons(&config, &feedback, &local);
        assert_eq!(report[51], Color::Red.base() + 2);

        local.quick = [false; 4];
        let report = render_buttons(&config, &feedback, &local);
        assert_eq!(report[51], 0);
    }

    #[test]
    fn quick_on_active_fx_overrides_mode_even_on_an_unselected_deck() {
        // Given unselected C in Neural Mix with a confirmed active Instant FX 3.
        let mut feedback = feedback();
        feedback.apply(
            super::super::feedback::Message {
                status: 0x92,
                number: 20,
                value: 127,
            },
            std::time::Duration::ZERO,
        );
        feedback.apply(
            super::super::feedback::Message {
                status: 0x92,
                number: 18,
                value: 127,
            },
            std::time::Duration::ZERO,
        );
        // When rendered without changing the armed deck A.
        let report = render_buttons(&config(), &feedback, &LocalState::default());
        // Then C shows its active FX color, not cyan or the deck color.
        assert_eq!(
            report[49],
            Color::Blue.base() + config().palette_active_intensity
        );
        assert_eq!(report[47], 0); // Unknown EQ mode isn't guessed to be white.
    }

    #[test]
    fn quick_on_returns_to_confirmed_mode_after_effect_release() {
        // Given armed A with known Neural Mix mode and a held effect.
        let mut feedback = feedback();
        for number in [20, 16] {
            feedback.apply(
                super::super::feedback::Message {
                    status: 0x90,
                    number,
                    value: 127,
                },
                std::time::Duration::ZERO,
            );
        }
        // When the effect ends.
        feedback.apply(
            super::super::feedback::Message {
                status: 0x80,
                number: 16,
                value: 0,
            },
            std::time::Duration::ZERO,
        );
        // Then the ON lamp restores bright cyan.
        let report = render_buttons(&config(), &feedback, &LocalState::default());
        assert_eq!(
            report[47],
            Color::Cyan.base() + config().palette_active_intensity
        );
    }

    #[test]
    fn quantize_requires_complete_known_state_and_all_on_for_bright() {
        let mut feedback = feedback();
        for deck in 0..4 {
            feedback.notes[deck][15] = Some(127);
        }
        let report = render_buttons(&config(), &feedback, &LocalState::default());
        assert_eq!(report[1 + 93], Color::White.base() + 2);

        feedback.notes[3][15] = Some(0);
        let report = render_buttons(&config(), &feedback, &LocalState::default());
        assert_eq!(report[1 + 93], Color::White.base());

        feedback.notes[3][15] = None;
        let report = render_buttons(&config(), &feedback, &LocalState::default());
        assert_eq!(report[1 + 93], 0);
    }

    #[test]
    fn config_rejects_unknown_keys_and_invalid_meter_ranges() -> anyhow::Result<()> {
        let path =
            std::env::temp_dir().join(format!("s4-led-config-invalid-{}.json", std::process::id()));
        std::fs::write(&path, r#"{"meter_gamma":0.0}"#)?;
        assert!(LedConfig::load(Some(&path)).is_err());
        std::fs::write(&path, r#"{"chase_period_ms":0}"#)?;
        assert!(LedConfig::load(Some(&path)).is_err());
        std::fs::write(&path, r#"{"unexpected":true}"#)?;
        assert!(LedConfig::load(Some(&path)).is_err());
        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn config_defaults_and_explicit_values_load() -> anyhow::Result<()> {
        let default = LedConfig::load(None)?;
        assert_eq!(default.active_brightness, 127);
        assert_eq!(default.hotcue_colors, HotcueColors::Djay);
        assert_eq!(default.chase_period_ms, 2000);

        let path =
            std::env::temp_dir().join(format!("s4-led-override-{}.json", std::process::id()));
        std::fs::write(
            &path,
            r#"{"active_brightness":91,"hotcue_colors":"fixed_slots","loop_color":"blue","chase_period_ms":1000}"#,
        )?;
        let overridden = LedConfig::load(Some(&path))?;
        assert_eq!(overridden.active_brightness, 91);
        assert_eq!(overridden.hotcue_colors, HotcueColors::FixedSlots);
        assert_eq!(overridden.loop_color, Color::Blue);
        assert_eq!(overridden.chase_period_ms, 1000);
        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn inactive_selectors_stay_backlit_even_with_legacy_dark_preference() {
        let config = LedConfig {
            _legacy_inactive_display: InactiveDisplay::Dark,
            ..LedConfig::default()
        };
        // When the initial local state is rendered.
        let report = render_buttons(&config, &FeedbackState::default(), &LocalState::default());
        assert_eq!(report[14], Color::Yellow.base());
        assert_eq!(report[58], Color::Cyan.base());
        assert_eq!(report[18], Color::Red.base());
        assert_eq!(report[17], Color::Red.base() + 2);
        assert_eq!(report[13], Color::Red.base() + 2);
    }

    #[test]
    fn paused_play_has_distinct_lamp_phases_with_equal_brightness() {
        let config = LedConfig {
            palette_active_intensity: 1,
            palette_inactive_intensity: 1,
            ..config()
        };
        let local = LocalState::default();
        let mut feedback = feedback();
        feedback.playing[0] = Some(false);
        feedback.notes[0][0] = Some(127);
        assert_eq!(render_buttons(&config, &feedback, &local)[56], 0x45);
        feedback.notes[0][0] = Some(0);
        assert_eq!(render_buttons(&config, &feedback, &local)[56], 0);
        feedback.playing[0] = Some(true);
        assert_eq!(render_buttons(&config, &feedback, &local)[56], 0x45);
    }

    #[test]
    fn palette_intensity_override_changes_local_and_software_pad_lights() {
        // Given non-default intensity and known cue color.
        let config = LedConfig {
            palette_active_intensity: 3,
            ..LedConfig::default()
        };
        let mut feedback = FeedbackState::default();
        feedback.notes[0][40] = Some(1);
        // When rendered.
        let report = render_buttons(&config, &feedback, &LocalState::default());
        // Then both local selectors and returned cue colors honor it.
        assert_eq!(report[13], Color::Red.base() + 3);
        assert_eq!(report[1], Color::Red.base() + 3);
    }
}
