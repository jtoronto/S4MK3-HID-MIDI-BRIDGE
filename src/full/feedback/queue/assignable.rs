//! Compare each serialized BLOOP reply to the native assignable cache contract.
use super::*;
use crate::full::{jog, mapping};
use anyhow::Context as _;
use plist::{Dictionary, Value};
use std::collections::{BTreeMap, BTreeSet};

type Favorites = BTreeMap<(String, u8), [u8; 3]>;

fn packet(row: &Dictionary, parent: Option<&Dictionary>) -> anyhow::Result<[u8; 3]> {
    let field = |key| -> anyhow::Result<u8> {
        Ok(u8::try_from(
            row.get(key)
                .or_else(|| parent?.get(key))
                .and_then(Value::as_unsigned_integer)
                .context("missing address")?,
        )?)
    };
    let family = match field("midiMessageType")? {
        1 => 0x90,
        3 => 0xb0,
        _ => anyhow::bail!("unknown message type"),
    };
    let channel = field("midiChannel")?;
    let number = field("midiData")?;
    assert!(channel < 16 && number < 128);
    // Tempo range is an enumerated value; 127 would leave it unknown.
    Ok([
        family | channel,
        number,
        if (family | channel, number) == (0xb6, 8) {
            13
        } else {
            127
        },
    ])
}

fn serialized(backend: Backend) -> anyhow::Result<Value> {
    let mut xml = Vec::new();
    mapping::generate_assignable(&jog::DEFAULT, backend)?.to_writer_xml(&mut xml)?;
    Ok(Value::from_reader(std::io::Cursor::new(xml))?)
}

// A single active favorite must drive the next physical browse step on exactly
// the indicated deck and slot, even across a remapped command boundary.
fn check_favorite(
    row: &Dictionary,
    state: &FeedbackState,
    commands: &Favorites,
) -> anyhow::Result<()> {
    use crate::full::Translator;
    let key = row["keyPath"].as_string().context("favorite action")?;
    let (deck, slot) = key
        .trim_start_matches("turntable")
        .trim_end_matches("SelectFavorite")
        .split_once(".fx")
        .context("deck and slot")?;
    let deck = deck.parse::<usize>()? - 1;
    let slot = slot.parse::<usize>()? - 1;
    let index = u8::try_from(
        row["actionParameter"]
            .as_unsigned_integer()
            .context("index")?,
    )?;
    let mut translator = Translator {
        core_midi_addresses: false,
        fx: [1 << deck, 0],
        ..Translator::default()
    };
    translator.settings.favorites = true;
    let mut output = Vec::new();
    translator.browse_fx(0, slot, 64, Some(state), &mut output)?;
    let (value, next) = if index == 63 {
        (60, 62)
    } else {
        (68, index + 1)
    };
    translator.browse_fx(0, slot, value, Some(state), &mut output)?;
    let [status, number, velocity] = commands[&(key.to_owned(), next)];
    assert_eq!(
        output,
        [[status, number, velocity], [status - 16, number, 0]],
        "{key} {index}"
    );
    Ok(())
}

fn favorite_commands(shared: &Dictionary) -> anyhow::Result<Favorites> {
    let mut commands = Favorites::new();
    for control in shared["controls"].as_array().context("controls")? {
        let row = control.as_dictionary().context("control")?;
        let key = row["keyPath"].as_string().context("key")?;
        if key.ends_with("SelectFavorite") {
            let index = u8::try_from(
                row["actionParameter"]
                    .as_unsigned_integer()
                    .context("favorite index")?,
            )?;
            commands.insert((key.to_owned(), index), packet(row, None)?);
        }
    }
    assert_eq!(commands.len(), 4 * 3 * 64);
    Ok(commands)
}

#[test]
fn bloop_routes_every_reply_to_its_native_cache_address_and_rejects_echoes() -> anyhow::Result<()> {
    let native = serialized(Backend::CoreMidi)?;
    let shared = serialized(Backend::Bloop)?;
    let native = native.as_dictionary().context("CoreMIDI mapping")?;
    let shared = shared.as_dictionary().context("BLOOP mapping")?;
    assert_eq!(native["name"], shared["name"]);
    let (queue, ingress) = Queue::new(Backend::Bloop, true);
    let mut decoder = Decoder::default();
    let mut commands = BTreeSet::new();
    let favorites = favorite_commands(shared)?;
    let mut replies = BTreeSet::new();
    for section in ["controls", "outputs"] {
        let rows = shared[section].as_array().context("wire rows")?;
        let reference = native[section].as_array().context("native rows")?;
        assert_eq!(rows.len(), reference.len());
        for (row, original) in rows.iter().zip(reference) {
            let row = row.as_dictionary().context("wire row")?;
            let original = original.as_dictionary().context("native row")?;
            let key = row["keyPath"].as_string().context("key")?;
            let (wire, canonical) = if section == "controls" {
                assert_eq!(row["keyPath"], original["keyPath"]);
                assert_eq!(row.get("actionParameter"), original.get("actionParameter"));
                let [status, number, value] = packet(row, None)?;
                assert!(commands.insert((status, number)), "{key}");
                ingress.feed(&mut decoder, &[status, number, value, number, 0]);
                if status < 0xb0 {
                    ingress.feed(&mut decoder, &[status - 16, number, 64]);
                }
                assert!(queue.receiver.is_empty(), "echo {key} {status:x}/{number}");
                let Some(output) = original.get("output") else {
                    assert!(!row.contains_key("output"));
                    continue;
                };
                (
                    packet(
                        row["output"].as_dictionary().context("explicit reply")?,
                        None,
                    )?,
                    packet(
                        output.as_dictionary().context("native reply")?,
                        Some(original),
                    )?,
                )
            } else {
                let expected = original["keyPath"]
                    .as_string()
                    .context("native key")?
                    .replace(".playing", ".isPlaying");
                assert_eq!(key, expected);
                (packet(row, None)?, packet(original, None)?)
            };
            assert!(
                replies.insert((wire[0], wire[1])),
                "duplicate {key} {wire:?}"
            );
            ingress.feed(&mut decoder, &wire);
            let actual = queue
                .receiver
                .try_recv()
                .with_context(|| format!("{key} {wire:?}"))?;
            assert_eq!(
                [actual.status, actual.number, actual.value],
                canonical,
                "{key}"
            );
            let mut state = FeedbackState::default();
            assert!(
                state.apply(actual, Duration::ZERO),
                "no cache change for {key} {wire:?}"
            );
            if key.ends_with("SelectFavorite") {
                check_favorite(row, &state, &favorites)?;
            }
        }
    }
    assert!(commands.is_disjoint(&replies));
    // Every accepted address must have a declaration, including Note Off aliases.
    for family in [0x80, 0x90, 0xb0] {
        for channel in 0..16 {
            for number in 0..128 {
                let status = family | channel;
                ingress.feed(&mut decoder, &[status, number, 0]);
                let expected = replies.contains(&(family.max(0x90) | channel, number));
                assert_eq!(
                    queue.receiver.try_recv().is_ok(),
                    expected,
                    "{status:x}/{number}"
                );
            }
        }
    }
    assert_eq!((commands.len(), replies.len()), (1563, 1279));
    Ok(())
}

#[test]
fn bloop_startup_waits_for_both_profiles_of_feedback_in_either_order() -> anyhow::Result<()> {
    use crate::full::{Control, Djay6Profile, FxSync, Translator};
    let profile = Djay6Profile {
        assignable: true,
        fx_retarget: crate::args::FxRetarget::Pickup,
        osc_port: None,
        refresh_loop_size: false,
        fx_config: None,
    };
    let shared = &[0xb6, 4, 0, 0xbc, 35, 64][..];
    for specific in [&[0xbc, 5, 0], &[0xbd, 6, 0], &[0xb4, 32, 30], &[0xb7, 0, 1]] {
        for (first, second) in [(shared, &specific[..]), (&specific[..], shared)] {
            let (queue, ingress) = Queue::new(Backend::Bloop, true);
            let mut decoder = Decoder::default();
            let mut feedback = FeedbackState::default();
            let mut translator = Translator {
                core_midi_addresses: false,
                fx_sync: FxSync::new(Backend::Bloop, Some(&profile)),
                ..Translator::default()
            };
            translator.observe_analog(&[
                Control::Slider("fx1_knob_1", 0.0),
                Control::Slider("fx2_knob_2", 1.0),
            ])?;
            for (index, bytes) in [first, first, second, second, first]
                .into_iter()
                .enumerate()
            {
                ingress.feed(&mut decoder, bytes);
                queue.drain(&mut feedback, Duration::ZERO)?;
                let mut output = Vec::new();
                translator.sync_front_panel(&feedback, &mut output)?;
                translator.sync_fx_snapshots(translator.fx, translator.fx_positions, &mut output);
                if index == 2 {
                    assert_eq!(output, [[0xb0, 104, 0], [0xb1, 105, 127]]);
                } else {
                    assert!(output.is_empty());
                }
            }
        }
    }
    Ok(())
}

#[test]
fn shared_feedback_cannot_trigger_takeover_or_opt_in_loop_refresh() -> anyhow::Result<()> {
    use crate::full::{
        Control, Djay6Profile, FxSync, Translator, feedback::osc::Drain, loop_refresh::Refresh,
    };
    let profile = Djay6Profile {
        assignable: true,
        fx_retarget: crate::args::FxRetarget::Takeover,
        osc_port: std::num::NonZeroU16::new(19100),
        refresh_loop_size: true,
        fx_config: None,
    };
    let playback = &[0xb6, 4, 0][..];
    let assignable = &[0xbc, 5, 0][..];
    for (first, second) in [(playback, assignable), (assignable, playback)] {
        let (queue, ingress) = Queue::new(Backend::Bloop, true);
        let mut decoder = Decoder::default();
        let mut feedback = FeedbackState::default();
        let mut translator = Translator {
            core_midi_addresses: false,
            fx_sync: FxSync::new(Backend::Bloop, Some(&profile)),
            ..Translator::default()
        };
        let mut refresh = Refresh::default();
        let mut expired = Refresh::default();
        let live = Drain {
            traffic: true,
            ..Drain::default()
        };
        let mut output = Vec::new();
        // A loop off, slot two enabled on A and disabled on B.
        ingress.feed(&mut decoder, &[0x9c, 6, 0, 34, 127, 0x9d, 34, 0]);
        ingress.feed(&mut decoder, first);
        queue.drain(&mut feedback, Duration::ZERO)?;
        translator.sync_front_panel(&feedback, &mut output)?;
        for attempt in [&mut refresh, &mut expired] {
            assert_eq!(
                attempt.step(Duration::ZERO, &feedback, &live, &translator.fx_sync),
                None
            );
        }
        let join = |down| Control::Button("mixer_ch2_fx1", down);
        for down in [true, false, true, false] {
            translator.translate_with_feedback(
                &[join(down)],
                None,
                Some(&feedback),
                &mut output,
            )?;
        }
        assert!(output.is_empty());
        ingress.feed(&mut decoder, second);
        let now = Duration::from_millis(50);
        queue.drain(&mut feedback, now)?;
        translator.sync_front_panel(&feedback, &mut output)?;
        assert!(output.is_empty(), "must not replay a prior join");
        assert_eq!(
            refresh.step(now, &feedback, &live, &translator.fx_sync),
            Some([0xb0, 1, 65])
        );
        assert_eq!(
            expired.step(
                Duration::from_secs(5),
                &feedback,
                &live,
                &translator.fx_sync
            ),
            None
        );
        translator.translate_with_feedback(&[join(true)], None, Some(&feedback), &mut output)?;
        assert_eq!(output, [[0x91, 34, 127], [0x81, 34, 0]]);
    }
    Ok(())
}

#[test]
fn inactive_first_favorite_drives_deck_d_slot_three_without_a_pfl_echo() -> anyhow::Result<()> {
    use crate::full::Translator;
    let (queue, ingress) = Queue::new(Backend::Bloop, true);
    let mut decoder = Decoder::default();
    let mut feedback = FeedbackState::default();
    let mut translator = Translator {
        core_midi_addresses: false,
        fx: [8, 0],
        ..Translator::default()
    };
    translator.settings.favorites = true;
    let mut output = Vec::new();
    translator.browse_fx(0, 2, 64, Some(&feedback), &mut output)?;
    ingress.feed(&mut decoder, &[0xb7, 0, 1]);
    assert_eq!(queue.drain(&mut feedback, Duration::ZERO)?, 1);
    translator.browse_fx(0, 2, 68, Some(&feedback), &mut output)?;
    assert_eq!(output, [[0x93, 122, 127], [0x83, 122, 0]]);
    for command in output {
        ingress.feed(&mut decoder, &command);
    }
    assert!(queue.receiver.is_empty());
    assert_eq!(feedback.notes[4][0], None);
    Ok(())
}

#[test]
fn four_deck_dry_wet_sweep_survives_bloop_echoes_and_reordered_replies() -> anyhow::Result<()> {
    use crate::full::{Control, Translator, djay6};
    let (queue, ingress) = Queue::new(Backend::Bloop, true);
    let mut decoder = Decoder::default();
    let mut state = FeedbackState::default();
    let mut translator = Translator {
        core_midi_addresses: false,
        djay6_mixer: Some(djay6::Mixer::new(true)),
        fx: [0b1111, 0],
        ..Translator::default()
    };
    let knob = |value: u8| Control::Slider("fx1_dry_wet", f32::from(value) / 127.0);
    translator.observe_analog(&[knob(0)])?;
    for deck in 0..4 {
        ingress.feed(&mut decoder, &[0xbc | deck, 35, 0, 36, 0, 37, 0]);
    }
    assert_eq!(queue.drain(&mut state, Duration::ZERO)?, 12);
    translator.sync_front_panel(&state, &mut Vec::new())?;
    let mut previous = Vec::new();
    for value in (4..=124)
        .step_by(4)
        .chain([127])
        .chain((0..=124).rev().step_by(4))
    {
        translator.jog_now += Duration::from_millis(8);
        let mut output = Vec::new();
        translator.translate_with_feedback(&[knob(value)], None, Some(&state), &mut output)?;
        assert_eq!(output.len(), 12, "position {value}");
        for deck in 0..4 {
            for cc in 35..=37 {
                assert!(output.contains(&[0xb0 | deck, cc, value]));
            }
        }
        for command in &output {
            ingress.feed(&mut decoder, command);
        }
        assert!(queue.receiver.is_empty());
        // Deliver the newest report first, then a stale one outside the
        // one-unit pickup tolerance. Both must be observed, not coalesced.
        for batch in [&output, &previous] {
            for &[status, number, amount] in batch {
                ingress.feed(&mut decoder, &[status + 12, number, amount]);
            }
            assert_eq!(queue.drain(&mut state, translator.jog_now)?, batch.len());
            translator.sync_front_panel(&state, &mut Vec::new())?;
        }
        previous = output;
    }
    // The final 4 was sent 8 ms before zero. At 101 ms the same report
    // must instead act like a software edit and re-arm pickup on all slots.
    translator.jog_now += Duration::from_millis(93);
    for value in [0, 4] {
        for deck in 0..4 {
            ingress.feed(
                &mut decoder,
                &[0xbc | deck, 35, value, 36, value, 37, value],
            );
        }
        assert_eq!(queue.drain(&mut state, translator.jog_now)?, 12);
        translator.sync_front_panel(&state, &mut Vec::new())?;
    }
    let mut output = Vec::new();
    translator.translate_with_feedback(&[knob(1)], None, Some(&state), &mut output)?;
    assert!(output.is_empty());
    translator.translate_with_feedback(&[knob(4)], None, Some(&state), &mut output)?;
    assert_eq!(output.len(), 12);
    Ok(())
}

#[test]
fn magic_off_requires_independent_feedback_and_only_updates_the_reported_deck() -> anyhow::Result<()>
{
    for assignable in [true, false] {
        let (queue, ingress) = Queue::new(Backend::Bloop, assignable);
        let mut decoder = Decoder::default();
        let mut state = FeedbackState::default();
        ingress.feed(&mut decoder, &[0xbc, 117, 127, 0xbd, 117, 127]);
        // Toggle press/release, a pad release and a non-binary CC cannot imply off.
        ingress.feed(
            &mut decoder,
            &[0x91, 76, 127, 0x81, 76, 0, 0x8d, 40, 0, 0xbd, 117, 1],
        );
        queue.drain(&mut state, Duration::ZERO)?;
        assert_eq!(
            state.magic_cue,
            [
                assignable.then_some(true),
                assignable.then_some(true),
                None,
                None
            ]
        );
        ingress.feed(&mut decoder, &[0xbd, 117, 0]);
        queue.drain(&mut state, Duration::ZERO)?;
        assert_eq!(
            state.magic_cue,
            [
                assignable.then_some(true),
                assignable.then_some(false),
                None,
                None
            ]
        );
    }
    Ok(())
}
