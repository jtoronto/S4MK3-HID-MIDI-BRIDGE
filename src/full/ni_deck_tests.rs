use super::{Deck, Translator, feedback::FeedbackState, leds::LedConfig};

#[test]
fn bloop_ni_warns_on_the_focused_deck_but_never_flashes_for_a_loop() -> anyhow::Result<()> {
    use super::feedback::Decoder;
    use crate::{midi_layout, midi_transport::Backend};
    use s4mk3_hid_midi_bridge::screens::DeckRing;
    use std::time::Duration;

    let mut translator = Translator {
        core_midi_addresses: false,
        ..Translator::default()
    };
    let mut feedback = FeedbackState::default();
    let mut decoder = Decoder::default();
    let mut receive = |feedback: &mut FeedbackState, bytes: &[u8]| {
        decoder.feed(bytes, |message| {
            if let Some(reply) = midi_layout::normalize_profile(Backend::Bloop, true, message) {
                feedback.apply(reply, Duration::ZERO);
            }
        });
    };
    // Deck C loaded, Internal, paused, looping; warning initially off.
    receive(
        &mut feedback,
        &[0x96, 2, 127, 0xbe, 22, 127, 0xb6, 6, 0, 0x9e, 6, 127],
    );
    translator.sync_front_panel(&feedback, &mut Vec::new())?;
    let mut colors = LedConfig::default();
    let steady = Some(DeckRing::Steady(
        colors.deck_colors[2].base() + colors.palette_active_intensity,
    ));
    let left =
        |t: &Translator, f: &FeedbackState, c: &LedConfig| t.ni_deck_output(f, c, true)[0].ring;
    translator.decks[0] = Deck::C;
    assert_eq!(left(&translator, &feedback, &colors), steady);
    receive(&mut feedback, &[0x9e, 118, 127]);
    for (millis, color) in [0, 250, 500].into_iter().zip(colors.track_end_colors) {
        translator.jog_now = Duration::from_millis(millis);
        assert_eq!(
            left(&translator, &feedback, &colors),
            Some(DeckRing::Flash(
                color.base() + colors.palette_active_intensity
            ))
        );
    }
    assert_eq!(
        translator.ni_deck_output(&feedback, &colors, false)[0].ring,
        None
    );
    translator.decks[0] = Deck::A;
    assert_eq!(left(&translator, &feedback, &colors), None);
    translator.decks[0] = Deck::C;
    colors.track_end_enabled = false;
    assert_eq!(left(&translator, &feedback, &colors), steady);
    colors.track_end_enabled = true;
    receive(&mut feedback, &[0x8e, 118, 64]);
    assert_eq!(left(&translator, &feedback, &colors), steady);
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn macos_ni_loop_flash_follows_focused_deck_and_clears_on_exit() {
    use s4mk3_hid_midi_bridge::screens::DeckRing;

    let mut colors = LedConfig::default();
    let mut translator = Translator {
        decks: [Deck::A, Deck::B],
        ..Translator::default()
    };
    let mut feedback = FeedbackState::default();
    feedback.loaded = [Some(true); 4];
    feedback.internal = [Some(true); 4];
    feedback.playing = [Some(false); 4];
    let steady = |deck: usize| {
        Some(DeckRing::Steady(
            colors.deck_colors[deck].base() + colors.palette_active_intensity,
        ))
    };
    let flash = Some(DeckRing::Flash(
        colors.loop_color.base() + colors.palette_active_intensity,
    ));
    let rings = |t: &Translator, f: &FeedbackState, c: &LedConfig| {
        t.ni_deck_output(f, c, true).map(|side| side.ring)
    };

    let [a, b, c] = [0, 1, 2].map(steady);
    assert_eq!(rings(&translator, &feedback, &colors), [a, b]);
    feedback.notes[0][6] = Some(127);
    assert_eq!(rings(&translator, &feedback, &colors), [flash, b]);
    translator.decks[0] = Deck::C;
    assert_eq!(rings(&translator, &feedback, &colors), [c, b]);
    translator.decks[0] = Deck::A;
    colors.loop_enabled = false;
    assert_eq!(rings(&translator, &feedback, &colors), [a, b]);
    colors.loop_enabled = true;
    feedback.notes[0][6] = Some(0);
    assert_eq!(rings(&translator, &feedback, &colors), [a, b]);
}

#[test]
fn ni_output_tracks_confirmed_feedback_for_the_deck_on_each_physical_side() -> anyhow::Result<()> {
    let colors = LedConfig::default();
    let mut translator = Translator {
        decks: [Deck::C, Deck::D],
        motor_enabled: [true, true],
        ..Translator::default()
    };
    let mut feedback = FeedbackState::default();
    let mut midi = Vec::new();
    let mut desired = |translator: &mut Translator, feedback: &FeedbackState, fresh| {
        midi.clear();
        translator.sync_front_panel(feedback, &mut midi)?;
        Ok::<_, anyhow::Error>(translator.ni_deck_output(feedback, &colors, fresh))
    };

    let unknown = desired(&mut translator, &feedback, true)?;
    assert!(
        unknown
            .iter()
            .all(|side| !side.playing && side.ring.is_none())
    );
    feedback.loaded = [Some(true); 4];
    feedback.internal = [Some(true); 4];
    feedback.playing = [Some(true), Some(true), Some(false), Some(true)];
    let right = desired(&mut translator, &feedback, true)?;
    assert_eq!(right.map(|side| side.playing), [false, true]);
    assert_eq!(
        right.map(|side| side.ring),
        [2, 3].map(|deck| {
            Some(s4mk3_hid_midi_bridge::screens::DeckRing::Steady(
                colors.deck_colors[deck].base() + colors.palette_active_intensity,
            ))
        })
    );

    feedback.playing[2] = Some(true);
    assert_eq!(
        desired(&mut translator, &feedback, true)?.map(|side| side.playing),
        [true, true]
    );
    feedback.thru[3] = Some(true);
    let left = desired(&mut translator, &feedback, true)?;
    assert_eq!(left.map(|side| side.playing), [true, false]);
    assert_eq!(left[1].ring, None);
    assert_eq!(
        desired(&mut translator, &feedback, false)?,
        [s4mk3_hid_midi_bridge::screens::DeckOutput::default(); 2]
    );
    Ok(())
}

#[test]
fn jog_output_requires_selected_deck_playback_and_fresh_input() -> anyhow::Result<()> {
    let colors = LedConfig::default();
    let mut translator = Translator {
        decks: [Deck::C, Deck::D],
        ..Translator::default()
    };
    let mut feedback = FeedbackState::default();
    feedback.loaded = [Some(true); 4];
    feedback.internal = [Some(true); 4];
    feedback.playing = [Some(false), Some(false), Some(true), Some(true)];
    translator.sync_front_panel(&feedback, &mut Vec::new())?;
    let output = translator.ni_deck_output(&feedback, &colors, true);
    assert_eq!(output.map(|side| side.turntable), [false, false]);
    assert_eq!(output.map(|side| side.playing), [true, true]);
    feedback.playing[2] = None;
    feedback.loaded[3] = None;
    translator.sync_front_panel(&feedback, &mut Vec::new())?;
    assert_eq!(
        translator
            .ni_deck_output(&feedback, &colors, true)
            .map(|side| side.playing),
        [false, false]
    );
    assert_eq!(
        translator.ni_deck_output(&feedback, &colors, false),
        [s4mk3_hid_midi_bridge::screens::DeckOutput::default(); 2]
    );
    Ok(())
}
