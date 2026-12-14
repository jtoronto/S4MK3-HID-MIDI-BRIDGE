//! Dedicated receiver for the Windows startup experiment. No MIDI output.

use std::io::Write as _;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context as _, ensure};
use clap::Parser as _;
use serde::Serialize;

use super::feedback::{Decoder, FeedbackState, Message};
use crate::midi_transport::{self, BLOOP_PORT, Backend};

#[derive(clap::Parser)]
#[command(about = "Receive-only djay 6 startup measurement. Launch via StartupProbe.exe.")]
struct Options {
    #[arg(long)]
    mode: Mode,
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..=30))]
    seconds: u64,
    #[arg(long, default_value_t = 500, value_parser = clap::value_parser!(u64).range(1..=5000))]
    delay_ms: u64,
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum Mode {
    Current,
    Prepared,
    Delayed,
}

#[derive(Default, Serialize)]
struct Observation {
    first_feedback_us: Option<u128>,
    first_playback_us: Option<u128>,
    first_assignable_fx_us: Option<u128>,
    accepted: u64,
    rejected: u64,
    #[serde(skip)]
    state: FeedbackState,
}

impl Observation {
    fn record(&mut self, time: Duration, wire: Message) {
        let Some(message) = crate::midi_layout::normalize_profile(Backend::Bloop, true, wire)
        else {
            self.rejected += 1;
            return;
        };
        self.accepted += 1;
        self.first_feedback_us.get_or_insert(time.as_micros());
        self.state.apply(message, time);
        if self.state.playback_received {
            self.first_playback_us.get_or_insert(time.as_micros());
        }
        if self.state.assignable_fx_received {
            self.first_assignable_fx_us.get_or_insert(time.as_micros());
        }
    }

    fn report(&self) -> serde_json::Value {
        let state = &self.state;
        serde_json::json!({
            "feedback": self,
            "playing": state.playing,
            "loaded": state.loaded,
            "internal": state.internal,
            "thru": state.thru,
            "mixer_enabled": state.mixer_enabled,
            "fx_values": state.fx_values,
            "magic_cue": state.magic_cue,
            "eq_mode": state.eq_mode,
        })
    }
}

pub fn run() -> anyhow::Result<()> {
    let options = Options::try_parse()?;
    Backend::Bloop.validate_runtime()?;
    let epoch = SystemTime::now().duration_since(UNIX_EPOCH)?.as_micros();
    let start = Instant::now();
    let (sender, receiver) = crossbeam_channel::bounded(4096);
    let overflow = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let lost = overflow.clone();
    let mut observation = Observation::default();
    let detected = match options.mode {
        Mode::Current => None,
        Mode::Prepared | Mode::Delayed => {
            midi_transport::watch_bloop("PREPARED", Duration::from_secs(10))?;
            let time = start.elapsed().as_micros();
            if matches!(options.mode, Mode::Delayed) {
                std::thread::sleep(Duration::from_millis(options.delay_ms));
            }
            Some(time)
        }
    };
    let opening = start.elapsed().as_micros();
    let connection = midi_transport::input(
        Backend::Bloop,
        BLOOP_PORT,
        move |_, bytes, decoder: &mut Decoder| {
            let time = start.elapsed();
            decoder.feed(bytes, |message| {
                if sender.try_send((time, message)).is_err() {
                    lost.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            });
        },
        Decoder::default(),
        crate::midi_capture::Handle::default(),
    )?;
    let opened = start.elapsed();
    let deadline = start + opened + Duration::from_secs(options.seconds);
    let milestone = serde_json::json!({
        "worker_epoch_unix_us": epoch, "detected_us": detected,
        "opening_us": opening, "attached_us": opened.as_micros(),
    });
    writeln!(std::io::stdout(), "ATTACHED {milestone}")?;
    std::io::stdout().flush()?;
    while Instant::now() < deadline {
        match receiver.recv_deadline(deadline) {
            Ok((time, message)) => {
                if start + time <= deadline {
                    observation.record(time, message);
                }
            }
            Err(crossbeam_channel::RecvTimeoutError::Timeout) => break,
            Err(crossbeam_channel::RecvTimeoutError::Disconnected) => {
                anyhow::bail!("input disconnected");
            }
        }
    }
    drop(connection);
    for (time, message) in receiver.try_iter() {
        if start + time <= deadline {
            observation.record(time, message);
        }
    }
    ensure!(
        !overflow.load(std::sync::atomic::Ordering::Relaxed),
        "feedback queue overflow"
    );
    writeln!(std::io::stdout(), "RESULT {}", observation.report()).context("publish measurement")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_echo_and_separates_zero_playback_from_later_assignable_feedback() {
        let mut observation = Observation::default();
        let mut decoder = Decoder::default();
        let mut receive = |us, bytes: &[u8]| {
            decoder.feed(bytes, |wire| {
                observation.record(Duration::from_micros(us), wire);
            });
        };
        receive(5, &[0x90, 0, 127, 0xb0, 32, 127]);
        receive(8, &[0x96, 0, 127, 1, 127, 0xb6, 4]);
        receive(22, &[0xf8, 127, 5, 0, 0xbc, 22, 127, 35, 0]);
        receive(42, &[0xbd, 5, 0, 0xb6, 4, 127]);
        let result = observation.report();
        assert_eq!(result["feedback"]["first_feedback_us"], 8);
        assert_eq!(result["feedback"]["first_playback_us"], 22);
        assert_eq!(result["feedback"]["first_assignable_fx_us"], 42);
        assert_eq!(result["feedback"]["rejected"], 2);
        assert_eq!(
            result["playing"],
            serde_json::json!([true, false, null, null])
        );
        assert_eq!(result["internal"][0], true);
        assert_eq!(result["fx_values"][0][3], 0);
        assert_eq!(result["mixer_enabled"][1], false);
    }
}
