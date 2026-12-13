//! Generates a native Djay MIDI mapping plist from the shared catalog.

use std::collections::BTreeSet;
use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::Path;

use anyhow::{Context as _, Result, ensure};
use plist::{Dictionary, Value};

use super::catalog::{
    Binding, DECK_BINDINGS, EQ_MODE_NOTE, EXT_BINDINGS, EXT_THRU_CC, FX_LEFT_BINDINGS,
    FX_RIGHT_BINDINGS, INTERNAL_MODE_CC, Kind, MIXER_BINDINGS, MUTE_FX_BINDING,
    MUTE_FX_FEEDBACK_CC, MUTE_FX_FEEDBACK_CHANNEL, MUTE_FX_INPUT_CHANNEL, PadMode, QUICK_BINDINGS,
    pad_binding,
};
use super::feedback::{PAD_COLOR_TOKENS, PAD_WHITE_TOKEN};
use super::jog;
mod windows;

pub use windows::generate as generate_for_backend;

pub fn write_for_backend(
    path: &Path,
    config_path: Option<&Path>,
    backend: crate::midi_transport::Backend,
) -> Result<()> {
    if backend == crate::midi_transport::Backend::CoreMidi {
        return write(path, config_path);
    }
    let mapping = generate_for_backend(&jog::Config::load(config_path)?, backend)?;
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .with_context(|| format!("create mapping {}; choose a new file path", path.display()))?;
    mapping
        .to_writer_xml(&mut output)
        .context("serialize Windows mapping")?;
    output.flush().context("flush Windows mapping")
}

pub const PORT_NAME: &str = "S4 MK3 MIDI Full";
const DECK_MARKER: &str = "{deck}";

pub fn write(path: &Path, config_path: Option<&Path>) -> Result<()> {
    let mapping = match config_path {
        Some(path) => generate_with_jog(&jog::Config::load(Some(path))?)?,
        None => generate()?,
    };
    write_mapping(path, &mapping)
}

pub fn write_djay6(path: &Path, config_path: Option<&Path>) -> Result<()> {
    write_mapping(
        path,
        &generate_profile(&jog::Config::load(config_path)?, true, true)?,
    )
}

pub fn write_djay6_assignable(
    path: &Path,
    config_path: Option<&Path>,
    backend: crate::midi_transport::Backend,
) -> Result<()> {
    write_mapping(
        path,
        &generate_assignable(&jog::Config::load(config_path)?, backend)?,
    )
}

pub(super) fn generate_assignable(
    jog: &jog::Config,
    backend: crate::midi_transport::Backend,
) -> Result<Value> {
    use super::catalog::{MIXER_ENABLE, MIXER_ENABLE_CC, MixerEffect};
    use crate::midi_transport::Backend;
    ensure!(
        backend != Backend::Loopbe,
        "Assignable FX requires CoreMIDI or BLOOP"
    );
    let core_midi = backend == Backend::CoreMidi;
    let mut mapping = generate_profile(jog, core_midi, true)?;
    let root = mapping
        .as_dictionary_mut()
        .context("mapping root missing")?;
    root.insert(
        "endpointName".into(),
        Value::String(crate::midi::DJAY6_ASSIGNABLE_PORT_NAME.into()),
    );
    root.insert(
        "name".into(),
        Value::String(concat!("Traktor Kontrol S4 MK3 Bridge ", env!("CARGO_PKG_VERSION")).into()),
    );
    let controls = root
        .get_mut("controls")
        .and_then(Value::as_array_mut)
        .context("mapping controls missing")?;
    let mut addresses = BTreeSet::new();
    for control in controls.iter_mut() {
        let entry = control
            .as_dictionary_mut()
            .context("mapping control missing")?;
        let field = |key| -> Result<u8> {
            Ok(u8::try_from(
                entry
                    .get(key)
                    .and_then(Value::as_unsigned_integer)
                    .context("mapping MIDI address missing")?,
            )?)
        };
        let (channel, kind, number) = (
            field("midiChannel")?,
            field("midiMessageType")?,
            field("midiData")?,
        );
        addresses.insert((channel, kind, number));
        if channel < 4 {
            for effect in [
                super::catalog::MixerEffect::Filter,
                super::catalog::MixerEffect::Echo,
            ] {
                if kind == 1 && number == effect.binding(true).number {
                    set_mixer_feedback(entry, channel, effect.feedback_cc());
                }
            }
        }
    }
    push_deck_bindings(&QUICK_BINDINGS[1..], controls, &mut addresses)?;
    push_mixer_effects(controls, &mut addresses, &MixerEffect::ALL[2..], true)?;
    for channel in 0..4 {
        let key = MIXER_ENABLE
            .target
            .replace(DECK_MARKER, &(channel + 1).to_string());
        push_control(controls, &mut addresses, MIXER_ENABLE, &key, channel)?;
        set_mixer_feedback(
            controls
                .last_mut()
                .and_then(Value::as_dictionary_mut)
                .context("Mixer FX enable entry missing")?,
            channel,
            MIXER_ENABLE_CC,
        );
    }
    for (binding, number) in FX_LEFT_BINDINGS
        .iter()
        .filter(|binding| binding.kind == Kind::Absolute)
        .zip(super::catalog::FX_SNAPSHOT_CC)
    {
        push_deck_bindings(
            &[Binding {
                number,
                pickup: false,
                ..*binding
            }],
            controls,
            &mut addresses,
        )?;
    }
    push_resonance_input(controls, &mut addresses)?;
    push_favorites(controls, &mut addresses, core_midi)?;
    push_resonance_output(root)?;
    if let Some(port) = backend.port_name() {
        windows::route(root, port)?;
    }
    Ok(mapping)
}

fn push_favorites(
    controls: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
    core_midi: bool,
) -> Result<()> {
    use super::favorites;
    for deck in 0..4 {
        for slot in 0..3 {
            let key = format!("turntable{}.fx{}SelectFavorite", deck + 1, slot + 1);
            for index in 0..favorites::COUNT {
                let address = favorites::address(deck, slot, index);
                let command = favorites::command(deck, slot, index, core_midi);
                push_control(
                    controls,
                    addresses,
                    super::catalog::note("favorite_fx", command.number, "", None),
                    &key,
                    command.channel,
                )?;
                let entry = controls
                    .last_mut()
                    .and_then(Value::as_dictionary_mut)
                    .context("favorite mapping entry missing")?;
                // Djay recognizes the binding but does not select a favorite if zero is omitted.
                entry.insert(
                    "actionParameter".into(),
                    Value::Integer(i64::from(index).into()),
                );
                set_mixer_feedback(entry, address.channel, address.number);
                if let Some(output) = entry.get_mut("output").and_then(Value::as_dictionary_mut) {
                    output.insert("midiMinValue".into(), Value::Real(1.0));
                }
            }
        }
    }
    Ok(())
}

fn push_resonance_input(
    controls: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
) -> Result<()> {
    use super::settings::{CHANNEL, INPUT, KEY};
    push_control(
        controls,
        addresses,
        Binding {
            input: "settings_resonance",
            number: INPUT,
            kind: Kind::Absolute,
            target: KEY,
            shifted: None,
            pickup: false,
            flipped: false,
            sensitivity: None,
            acceleration: None,
        },
        KEY,
        CHANNEL,
    )?;
    let entry = controls
        .last_mut()
        .and_then(Value::as_dictionary_mut)
        .context("resonance input missing")?;
    entry.insert("controlType".into(), Value::String("control".into()));
    entry.insert("midiMinValue".into(), Value::Integer(0.into()));
    entry.insert("midiMaxValue".into(), Value::Integer(127.into()));
    Ok(())
}

fn push_resonance_output(root: &mut Dictionary) -> Result<()> {
    use super::settings::{CHANNEL, KEY, OUTPUT};
    let output = root
        .get_mut("outputs")
        .and_then(Value::as_array_mut)
        .context("mapping outputs missing")?;
    let mut output_addresses = output
        .iter()
        .filter_map(|row| {
            let field =
                |key| u8::try_from(row.as_dictionary()?.get(key)?.as_unsigned_integer()?).ok();
            Some((
                field("midiChannel")?,
                field("midiMessageType")?,
                field("midiData")?,
            ))
        })
        .collect();
    push_output(
        output,
        &mut output_addresses,
        OutputSpec {
            key_path: KEY,
            channel: CHANNEL,
            data: OUTPUT,
            message_type: 3,
            meter: true,
        },
    )
}

fn write_mapping(path: &Path, mapping: &Value) -> Result<()> {
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .with_context(|| format!("create mapping {}; choose a new file path", path.display()))?;
    mapping
        .to_writer_xml(&mut output)
        .context("serialize Djay mapping")?;
    output.flush().context("flush Djay mapping")?;
    Ok(())
}

pub fn generate() -> Result<Value> {
    generate_with_jog(&jog::Config::default())
}

pub fn generate_with_jog(jog: &jog::Config) -> Result<Value> {
    generate_controls(jog, true)
}

fn generate_controls(jog: &jog::Config, core_midi: bool) -> Result<Value> {
    generate_profile(jog, core_midi, false)
}

fn generate_profile(jog: &jog::Config, core_midi: bool, djay6: bool) -> Result<Value> {
    jog.validate()?;
    let mut controls = Vec::new();
    let mut addresses = BTreeSet::new();
    let mut outputs = Vec::new();
    let mut output_addresses = BTreeSet::new();

    push_jog_controls(jog, &mut controls, &mut addresses, djay6)?;
    for bindings in [FX_LEFT_BINDINGS, FX_RIGHT_BINDINGS] {
        push_deck_bindings(bindings, &mut controls, &mut addresses)?;
    }
    if djay6 {
        push_djay6_controls(&mut controls, &mut addresses)?;
    } else {
        push_deck_bindings(QUICK_BINDINGS, &mut controls, &mut addresses)?;
    }
    push_fx_browsing(&mut controls, &mut addresses)?;
    push_jump_restores(&mut controls, &mut addresses)?;
    for mode in [PadMode::Hotcue, PadMode::Samples, PadMode::Stems] {
        for index in 0_u8..8 {
            let binding = pad_binding(mode, index)
                .ok_or_else(|| anyhow::anyhow!("pad catalog omitted index {index}"))?;
            for deck in 1_u8..=4 {
                push_deck(&mut controls, &mut addresses, binding, deck)?;
            }
        }
    }
    for binding in MIXER_BINDINGS {
        push_control(&mut controls, &mut addresses, *binding, binding.target, 4)?;
    }
    push_fx_outputs(&mut outputs, &mut output_addresses)?;
    push_ext_outputs(&mut outputs, &mut output_addresses)?;
    for deck in 1_u8..=4 {
        for (suffix, data, message_type, meter) in [
            ("monoMeter", deck - 1, 3, true),
            ("playing", deck + 3, 3, false),
            ("song.loadingSuccess", deck - 1, 1, false),
        ] {
            let key = format!("turntable{deck}.{suffix}");
            push_output(
                &mut outputs,
                &mut output_addresses,
                OutputSpec {
                    key_path: &key,
                    channel: 6,
                    data,
                    message_type,
                    meter,
                },
            )?;
        }
    }
    push_info_outputs(&mut outputs, &mut output_addresses)?;
    if djay6 {
        push_djay6_outputs(&mut outputs, &mut output_addresses)?;
    }
    push_tempo_positions(&mut outputs, &mut output_addresses)?;
    push_extensions(
        &mut controls,
        &mut addresses,
        &mut outputs,
        &mut output_addresses,
        core_midi,
    )?;
    for deck in 1_u8..=4 {
        let selected = super::catalog::deck_selection_binding(deck)
            .ok_or_else(|| anyhow::anyhow!("deck selector missing"))?;
        push_control(&mut controls, &mut addresses, selected, selected.target, 5)?;
        for state in 0_u8..=2 {
            let assignment = super::catalog::assignment_binding(deck, state)
                .ok_or_else(|| anyhow::anyhow!("crossfader selector missing"))?;
            push_control(
                &mut controls,
                &mut addresses,
                assignment,
                assignment.target,
                4,
            )?;
        }
    }
    let curve = super::catalog::CURVE_BINDING;
    push_control(&mut controls, &mut addresses, curve, curve.target, 4)?;

    Ok(mapping_root(controls, outputs, djay6))
}

fn mapping_root(controls: Vec<Value>, outputs: Vec<Value>, djay6: bool) -> Value {
    let mut root = Dictionary::new();
    let port = if djay6 {
        crate::midi::DJAY6_PORT_NAME
    } else {
        PORT_NAME
    };
    root.insert("endpointName".into(), Value::String(port.into()));
    if djay6 {
        root.insert("name".into(), Value::String("Djay 6 — Mixer FX".into()));
    }
    root.insert("schemeVersion".into(), Value::Integer(1.into()));
    root.insert("version".into(), Value::Integer(0.into()));
    root.insert("controls".into(), Value::Array(controls));
    root.insert("outputs".into(), Value::Array(outputs));
    let mut user_info = Dictionary::new();
    user_info.insert(String::from("padColorOff"), Value::Integer(0.into()));
    user_info.insert(
        String::from("padColorWhiteActive"),
        Value::Integer(i64::from(PAD_WHITE_TOKEN).into()),
    );
    user_info.insert(
        String::from("padColorsActive"),
        Value::Array(
            PAD_COLOR_TOKENS
                .iter()
                .map(|token| Value::Integer(i64::from(*token).into()))
                .collect(),
        ),
    );
    root.insert(String::from("userInfo"), Value::Dictionary(user_info));
    Value::Dictionary(root)
}

fn push_djay6_outputs(
    outputs: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
) -> Result<()> {
    for deck in 1..=4 {
        push_output(
            outputs,
            addresses,
            OutputSpec {
                key_path: &format!("turntable{deck}.display.isApproachingEndOfSong"),
                channel: deck - 1,
                data: super::catalog::DJAY6_TRACK_END_NOTE,
                message_type: 1,
                meter: false,
            },
        )?;
        if let Some(Value::Dictionary(row)) = outputs.last_mut() {
            row.insert("controlType".into(), Value::String("button".into()));
        }
        push_output(
            outputs,
            addresses,
            OutputSpec {
                key_path: &format!("turntable{deck}.magicCuePointsActive"),
                channel: deck - 1,
                data: super::catalog::DJAY6_MAGIC_CC,
                message_type: 3,
                meter: false,
            },
        )?;
        for (index, (suffix, _)) in super::feedback::info::JUMP_EXTRA_OUTPUTS
            .into_iter()
            .enumerate()
        {
            push_output(
                outputs,
                addresses,
                OutputSpec {
                    key_path: &format!("turntable{deck}.{suffix}"),
                    channel: deck - 1,
                    data: 114 + u8::try_from(index)?,
                    message_type: 3,
                    meter: false,
                },
            )?;
        }
    }
    Ok(())
}

fn push_djay6_controls(
    controls: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
) -> Result<()> {
    use super::catalog::{
        DJAY6_INSTANT, DJAY6_JUMP_RESTORES, DJAY6_MAGIC, DJAY6_SCHEDULE_PADS, DJAY6_SCHEDULE_PLAY,
        MixerEffect,
    };
    push_deck_bindings(
        &[DJAY6_INSTANT, DJAY6_MAGIC, DJAY6_SCHEDULE_PLAY],
        controls,
        addresses,
    )?;
    push_deck_bindings(&DJAY6_SCHEDULE_PADS, controls, addresses)?;
    push_deck_bindings(&DJAY6_JUMP_RESTORES, controls, addresses)?;
    push_mixer_effects(
        controls,
        addresses,
        &[MixerEffect::Filter, MixerEffect::Echo],
        false,
    )
}

fn set_mixer_feedback(entry: &mut Dictionary, channel: u8, cc: u8) {
    let output: Dictionary = [
        ("midiChannel", channel),
        ("midiData", cc),
        ("midiMessageType", 3),
        ("midiMinValue", 0),
        ("midiMaxValue", 127),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_owned(), Value::Integer(i64::from(value).into())))
    .collect();
    entry.insert("output".into(), Value::Dictionary(output));
}

fn push_mixer_effects(
    controls: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
    effects: &[super::catalog::MixerEffect],
    feedback: bool,
) -> Result<()> {
    use super::catalog::DJAY6_MIXER_CHANNEL;
    for &effect in effects {
        for channel in 0..=DJAY6_MIXER_CHANNEL {
            let binding = effect.binding(channel < DJAY6_MIXER_CHANNEL);
            let key = binding
                .target
                .replace(DECK_MARKER, &(channel + 1).to_string());
            push_control(controls, addresses, binding, &key, channel)?;
            let entry = controls
                .last_mut()
                .and_then(Value::as_dictionary_mut)
                .context("Mixer FX mapping entry missing")?;
            entry.insert(
                "actionParameter".into(),
                Value::String(effect.parameter().into()),
            );
            if feedback && channel < DJAY6_MIXER_CHANNEL {
                set_mixer_feedback(entry, channel, effect.feedback_cc());
            }
        }
    }
    Ok(())
}

fn push_deck_bindings(
    bindings: &[Binding],
    controls: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
) -> Result<()> {
    for binding in bindings {
        for deck in 1_u8..=4 {
            push_deck(controls, addresses, *binding, deck)?;
        }
    }
    Ok(())
}

fn push_jog_controls(
    jog: &jog::Config,
    controls: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
    djay6: bool,
) -> Result<()> {
    for binding in DECK_BINDINGS.iter().chain(&EXT_BINDINGS) {
        if djay6 && binding.input == "record_mode" {
            continue;
        }
        let mut binding = *binding;
        (binding.sensitivity, binding.acceleration) = match binding.input {
            "jog_scratch" => (Some(jog.scratch_speed), Some(jog.scratch_reaction)),
            "jog_bend" => (Some(jog.pitch_bend_speed), Some(jog.pitch_bend_reaction)),
            _ => (binding.sensitivity, binding.acceleration),
        };
        if binding.input == "jog_scratch" {
            binding.flipped = jog.scratch_direction == super::jog::ScratchDirection::Reversed;
        }
        for deck in 1_u8..=4 {
            push_deck(controls, addresses, binding, deck)?;
        }
    }
    Ok(())
}

fn push_fx_browsing(
    controls: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
) -> Result<()> {
    for binding in super::catalog::FX_BROWSE_BINDINGS {
        for deck in 1_u8..=4 {
            let target = binding.target.replace(DECK_MARKER, &deck.to_string());
            push_control(controls, addresses, *binding, &target, deck + 7)?;
        }
    }
    Ok(())
}

fn push_jump_restores(
    controls: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
) -> Result<()> {
    for index in 0..super::feedback::info::JUMP_INTERVALS.len() {
        let binding = super::catalog::jump_restore_binding(index)
            .context("jump restoration binding missing")?;
        push_deck_bindings(std::slice::from_ref(&binding), controls, addresses)?;
    }
    Ok(())
}

fn push_tempo_positions(
    outputs: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
) -> Result<()> {
    for deck in 1..=4 {
        push_output(
            outputs,
            addresses,
            OutputSpec {
                key_path: &format!("turntable{deck}.effects.tempo.currentValue"),
                channel: deck - 1,
                data: super::catalog::TEMPO_POSITION_CC,
                message_type: 3,
                meter: true,
            },
        )?;
    }
    Ok(())
}

fn push_extensions(
    controls: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
    outputs: &mut Vec<Value>,
    output_addresses: &mut BTreeSet<(u8, u8, u8)>,
    core_midi: bool,
) -> Result<()> {
    push_stem_fx(controls, addresses, outputs, output_addresses, core_midi)?;
    push_mute_fx(controls, addresses, outputs, output_addresses)?;
    Ok(())
}

fn push_stem_fx(
    controls: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
    outputs: &mut Vec<Value>,
    output_addresses: &mut BTreeSet<(u8, u8, u8)>,
    core_midi: bool,
) -> Result<()> {
    use super::stem_fx;

    for deck in 0..4 {
        let turntable = deck + 1;
        for slot in 0..u8::try_from(stem_fx::SLOTS)? {
            let fx = slot + 1;
            for (route, (action, state)) in stem_fx::VARIANTS.into_iter().enumerate() {
                let route = u8::try_from(route)?;
                let feedback = stem_fx::address(deck, slot, route);
                let address = if core_midi {
                    feedback
                } else {
                    stem_fx::windows_address(deck, slot, route)
                };
                push_control(
                    controls,
                    addresses,
                    super::catalog::stem_fx_binding(address.number),
                    &format!("turntable{turntable}.fx{fx}Routing.{action}"),
                    address.channel,
                )?;
                push_output(
                    outputs,
                    output_addresses,
                    OutputSpec {
                        key_path: &format!("turntable{turntable}.fx{fx}.routing.{state}"),
                        channel: feedback.channel,
                        data: feedback.number,
                        message_type: 3,
                        meter: false,
                    },
                )?;
            }
        }
        for (index, suffix) in stem_fx::LAYOUTS.into_iter().enumerate() {
            push_output(
                outputs,
                output_addresses,
                OutputSpec {
                    key_path: &format!(
                        "turntable{turntable}.view.state.hasUnmixerToolTrackMode{suffix}"
                    ),
                    channel: stem_fx::FIRST_CHANNEL + deck,
                    data: stem_fx::FIRST_LAYOUT + u8::try_from(index)?,
                    message_type: 3,
                    meter: false,
                },
            )?;
        }
    }
    Ok(())
}

fn push_mute_fx(
    controls: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
    outputs: &mut Vec<Value>,
    output_addresses: &mut BTreeSet<(u8, u8, u8)>,
) -> Result<()> {
    push_control(
        controls,
        addresses,
        MUTE_FX_BINDING,
        MUTE_FX_BINDING.target,
        MUTE_FX_INPUT_CHANNEL,
    )?;
    push_output(
        outputs,
        output_addresses,
        OutputSpec {
            key_path: "turntable1.unmixer.muteWithFx",
            channel: MUTE_FX_FEEDBACK_CHANNEL,
            data: MUTE_FX_FEEDBACK_CC,
            message_type: 3,
            meter: false,
        },
    )
}

fn push_ext_outputs(
    outputs: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
) -> Result<()> {
    for deck in 1_u8..=4 {
        for (suffix, data) in [
            ("controlModeIsThru", EXT_THRU_CC),
            ("controlModeIsInternal", INTERNAL_MODE_CC),
        ] {
            push_output(
                outputs,
                addresses,
                OutputSpec {
                    key_path: &format!("turntable{deck}.{suffix}"),
                    channel: deck - 1,
                    data,
                    message_type: 3,
                    meter: false,
                },
            )?;
        }
    }
    Ok(())
}

fn push_fx_outputs(outputs: &mut Vec<Value>, addresses: &mut BTreeSet<(u8, u8, u8)>) -> Result<()> {
    for deck in 1_u8..=4 {
        for (index, suffix) in [
            "fx1.parameterValue",
            "fx2.parameterValue",
            "fx3.parameterValue",
            "fx1.wetDryValue",
            "fx2.wetDryValue",
            "fx3.wetDryValue",
        ]
        .iter()
        .enumerate()
        {
            push_output(
                outputs,
                addresses,
                OutputSpec {
                    key_path: &format!("turntable{deck}.{suffix}"),
                    channel: deck - 1,
                    data: 32 + u8::try_from(index)?,
                    message_type: 3,
                    meter: true,
                },
            )?;
        }
    }
    Ok(())
}

fn push_info_outputs(
    outputs: &mut Vec<Value>,
    output_addresses: &mut BTreeSet<(u8, u8, u8)>,
) -> Result<()> {
    for deck in 1_u8..=4 {
        for (index, (interval, _)) in super::feedback::info::JUMP_INTERVALS.iter().enumerate() {
            let key = format!("turntable{deck}.skipping{interval}BeatInterval");
            push_output(
                outputs,
                output_addresses,
                OutputSpec {
                    key_path: &key,
                    channel: deck - 1,
                    data: 80 + u8::try_from(index)?,
                    message_type: 3,
                    meter: false,
                },
            )?;
        }
        for (index, (interval, _)) in super::feedback::info::LOOP_INTERVALS.iter().enumerate() {
            let key = format!("turntable{deck}.autoLoop{interval}BeatIntervalActive");
            push_output(
                outputs,
                output_addresses,
                OutputSpec {
                    key_path: &key,
                    channel: deck - 1,
                    data: 90 + u8::try_from(index)?,
                    message_type: 3,
                    meter: false,
                },
            )?;
        }
        let key = format!("turntable{deck}.displayKeyIndex");
        push_output(
            outputs,
            output_addresses,
            OutputSpec {
                key_path: &key,
                channel: deck - 1,
                data: 112,
                message_type: 3,
                meter: true,
            },
        )?;
    }
    push_output(
        outputs,
        output_addresses,
        OutputSpec {
            key_path: "userDefaults.DJTempoSliderRange",
            channel: 6,
            data: 8,
            message_type: 3,
            meter: true,
        },
    )?;
    Ok(())
}

fn push_output(
    outputs: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
    spec: OutputSpec<'_>,
) -> Result<()> {
    let OutputSpec {
        key_path,
        channel,
        data,
        message_type,
        meter,
    } = spec;
    ensure!(
        channel <= 15 && data <= 127 && !key_path.contains('{'),
        "invalid generated MIDI output"
    );
    ensure!(
        addresses.insert((channel, message_type, data)),
        "duplicate MIDI output address: channel {channel}, type {message_type}, data {data}"
    );
    let mut entry = Dictionary::new();
    entry.insert(String::from("keyPath"), Value::String(key_path.to_owned()));
    entry.insert(
        String::from("midiChannel"),
        Value::Integer(i64::from(channel).into()),
    );
    entry.insert(
        String::from("midiData"),
        Value::Integer(i64::from(data).into()),
    );
    entry.insert(
        String::from("midiMessageType"),
        Value::Integer(i64::from(message_type).into()),
    );
    if meter {
        entry.insert(
            String::from("controlType"),
            Value::String(String::from("control")),
        );
    }
    entry.insert(String::from("midiMinValue"), Value::Integer(0.into()));
    entry.insert(String::from("midiMaxValue"), Value::Integer(127.into()));
    outputs.push(Value::Dictionary(entry));
    Ok(())
}

#[derive(Clone, Copy)]
struct OutputSpec<'a> {
    key_path: &'a str,
    channel: u8,
    data: u8,
    message_type: u8,
    meter: bool,
}

fn push_deck(
    controls: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
    binding: Binding,
    deck: u8,
) -> Result<()> {
    let deck_number = deck.to_string();
    let bank_number = if deck % 2 == 1 { "1" } else { "2" };
    let target = binding
        .target
        .replace(DECK_MARKER, &deck_number)
        .replace("{bank}", bank_number);
    push_control(
        controls,
        addresses,
        binding,
        target.as_str(),
        deck.saturating_sub(1),
    )?;
    if let Some(shifted) = binding.shifted {
        let shifted_target = shifted
            .replace(DECK_MARKER, &deck_number)
            .replace("{bank}", bank_number);
        push_control(
            controls,
            addresses,
            binding,
            shifted_target.as_str(),
            deck.saturating_add(7),
        )?;
    }
    Ok(())
}

fn push_control(
    controls: &mut Vec<Value>,
    addresses: &mut BTreeSet<(u8, u8, u8)>,
    binding: Binding,
    key_path: &str,
    channel: u8,
) -> Result<()> {
    let message_type = match binding.kind {
        Kind::Note => 1,
        Kind::Absolute | Kind::Relative => 3,
    };
    ensure!(
        channel <= 15 && binding.number <= 127 && !key_path.contains('{'),
        "invalid generated MIDI binding"
    );
    ensure!(
        addresses.insert((channel, message_type, binding.number)),
        "duplicate MIDI address: channel {channel}, type {message_type}, data {}",
        binding.number
    );

    let mut control = Dictionary::new();
    control.insert(String::from("keyPath"), Value::String(key_path.to_owned()));
    control.insert(
        String::from("midiChannel"),
        Value::Integer(i64::from(channel).into()),
    );
    control.insert(
        String::from("midiData"),
        Value::Integer(i64::from(binding.number).into()),
    );
    control.insert(
        String::from("midiMessageType"),
        Value::Integer(message_type.into()),
    );
    let rotary_type = match binding.kind {
        Kind::Relative => Some("rotary-64"),
        Kind::Note | Kind::Absolute => None,
    };
    if let Some(rotary_type) = rotary_type {
        control.insert(
            String::from("controlType"),
            Value::String(rotary_type.to_owned()),
        );
    }
    if binding.pickup {
        control.insert(String::from("pickupMode"), Value::Boolean(true));
    }
    if binding.flipped {
        control.insert(String::from("flipped"), Value::Boolean(true));
    }
    if let Some(sensitivity) = binding.sensitivity {
        control.insert(String::from("rotarySensitivity"), Value::Real(sensitivity));
    }
    if let Some(acceleration) = binding.acceleration {
        control.insert(
            String::from("rotaryAcceleration"),
            Value::Integer(i64::from(acceleration).into()),
        );
    }
    let has_feedback = binding.kind == Kind::Note
        && ((channel < 4
            && (binding.number == EQ_MODE_NOTE
                || matches!(binding.number, 0..=4 | 6 | 8 | 15..=19 | 32..=35 | 40..=63)))
            || (channel == 4 && binding.number < 4));
    if has_feedback {
        let mut output = Dictionary::new();
        if !(40..=47).contains(&binding.number) {
            output.insert(String::from("midiMinValue"), Value::Integer(0.into()));
            output.insert(String::from("midiMaxValue"), Value::Integer(127.into()));
        }
        control.insert(String::from("output"), Value::Dictionary(output));
    }
    controls.push(Value::Dictionary(control));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn magic_cue_bank_feedback_is_deck_scoped_and_djay6_only() -> Result<()> {
        for djay6 in [false, true] {
            let mapping = generate_profile(&jog::Config::default(), true, djay6)?;
            let outputs = field(&mapping, "outputs")
                .and_then(Value::as_array)
                .context("mapping outputs")?;
            let routes: Vec<_> = outputs
                .iter()
                .filter(|row| {
                    field(row, "keyPath")
                        .and_then(Value::as_string)
                        .is_some_and(|key| key.ends_with(".magicCuePointsActive"))
                })
                .collect();
            assert_eq!(routes.len(), if djay6 { 4 } else { 0 });
            for (deck, route) in (1_u64..=4).zip(routes) {
                let key = format!("turntable{deck}.magicCuePointsActive");
                assert_eq!(
                    field(route, "keyPath").and_then(Value::as_string),
                    Some(key.as_str())
                );
                for (field_name, expected) in [
                    ("midiChannel", deck - 1),
                    ("midiData", u64::from(super::super::catalog::DJAY6_MAGIC_CC)),
                    ("midiMessageType", 3),
                    ("midiMinValue", 0),
                    ("midiMaxValue", 127),
                ] {
                    assert_eq!(
                        field(route, field_name).and_then(Value::as_unsigned_integer),
                        Some(expected)
                    );
                }
            }
        }
        Ok(())
    }

    fn field<'a>(control: &'a Value, key: &str) -> Option<&'a Value> {
        control
            .as_dictionary()
            .and_then(|dictionary| dictionary.get(key))
    }

    fn generated_plist() -> anyhow::Result<Value> {
        let mapping = generate()?;
        let mut bytes = Vec::new();
        plist::to_writer_xml(&mut bytes, &mapping).context("serialize generated mapping")?;
        plist::from_reader(Cursor::new(bytes)).context("parse serialized mapping")
    }

    #[test]
    fn favorite_bindings_serialize_explicit_zero_for_every_first_favorite() -> Result<()> {
        let mut controls = Vec::new();
        push_favorites(&mut controls, &mut BTreeSet::new(), true)?;
        let mut bytes = Vec::new();
        Value::Array(controls).to_writer_xml(&mut bytes)?;
        let parsed: Value = plist::from_reader(Cursor::new(bytes))?;
        let controls = parsed.as_array().context("favorite controls")?;
        for deck in 1..=4 {
            for slot in 1..=3 {
                let key = format!("turntable{deck}.fx{slot}SelectFavorite");
                let mut parameters = controls
                    .iter()
                    .filter(|control| {
                        field(control, "keyPath").and_then(Value::as_string) == Some(&key)
                    })
                    .map(|control| {
                        field(control, "actionParameter").and_then(Value::as_unsigned_integer)
                    });
                assert!(
                    parameters
                        .by_ref()
                        .eq((0..u64::from(super::super::favorites::COUNT)).map(Some)),
                    "{key}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn djay6_mapping_uses_native_fixed_gestures_and_scoped_jump_feedback() -> Result<()> {
        let mapping = generate_profile(&jog::Config::default(), true, true)?;
        let root = mapping.as_dictionary().context("root is a dictionary")?;
        assert_eq!(root["endpointName"].as_string(), Some("S4Djay6FX"));
        let controls = root["controls"].as_array().context("controls array")?;
        let outputs = root["outputs"].as_array().context("outputs array")?;
        for (channel, deck) in (0..4).zip(1..=4) {
            for (note, suffix, action) in [
                (16, "instantFx1", None),
                (74, "filterFXSelect", Some("FilterFXFilter")),
                (75, "filterFXSelect", Some("FilterFXFilterEcho")),
                (76, "toggleMagicCuePoints", None),
                (77, "playPauseScheduled", None),
                (85, "scheduleCuePoint8", None),
                (88, "skipDurationLoop", None),
            ] {
                let route = controls
                    .iter()
                    .find(|entry| {
                        field(entry, "midiChannel").and_then(Value::as_signed_integer)
                            == Some(channel)
                            && field(entry, "midiData").and_then(Value::as_signed_integer)
                                == Some(note)
                            && field(entry, "midiMessageType").and_then(Value::as_signed_integer)
                                == Some(1)
                    })
                    .with_context(|| format!("missing note {note} for deck {deck}"))?;
                let path = format!("turntable{deck}.{suffix}");
                assert_eq!(
                    field(route, "keyPath").and_then(Value::as_string),
                    Some(path.as_str())
                );
                assert_eq!(
                    field(route, "actionParameter").and_then(Value::as_string),
                    action
                );
            }
            for (cc, suffix) in [
                (114, "skipping128BeatInterval"),
                (115, "skippingSegmentInterval"),
                (116, "skippingLoopInterval"),
            ] {
                let path = format!("turntable{deck}.{suffix}");
                assert!(
                    outputs.iter().any(|entry| {
                        field(entry, "keyPath").and_then(Value::as_string) == Some(path.as_str())
                            && field(entry, "midiChannel").and_then(Value::as_signed_integer)
                                == Some(channel)
                            && field(entry, "midiData").and_then(Value::as_signed_integer)
                                == Some(cc)
                            && field(entry, "midiMessageType").and_then(Value::as_signed_integer)
                                == Some(3)
                    }),
                    "missing CC {cc} for deck {deck}"
                );
            }
        }
        for (note, action) in [(74, "FilterFXFilter"), (75, "FilterFXFilterEcho")] {
            assert!(controls.iter().any(|entry| {
                field(entry, "keyPath").and_then(Value::as_string) == Some("mixer.filterFXSelect")
                    && field(entry, "midiChannel").and_then(Value::as_signed_integer) == Some(4)
                    && field(entry, "midiData").and_then(Value::as_signed_integer) == Some(note)
                    && field(entry, "midiMessageType").and_then(Value::as_signed_integer) == Some(1)
                    && field(entry, "actionParameter").and_then(Value::as_string) == Some(action)
            }));
        }
        assert!(!controls.iter().any(|entry| {
            field(entry, "keyPath")
                .and_then(Value::as_string)
                .is_some_and(|path| {
                    [
                        "recordSample",
                        "instantFx2",
                        "instantFx3",
                        "instantFx4",
                        "toggleUnmixerEQMode",
                    ]
                    .iter()
                    .any(|suffix| path.ends_with(suffix))
                })
        }));
        Ok(())
    }

    fn generated_controls() -> anyhow::Result<Vec<Value>> {
        let mapping = generated_plist()?;
        let root = mapping.as_dictionary().context("root is a dictionary")?;
        let controls = root
            .get("controls")
            .and_then(Value::as_array)
            .context("controls is an array")?;
        Ok(controls.clone())
    }

    fn generated_outputs() -> anyhow::Result<Vec<Value>> {
        let mapping = generated_plist()?;
        let root = mapping.as_dictionary().context("root is a dictionary")?;
        let outputs = root
            .get("outputs")
            .and_then(Value::as_array)
            .context("outputs is an array")?;
        Ok(outputs.clone())
    }

    #[test]
    fn generated_mapping_has_native_root_fields_and_deck_targets() -> anyhow::Result<()> {
        let mapping = generated_plist()?;
        let root = mapping.as_dictionary().context("root is a dictionary")?;
        assert_eq!(
            root.get("endpointName").and_then(Value::as_string),
            Some(PORT_NAME)
        );
        assert_eq!(
            root.get("schemeVersion")
                .and_then(Value::as_unsigned_integer),
            Some(1)
        );
        assert_eq!(
            root.get("version").and_then(Value::as_unsigned_integer),
            Some(0)
        );
        let controls = generated_controls()?;
        assert!(controls.iter().any(|control| {
            field(control, "keyPath").and_then(Value::as_string) == Some("turntable1.playPause")
        }));
        assert!(controls.iter().any(|control| {
            field(control, "keyPath").and_then(Value::as_string) == Some("turntable4.playPause")
        }));
        Ok(())
    }

    #[test]
    fn generated_mapping_contains_native_fx_and_resolved_mixer_targets() -> anyhow::Result<()> {
        let controls = generated_controls()?;
        for key_path in [
            "turntable1.fx1ParameterValue",
            "turntable4.fx3WetDryValue",
            "turntable3.instantFx4",
            "turntable2.gain",
        ] {
            assert!(controls.iter().any(|control| {
                field(control, "keyPath").and_then(Value::as_string) == Some(key_path)
            }));
        }
        Ok(())
    }

    #[test]
    fn eq_mode_input_and_feedback_match_each_deck_address() -> anyhow::Result<()> {
        let controls = generated_controls()?;
        for deck in 1_u8..=4 {
            let key_path = format!("turntable{deck}.toggleUnmixerEQMode");
            let channel = u64::from(deck - 1);
            let control = controls
                .iter()
                .find(|control| {
                    field(control, "keyPath").and_then(Value::as_string) == Some(key_path.as_str())
                        && field(control, "midiChannel").and_then(Value::as_unsigned_integer)
                            == Some(channel)
                        && field(control, "midiMessageType").and_then(Value::as_unsigned_integer)
                            == Some(1)
                        && field(control, "midiData").and_then(Value::as_unsigned_integer)
                            == Some(u64::from(EQ_MODE_NOTE))
                })
                .context("EQ mode input missing")?;
            assert!(
                field(control, "output")
                    .and_then(Value::as_dictionary)
                    .is_some()
            );
        }
        Ok(())
    }

    #[test]
    fn ext_actions_use_only_their_normal_deck_note_addresses() -> anyhow::Result<()> {
        let controls = generated_controls()?;
        let expected = [(27_u64, "controlModeThru"), (28_u64, "controlModeInternal")];
        for deck in 1_u8..=4 {
            let channel = u64::from(deck - 1);
            for (data, action) in expected {
                let key = format!("turntable{deck}.{action}");
                let matches: Vec<_> = controls
                    .iter()
                    .filter(|control| {
                        field(control, "keyPath").and_then(Value::as_string) == Some(key.as_str())
                    })
                    .collect();
                assert_eq!(matches.len(), 1);
                let control = matches[0];
                assert_eq!(
                    field(control, "midiChannel").and_then(Value::as_unsigned_integer),
                    Some(channel)
                );
                assert_eq!(
                    field(control, "midiMessageType").and_then(Value::as_unsigned_integer),
                    Some(1)
                );
                assert_eq!(
                    field(control, "midiData").and_then(Value::as_unsigned_integer),
                    Some(data)
                );
            }
        }
        for control in &controls {
            let data = field(control, "midiData").and_then(Value::as_unsigned_integer);
            let channel = field(control, "midiChannel").and_then(Value::as_unsigned_integer);
            if field(control, "midiMessageType").and_then(Value::as_unsigned_integer) == Some(1)
                && matches!(data, Some(27 | 28))
            {
                assert!(matches!(channel, Some(0..=3)));
            }
        }
        Ok(())
    }

    #[test]
    fn mode_feedback_is_boolean_and_deck_addressed() -> anyhow::Result<()> {
        let outputs = generated_outputs()?;
        for deck in 1_u8..=4 {
            for (suffix, data) in [
                ("controlModeIsThru", EXT_THRU_CC),
                ("controlModeIsInternal", INTERNAL_MODE_CC),
            ] {
                let key = format!("turntable{deck}.{suffix}");
                let matches: Vec<_> = outputs
                    .iter()
                    .filter(|output| {
                        field(output, "keyPath").and_then(Value::as_string) == Some(key.as_str())
                    })
                    .collect();
                assert_eq!(matches.len(), 1);
                let output = matches[0];
                assert_eq!(
                    field(output, "midiChannel").and_then(Value::as_unsigned_integer),
                    Some(u64::from(deck - 1))
                );
                assert_eq!(
                    field(output, "midiMessageType").and_then(Value::as_unsigned_integer),
                    Some(3)
                );
                assert_eq!(
                    field(output, "midiData").and_then(Value::as_unsigned_integer),
                    Some(u64::from(data))
                );
                assert_eq!(
                    field(output, "midiMinValue").and_then(Value::as_unsigned_integer),
                    Some(0)
                );
                assert_eq!(
                    field(output, "midiMaxValue").and_then(Value::as_unsigned_integer),
                    Some(127)
                );
                assert!(field(output, "controlType").is_none());
            }
        }
        Ok(())
    }

    #[test]
    fn generated_mapping_addresses_are_unique() -> anyhow::Result<()> {
        let controls = generated_controls()?;
        let mut addresses = BTreeSet::new();
        for control in controls {
            let channel = field(&control, "midiChannel")
                .and_then(Value::as_unsigned_integer)
                .context("midiChannel is an integer")?;
            let message_type = field(&control, "midiMessageType")
                .and_then(Value::as_unsigned_integer)
                .context("midiMessageType is an integer")?;
            let data = field(&control, "midiData")
                .and_then(Value::as_unsigned_integer)
                .context("midiData is an integer")?;
            assert!(addresses.insert((channel, message_type, data)));
        }
        Ok(())
    }

    #[test]
    fn generated_mapping_omits_retired_cc8_and_keeps_manual_scratch_cc5() -> anyhow::Result<()> {
        // Given the generated mapping for each logical deck.
        let controls = generated_controls()?;
        for deck in 1_u8..=4 {
            let key = format!("turntable{deck}.scratchingMove");
            // Then no absolute CC8 Scratch route remains.
            assert_eq!(
                controls
                    .iter()
                    .filter(|control| {
                        field(control, "keyPath").and_then(Value::as_string) == Some(key.as_str())
                            && field(control, "midiChannel").and_then(Value::as_unsigned_integer)
                                == Some(u64::from(deck - 1))
                            && field(control, "midiData").and_then(Value::as_unsigned_integer)
                                == Some(8)
                    })
                    .count(),
                0
            );
            // Manual top-touch Scratch remains on relative CC5.
            assert!(controls.iter().any(|control| {
                field(control, "keyPath").and_then(Value::as_string) == Some(key.as_str())
                    && field(control, "midiChannel").and_then(Value::as_unsigned_integer)
                        == Some(u64::from(deck - 1))
                    && field(control, "midiData").and_then(Value::as_unsigned_integer) == Some(5)
                    && field(control, "controlType").and_then(Value::as_string) == Some("rotary-64")
            }));
            let scratching_mode = format!("turntable{deck}.scratchingMode");
            assert!(controls.iter().any(|control| {
                field(control, "keyPath").and_then(Value::as_string)
                    == Some(scratching_mode.as_str())
                    && field(control, "midiChannel").and_then(Value::as_unsigned_integer)
                        == Some(u64::from(deck - 1))
                    && field(control, "midiMessageType").and_then(Value::as_unsigned_integer)
                        == Some(1)
                    && field(control, "midiData").and_then(Value::as_unsigned_integer)
                        == Some(u64::from(super::super::catalog::SCRATCHING_MODE_NOTE))
            }));
        }
        Ok(())
    }

    #[test]
    fn stem_fx_mapping_pairs_per_deck_commands_and_state_on_core_midi() -> anyhow::Result<()> {
        let controls = generated_controls()?;
        let outputs = generated_outputs()?;
        let contains = |rows: &[Value], key: &str, channel: u64, number: u64, kind: u64| {
            rows.iter().any(|row| {
                field(row, "keyPath").and_then(Value::as_string) == Some(key)
                    && field(row, "midiChannel").and_then(Value::as_unsigned_integer)
                        == Some(channel)
                    && field(row, "midiData").and_then(Value::as_unsigned_integer) == Some(number)
                    && field(row, "midiMessageType").and_then(Value::as_unsigned_integer)
                        == Some(kind)
            })
        };
        for deck in 1..=4 {
            let channel = 11 + deck;
            for slot in 1..=3 {
                let base = 32 + 5 * (slot - 1);
                assert!(contains(
                    &controls,
                    &format!("turntable{deck}.fx{slot}Routing.routingDeck"),
                    channel,
                    base,
                    1
                ));
                assert!(contains(
                    &outputs,
                    &format!("turntable{deck}.fx{slot}.routing.isDeck"),
                    channel,
                    base,
                    3
                ));
                for stem in 1..=4 {
                    assert!(contains(
                        &controls,
                        &format!("turntable{deck}.fx{slot}Routing.routingGenericChannel{stem}"),
                        channel,
                        base + stem,
                        1
                    ));
                    assert!(contains(
                        &outputs,
                        &format!("turntable{deck}.fx{slot}.routing.genericChannel{stem}"),
                        channel,
                        base + stem,
                        3
                    ));
                }
            }
            for (number, suffix) in [(47, "One"), (48, "Two"), (49, "Three"), (50, "Four")] {
                assert!(contains(
                    &outputs,
                    &format!("turntable{deck}.view.state.hasUnmixerToolTrackMode{suffix}"),
                    channel,
                    number,
                    3
                ));
            }
        }
        Ok(())
    }

    #[test]
    fn tempo_pickup_feedback_is_continuous_per_deck_on_all_backends() -> anyhow::Result<()> {
        use crate::midi_transport::Backend;
        for backend in [Backend::CoreMidi, Backend::Loopbe, Backend::Bloop] {
            let mapping = generate_for_backend(&jog::DEFAULT, backend)?;
            let outputs = field(&mapping, "outputs")
                .and_then(Value::as_array)
                .context("outputs")?;
            for deck in 1_u64..=4 {
                let key = format!("turntable{deck}.effects.tempo.currentValue");
                let matches: Vec<_> = outputs
                    .iter()
                    .filter(|out| {
                        field(out, "keyPath").and_then(Value::as_string) == Some(key.as_str())
                    })
                    .collect();
                let [out] = matches.as_slice() else {
                    anyhow::bail!("expected exactly one tempo position output for deck {deck}");
                };
                let number = |name| field(out, name).and_then(Value::as_unsigned_integer);
                let channel = if backend == Backend::CoreMidi {
                    deck - 1
                } else {
                    deck + 11
                };
                assert_eq!(number("midiChannel"), Some(channel));
                assert_eq!(number("midiMessageType"), Some(3));
                assert_eq!(number("midiData"), Some(113));
                assert_eq!(number("midiMinValue"), Some(0));
                assert_eq!(number("midiMaxValue"), Some(127));
                assert_eq!(
                    field(out, "controlType").and_then(Value::as_string),
                    Some("control")
                );
            }
        }
        Ok(())
    }

    #[test]
    fn numeric_info_outputs_use_the_declared_deck_and_global_addresses() -> anyhow::Result<()> {
        let outputs = generated_outputs()?;
        let mut addresses = BTreeSet::new();
        for output in &outputs {
            let channel = field(output, "midiChannel")
                .and_then(Value::as_unsigned_integer)
                .context("output channel")?;
            let data = field(output, "midiData")
                .and_then(Value::as_unsigned_integer)
                .context("output data")?;
            let kind = field(output, "midiMessageType")
                .and_then(Value::as_unsigned_integer)
                .context("output message type")?;
            assert!(addresses.insert((channel, kind, data)));
        }
        for deck in 1_u8..=4 {
            let channel = u64::from(deck - 1);
            for (offset, (interval, _)) in super::super::feedback::info::JUMP_INTERVALS
                .iter()
                .enumerate()
            {
                let key = format!("turntable{deck}.skipping{interval}BeatInterval");
                let data = 80 + u64::try_from(offset)?;
                assert!(outputs.iter().any(|output| {
                    field(output, "keyPath").and_then(Value::as_string) == Some(key.as_str())
                        && field(output, "midiChannel").and_then(Value::as_unsigned_integer)
                            == Some(channel)
                        && field(output, "midiMessageType").and_then(Value::as_unsigned_integer)
                            == Some(3)
                        && field(output, "midiData").and_then(Value::as_unsigned_integer)
                            == Some(data)
                }));
            }
            for (offset, (interval, _)) in super::super::feedback::info::LOOP_INTERVALS
                .iter()
                .enumerate()
            {
                let key = format!("turntable{deck}.autoLoop{interval}BeatIntervalActive");
                let data = 90 + u64::try_from(offset)?;
                assert!(outputs.iter().any(|output| {
                    field(output, "keyPath").and_then(Value::as_string) == Some(key.as_str())
                        && field(output, "midiChannel").and_then(Value::as_unsigned_integer)
                            == Some(channel)
                        && field(output, "midiMessageType").and_then(Value::as_unsigned_integer)
                            == Some(3)
                        && field(output, "midiData").and_then(Value::as_unsigned_integer)
                            == Some(data)
                }));
            }
            let key = format!("turntable{deck}.displayKeyIndex");
            assert!(outputs.iter().any(|output| {
                field(output, "keyPath").and_then(Value::as_string) == Some(key.as_str())
                    && field(output, "midiChannel").and_then(Value::as_unsigned_integer)
                        == Some(channel)
                    && field(output, "midiData").and_then(Value::as_unsigned_integer) == Some(112)
            }));
        }
        assert!(outputs.iter().any(|output| {
            field(output, "keyPath").and_then(Value::as_string)
                == Some("userDefaults.DJTempoSliderRange")
                && field(output, "midiChannel").and_then(Value::as_unsigned_integer) == Some(6)
                && field(output, "midiData").and_then(Value::as_unsigned_integer) == Some(8)
                && field(output, "controlType").and_then(Value::as_string) == Some("control")
        }));
        Ok(())
    }

    #[test]
    fn jog_overrides_change_only_native_speed_and_reaction_fields() -> anyhow::Result<()> {
        // Given defaults and a user configuration distinct from them.
        let defaults = generated_controls()?;
        let config = jog::Config {
            scratch_speed: 4.5,
            scratch_reaction: 60,
            pitch_bend_speed: 1.6,
            pitch_bend_reaction: 25,
            tt_pitch_bend_gain: 4.0,
            tt_brake_gain: Some(3.0),
            tt_nudge_gain: Some(1.5),
            tt_brake_curve_exponent: 4.0,
            tt_nudge_curve_exponent: 0.25,
            backspin_enabled: false,
            backspin_assist_enabled: true,
            backspin_assist_strength: 37,
            backspin_acceleration: 250_000.0,
            backspin_speed_increase: 2.0,
            ..jog::DEFAULT
        };
        // When the real generated mapping is serialized and read back.
        let mapping = generate_with_jog(&config)?;
        let mut bytes = Vec::new();
        mapping.to_writer_xml(&mut bytes)?;
        let parsed = Value::from_reader(Cursor::new(bytes))?;
        let controls = field(&parsed, "controls")
            .and_then(Value::as_array)
            .context("generated controls missing")?;
        assert_eq!(controls.len(), defaults.len());
        let mut changed = 0;
        // Then configured mapping parameters only modify CC 5 Scratch and bend controls.
        for (control, baseline) in controls.iter().zip(&defaults) {
            let key = field(control, "keyPath")
                .and_then(Value::as_string)
                .context("control key missing")?;
            let data = field(control, "midiData")
                .and_then(Value::as_unsigned_integer)
                .context("control data missing")?;
            let settings = if key.ends_with(".scratchingMove") && data == 5 {
                Some((config.scratch_speed, config.scratch_reaction))
            } else if key.ends_with(".pitchBendMove") {
                Some((config.pitch_bend_speed, config.pitch_bend_reaction))
            } else {
                None
            };
            if let Some((speed, reaction)) = settings {
                let actual = field(control, "rotarySensitivity")
                    .and_then(Value::as_real)
                    .context("jog speed missing")?;
                assert!((actual - speed).abs() < f64::EPSILON);
                assert_eq!(
                    field(control, "rotaryAcceleration").and_then(Value::as_unsigned_integer),
                    Some(u64::from(reaction))
                );
                let mut restored = control
                    .as_dictionary()
                    .context("control dictionary")?
                    .clone();
                for name in ["rotarySensitivity", "rotaryAcceleration"] {
                    restored.insert(
                        name.to_owned(),
                        field(baseline, name).context("default jog field")?.clone(),
                    );
                }
                assert_eq!(Value::Dictionary(restored), *baseline);
                changed += 1;
            } else {
                assert_eq!(control, baseline);
            }
        }
        assert_eq!(changed, 8);
        let base = generate()?;
        assert_eq!(field(&parsed, "outputs"), field(&base, "outputs"));
        assert_eq!(field(&parsed, "userInfo"), field(&base, "userInfo"));
        Ok(())
    }

    #[test]
    fn scratch_direction_flip_affects_manual_touch_scratch() -> anyhow::Result<()> {
        // Given a configuration that reverses only manual top-touch scratch.
        let config = jog::Config {
            scratch_direction: jog::ScratchDirection::Reversed,
            ..jog::DEFAULT
        };
        let controls = {
            let mapping = generate_with_jog(&config)?;
            let mut bytes = Vec::new();
            mapping.to_writer_xml(&mut bytes)?;
            let parsed = Value::from_reader(Cursor::new(bytes))?;
            field(&parsed, "controls")
                .and_then(Value::as_array)
                .context("generated controls missing")?
                .clone()
        };
        // When the generated manual CC 5 Scratch route is inspected.
        let control = controls
            .iter()
            .find(|control| {
                field(control, "keyPath")
                    .and_then(Value::as_string)
                    .is_some_and(|key| key.ends_with(".scratchingMove"))
                    && field(control, "midiData").and_then(Value::as_unsigned_integer) == Some(5)
            })
            .context("manual Scratch input missing")?;
        // Then its configured polarity is reflected in the mapping.
        assert_eq!(
            field(control, "flipped").and_then(Value::as_boolean),
            Some(true)
        );
        Ok(())
    }

    #[test]
    fn invalid_jog_parameters_cannot_generate_native_controls() {
        // Given invalid speed/reaction values at the export boundary.
        for config in [
            jog::Config {
                scratch_speed: 0.0,
                ..jog::DEFAULT
            },
            jog::Config {
                pitch_bend_speed: -1.0,
                ..jog::DEFAULT
            },
            jog::Config {
                scratch_speed: f64::NAN,
                ..jog::DEFAULT
            },
            jog::Config {
                pitch_bend_speed: f64::INFINITY,
                ..jog::DEFAULT
            },
            jog::Config {
                scratch_reaction: 151,
                ..jog::DEFAULT
            },
            jog::Config {
                pitch_bend_reaction: 255,
                ..jog::DEFAULT
            },
            jog::Config {
                backspin_acceleration: 0.0,
                ..jog::DEFAULT
            },
            jog::Config {
                backspin_acceleration: f64::NAN,
                ..jog::DEFAULT
            },
            jog::Config {
                backspin_speed_increase: -1.0,
                ..jog::DEFAULT
            },
            jog::Config {
                backspin_speed_increase: f64::INFINITY,
                ..jog::DEFAULT
            },
        ] {
            // When export is requested, then no mapping is returned.
            assert!(generate_with_jog(&config).is_err());
        }
    }

    #[test]
    fn encoder_actions_match_runtime_addresses_on_every_deck() -> anyhow::Result<()> {
        // Given the serialized native mapping, not a separate mock catalog.
        let controls = generated_controls()?;
        // When each normal, selection, and fixed one-beat route is resolved.
        for deck in 0_u8..4 {
            for (channel, kind, data, action) in [
                (deck, 3, 2, "skipRotary"),
                (deck, 3, 7, "skipDurationRotary"),
                (deck + 8, 1, 5, "skipForward1Beat"),
                (deck + 8, 1, 14, "skipBackward1Beat"),
                (deck, 1, 6, "autoLoopOnOff"),
                (deck + 8, 1, 6, "reloop"),
                (deck, 1, 3, "reverseHold"),
            ] {
                let key = format!("turntable{}.{action}", deck + 1);
                // Then exactly that endpoint/channel/type/data address has that action.
                assert!(controls.iter().any(|control| {
                    field(control, "keyPath").and_then(Value::as_string) == Some(key.as_str())
                        && field(control, "midiChannel").and_then(Value::as_unsigned_integer)
                            == Some(u64::from(channel))
                        && field(control, "midiMessageType").and_then(Value::as_unsigned_integer)
                            == Some(kind)
                        && field(control, "midiData").and_then(Value::as_unsigned_integer)
                            == Some(data)
                }));
            }
        }
        assert!(!controls.iter().any(|control| {
            field(control, "keyPath")
                .and_then(Value::as_string)
                .is_some_and(|key| {
                    [".loopIn", ".loopOut", ".loopInOut"]
                        .iter()
                        .any(|action| key.ends_with(action))
                })
        }));
        Ok(())
    }

    #[test]
    fn browse_polarity_is_flipped_once_on_normal_layer() -> anyhow::Result<()> {
        // Given the real generated mapping for ordinary browsing.
        let controls = generated_controls()?;
        // When every deck and modifier address is examined.
        for channel in [0_u64, 1, 2, 3] {
            let control = controls
                .iter()
                .find(|control| {
                    field(control, "midiChannel").and_then(Value::as_unsigned_integer)
                        == Some(channel)
                        && field(control, "midiMessageType").and_then(Value::as_unsigned_integer)
                            == Some(3)
                        && field(control, "midiData").and_then(Value::as_unsigned_integer)
                            == Some(3)
                })
                .context("Browse mapping missing")?;
            // Then Djay performs the single inversion; the wire remains rotary-64.
            assert_eq!(
                field(control, "flipped").and_then(Value::as_boolean),
                Some(true)
            );
            assert_eq!(
                field(control, "controlType").and_then(Value::as_string),
                Some("rotary-64")
            );
            assert_eq!(
                field(control, "keyPath").and_then(Value::as_string),
                Some("musicLibrary.libraryRotary")
            );
        }
        // Shift uses directional button pulses, never section-navigation CCs.
        assert!(!controls.iter().any(|control| {
            field(control, "keyPath").and_then(Value::as_string)
                == Some("musicLibrary.sectionRotary")
        }));
        Ok(())
    }

    #[test]
    fn cue_layers_and_library_note_swap_resolve_on_every_deck() -> anyhow::Result<()> {
        // Given the real generated mapping.
        let controls = generated_controls()?;
        for deck in 0_u64..4 {
            // When the requested note addresses are resolved.
            for (channel, number, key) in [
                (
                    deck,
                    1,
                    format!(
                        "turntable{}.cuePositionOrJumpConsideringPlayState1",
                        deck + 1
                    ),
                ),
                (deck + 8, 1, format!("turntable{}.gotoZero", deck + 1)),
                (
                    deck,
                    10,
                    String::from("musicLibrary.markUnmarkSelectedSongs"),
                ),
                (deck, 11, String::from("musicLibrary.toggleLibrarySource")),
                (deck + 8, 25, String::from("musicLibrary.nextSource")),
                (deck + 8, 26, String::from("musicLibrary.previousSource")),
            ] {
                let control = controls
                    .iter()
                    .find(|control| {
                        field(control, "midiChannel").and_then(Value::as_unsigned_integer)
                            == Some(channel)
                            && field(control, "midiMessageType")
                                .and_then(Value::as_unsigned_integer)
                                == Some(1)
                            && field(control, "midiData").and_then(Value::as_unsigned_integer)
                                == Some(number)
                    })
                    .context("requested note mapping missing")?;
                // Then each note targets the requested native action, preserving normal Cue.
                assert_eq!(
                    field(control, "keyPath").and_then(Value::as_string),
                    Some(key.as_str())
                );
            }
        }
        Ok(())
    }

    #[test]
    fn sync_layers_resolve_to_deck_sync_and_global_range_cycle() -> anyhow::Result<()> {
        // Given the serialized generated mapping.
        let controls = generated_controls()?;
        // When both Sync layers are resolved on all four decks.
        for deck in 0_u64..4 {
            for (channel, key) in [
                (deck, format!("turntable{}.bpmSync", deck + 1)),
                (deck + 8, String::from("application.tempoSliderRangeNext")),
            ] {
                let control = controls
                    .iter()
                    .find(|control| {
                        field(control, "midiChannel").and_then(Value::as_unsigned_integer)
                            == Some(channel)
                            && field(control, "midiMessageType")
                                .and_then(Value::as_unsigned_integer)
                                == Some(1)
                            && field(control, "midiData").and_then(Value::as_unsigned_integer)
                                == Some(2)
                    })
                    .context("Sync mapping missing")?;
                // Then normal Sync remains deck-specific and Shift cycles the shared range.
                assert_eq!(
                    field(control, "keyPath").and_then(Value::as_string),
                    Some(key.as_str())
                );
            }
        }
        Ok(())
    }

    #[test]
    fn generated_controls_keep_relative_and_sampler_address_semantics() -> anyhow::Result<()> {
        let controls = generated_controls()?;
        assert!(controls.iter().any(|control| {
            field(control, "keyPath").and_then(Value::as_string)
                == Some("turntable2.autoLoopDurationRotary")
                && field(control, "controlType").and_then(Value::as_string) == Some("rotary-64")
        }));
        assert!(controls.iter().any(|control| {
            field(control, "keyPath").and_then(Value::as_string)
                == Some("sampler.turntable1.player8.playingConsideringHoldSetting")
                && field(control, "midiData").and_then(Value::as_unsigned_integer) == Some(55)
        }));
        assert!(controls.iter().any(|control| {
            field(control, "keyPath").and_then(Value::as_string)
                == Some("sampler.turntable2.player1.playingConsideringHoldSetting")
                && field(control, "midiData").and_then(Value::as_unsigned_integer) == Some(48)
        }));
        Ok(())
    }

    #[test]
    fn macos_mute_fx_has_one_global_action_and_feedback_address() -> anyhow::Result<()> {
        for (entries, key, channel, family, data) in [
            (
                generated_controls()?,
                "mixer.toggleUnmixerMuteFxEnabled",
                4,
                1,
                4,
            ),
            (
                generated_outputs()?,
                "turntable1.unmixer.muteWithFx",
                6,
                3,
                9,
            ),
        ] {
            let addresses: Vec<_> = entries
                .iter()
                .filter(|entry| field(entry, "keyPath").and_then(Value::as_string) == Some(key))
                .map(|entry| {
                    ["midiChannel", "midiMessageType", "midiData"]
                        .map(|name| field(entry, name).and_then(Value::as_unsigned_integer))
                })
                .collect();
            assert_eq!(addresses, [[Some(channel), Some(family), Some(data)]]);
        }
        Ok(())
    }

    #[test]
    fn outputs_exclude_shifted_duplicate_and_local_addresses() -> anyhow::Result<()> {
        let outputs: Vec<_> = generated_controls()?
            .into_iter()
            .filter(|control| field(control, "output").is_some())
            .collect();
        let mut addresses = BTreeSet::new();
        for output in &outputs {
            let channel = field(output, "midiChannel")
                .and_then(Value::as_unsigned_integer)
                .context("output midiChannel is an integer")?;
            let message_type = field(output, "midiMessageType")
                .and_then(Value::as_unsigned_integer)
                .context("output midiMessageType is an integer")?;
            let data = field(output, "midiData")
                .and_then(Value::as_unsigned_integer)
                .context("output midiData is an integer")?;
            assert!(addresses.insert((channel, message_type, data)));
            assert!(!(8..=11).contains(&channel));
            assert!(message_type != 1 || !(0..=3).contains(&channel) || !(36..=39).contains(&data));
            assert!(!(channel == 4 && data >= 80));
            assert!(!(channel == 5 && data <= 3));
        }
        for channel in 0..=3 {
            for data in 0..=4 {
                assert!(addresses.contains(&(channel, 1, data)));
            }
            for data in [6, 8, 15, 16, 17, 18, 19, 32, 33, 34, 35] {
                assert!(addresses.contains(&(channel, 1, data)));
            }
            for data in 40..=63 {
                assert!(addresses.contains(&(channel, 1, data)));
            }
        }
        for data in 0..=3 {
            assert!(addresses.contains(&(4, 1, data)));
        }
        Ok(())
    }

    #[test]
    fn shifted_fx_browsing_maps_relative_selectors_without_pickup() -> anyhow::Result<()> {
        // Given the serialized mapping that Djay consumes.
        let controls = generated_controls()?;
        // When resolving each emitted browse address for all target decks.
        for deck in 1_u64..=4 {
            for slot in 1_u64..=3 {
                let matches: Vec<_> = controls
                    .iter()
                    .filter(|control| {
                        field(control, "midiChannel").and_then(Value::as_unsigned_integer)
                            == Some(deck + 7)
                            && field(control, "midiMessageType")
                                .and_then(Value::as_unsigned_integer)
                                == Some(3)
                            && field(control, "midiData").and_then(Value::as_unsigned_integer)
                                == Some(31 + slot)
                    })
                    .collect();
                // Then precisely one native stepped selector owns the rotary-64 address.
                assert_eq!(matches.len(), 1);
                let control = matches[0];
                assert_eq!(
                    field(control, "keyPath").and_then(Value::as_string),
                    Some(format!("turntable{deck}.fx{slot}SelectRotary").as_str())
                );
                assert_eq!(
                    field(control, "controlType").and_then(Value::as_string),
                    Some("rotary-64")
                );
                assert!(field(control, "pickupMode").is_none());
                assert!(field(control, "output").is_none());
            }
        }
        Ok(())
    }

    #[test]
    fn fx_absolute_feedback_has_one_canonical_address_with_pickup_on_both_strips()
    -> anyhow::Result<()> {
        // Given the serialized mapping consumed by Djay.
        let controls = generated_controls()?;
        let generated = generate()?;
        let outputs = field(&generated, "outputs")
            .and_then(Value::as_array)
            .context("outputs")?;
        // When each FX parameter and wet/dry alias is resolved on every deck.
        for channel in 0_u64..4 {
            for data in 32_u64..38 {
                let output = outputs
                    .iter()
                    .find(|output| {
                        field(output, "midiChannel").and_then(Value::as_unsigned_integer)
                            == Some(channel)
                            && field(output, "midiData").and_then(Value::as_unsigned_integer)
                                == Some(data)
                    })
                    .context("canonical FX model value output missing")?;
                let index = data - 32;
                let key = format!(
                    "turntable{}.fx{}.{}",
                    channel + 1,
                    index % 3 + 1,
                    if index < 3 {
                        "parameterValue"
                    } else {
                        "wetDryValue"
                    }
                );
                assert_eq!(
                    field(output, "keyPath").and_then(Value::as_string),
                    Some(key.as_str())
                );
                assert_eq!(
                    field(output, "controlType").and_then(Value::as_string),
                    Some("control")
                );
                for address in [data, data + 8] {
                    let control = controls
                        .iter()
                        .find(|control| {
                            field(control, "midiChannel").and_then(Value::as_unsigned_integer)
                                == Some(channel)
                                && field(control, "midiMessageType")
                                    .and_then(Value::as_unsigned_integer)
                                    == Some(3)
                                && field(control, "midiData").and_then(Value::as_unsigned_integer)
                                    == Some(address)
                        })
                        .context("FX absolute mapping missing")?;
                    // Then both aliases use native pickup but only canonical CCs return values.
                    assert_eq!(
                        field(control, "pickupMode").and_then(Value::as_boolean),
                        Some(true)
                    );
                    assert!(field(control, "output").is_none());
                }
            }
        }
        Ok(())
    }

    #[test]
    fn binary_and_colored_pad_outputs_have_distinct_value_configuration() -> anyhow::Result<()> {
        let outputs: Vec<_> = generated_controls()?
            .into_iter()
            .filter(|control| field(control, "output").is_some())
            .collect();
        for output in outputs {
            let data = field(&output, "midiData")
                .and_then(Value::as_unsigned_integer)
                .context("output midiData is an integer")?;
            let channel = field(&output, "midiChannel")
                .and_then(Value::as_unsigned_integer)
                .context("output midiChannel is an integer")?;
            if (40..=47).contains(&data) && channel <= 3 {
                let config = field(&output, "output")
                    .and_then(Value::as_dictionary)
                    .context("hotcue output configuration is a dictionary")?;
                assert!(config.is_empty());
            } else if field(&output, "controlType").and_then(Value::as_string) != Some("control") {
                let config = field(&output, "output")
                    .and_then(Value::as_dictionary)
                    .context("binary output configuration is a dictionary")?;
                assert_eq!(
                    config
                        .get("midiMinValue")
                        .and_then(Value::as_unsigned_integer),
                    Some(0)
                );
                assert_eq!(
                    config
                        .get("midiMaxValue")
                        .and_then(Value::as_unsigned_integer),
                    Some(127)
                );
            }
        }
        Ok(())
    }

    #[test]
    fn meter_load_and_playback_outputs_route_by_deck() -> anyhow::Result<()> {
        let outputs = generated_outputs()?;
        for deck in 1_u8..=4 {
            let meter_key = format!("turntable{deck}.monoMeter");
            let load_key = format!("turntable{deck}.song.loadingSuccess");
            let playing_key = format!("turntable{deck}.playing");
            let playing = outputs
                .iter()
                .find(|output| {
                    field(output, "keyPath").and_then(Value::as_string) == Some(&playing_key)
                })
                .context("raw playing output exists")?;
            assert_eq!(
                field(playing, "midiData").and_then(Value::as_unsigned_integer),
                Some(u64::from(deck + 3))
            );
            let meter = outputs
                .iter()
                .find(|output| {
                    field(output, "keyPath").and_then(Value::as_string) == Some(&meter_key)
                })
                .context("deck meter output exists")?;
            let load = outputs
                .iter()
                .find(|output| {
                    field(output, "keyPath").and_then(Value::as_string) == Some(&load_key)
                })
                .context("deck load output exists")?;
            for (output, message_type, data) in [
                (meter, 3, deck - 1),
                (load, 1, deck - 1),
                (playing, 3, deck + 3),
            ] {
                assert_eq!(
                    field(output, "midiChannel").and_then(Value::as_unsigned_integer),
                    Some(6)
                );
                assert_eq!(
                    field(output, "midiData").and_then(Value::as_unsigned_integer),
                    Some(u64::from(data))
                );
                assert_eq!(
                    field(output, "midiMessageType").and_then(Value::as_unsigned_integer),
                    Some(message_type)
                );
                assert_eq!(
                    field(output, "midiMinValue").and_then(Value::as_unsigned_integer),
                    Some(0)
                );
                assert_eq!(
                    field(output, "midiMaxValue").and_then(Value::as_unsigned_integer),
                    Some(127)
                );
            }
            assert_eq!(
                field(meter, "controlType").and_then(Value::as_string),
                Some("control")
            );
        }
        Ok(())
    }

    #[test]
    fn serialized_root_contains_native_pad_palette() -> anyhow::Result<()> {
        let mapping = generated_plist()?;
        let root = mapping.as_dictionary().context("root is a dictionary")?;
        let user_info = root
            .get("userInfo")
            .and_then(Value::as_dictionary)
            .context("userInfo is a dictionary")?;
        assert_eq!(
            user_info
                .get("padColorOff")
                .and_then(Value::as_unsigned_integer),
            Some(0)
        );
        assert_eq!(
            user_info
                .get("padColorWhiteActive")
                .and_then(Value::as_unsigned_integer),
            Some(u64::from(PAD_WHITE_TOKEN))
        );
        let colors = user_info
            .get("padColorsActive")
            .and_then(Value::as_array)
            .context("padColorsActive is an array")?;
        assert_eq!(
            colors
                .iter()
                .map(|value| value
                    .as_unsigned_integer()
                    .context("palette token is integer"))
                .collect::<anyhow::Result<Vec<_>>>()?,
            PAD_COLOR_TOKENS
                .iter()
                .map(|token| u64::from(*token))
                .collect::<Vec<_>>()
        );
        Ok(())
    }
}
