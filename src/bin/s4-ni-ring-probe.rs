#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("s4-ni-ring-probe requires macOS.");
    std::process::exit(2);
}

#[cfg(target_os = "macos")]
#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    use anyhow::{Context as _, ensure};
    use clap::Parser;
    use s4mk3_hid_midi_bridge::screens::DeckRing;
    use s4mk3_hid_midi_bridge::screens::ni_service::{Identity, NiService};
    use std::{io, time::Duration};
    use tokio::{sync::watch, time::sleep};

    #[derive(Parser)]
    struct Args {
        /// Exact S4 serial shown on the unit.
        #[arg(long)]
        serial: String,
        /// Cycle cyan, amber, and magenta instead of the green flash test.
        #[arg(long)]
        colors: bool,
        /// Rotate steady colors every 250 ms, without built-in blinking.
        #[arg(long, conflicts_with = "colors")]
        rapid_colors: bool,
        #[arg(long, conflicts_with_all = ["colors", "rapid_colors"], help = "Keep blink mode active and change colors every 250 ms")]
        rapid_blink_colors: bool,
    }

    let args = Args::parse();
    let identity = Identity::selected_hid(&args.serial)?;
    eprintln!("Quit Traktor, djay, and all bridge apps. Watch the left ring.");
    eprintln!("Type START to run the selected pattern, then clear the ring.");
    let mut answer = String::new();
    io::stdin().read_line(&mut answer).context("read START")?;
    ensure!(answer.trim() == "START", "operator did not start the run");

    let (stop_tx, mut stop) = watch::channel(false);
    ctrlc::set_handler(move || {
        stop_tx.send_replace(true);
    })
    .context("install Ctrl+C stop handler")?;
    let (_session_tx, session_rx) = watch::channel(false);
    let mut service = tokio::select! {
        biased;
        changed = stop.changed() => {
            changed.context("operator stop channel closed")?;
            return Ok(());
        }
        connected = NiService::connect(identity, session_rx) => connected?,
    };
    let trial = async {
        let (sequence, count, dwell_ms) = if args.rapid_colors {
            (
                [
                    ("CYAN", DeckRing::Steady(38)),
                    ("AMBER", DeckRing::Steady(14)),
                    ("MAGENTA", DeckRing::Steady(58)),
                ],
                24,
                250,
            )
        } else if args.colors || args.rapid_blink_colors {
            let (count, dwell_ms) = if args.rapid_blink_colors {
                (24, 250)
            } else {
                (9, 1_000)
            };
            (
                [
                    ("CYAN", DeckRing::Flash(38)),
                    ("AMBER", DeckRing::Flash(14)),
                    ("MAGENTA", DeckRing::Flash(58)),
                ],
                count,
                dwell_ms,
            )
        } else {
            (
                [
                    ("BASELINE", DeckRing::Steady(30)),
                    ("FLASH_CANDIDATE", DeckRing::Flash(30)),
                    ("RESTORED", DeckRing::Steady(30)),
                ],
                3,
                3_000,
            )
        };
        for (index, (label, ring)) in sequence.into_iter().cycle().take(count).enumerate() {
            if *stop.borrow() {
                break;
            }
            match ring {
                DeckRing::Flash(color) if args.rapid_blink_colors && index > 0 => {
                    service.probe_left_ring_color(color).await?;
                }
                _ => service.probe_left_ring(Some(ring)).await?,
            }
            println!("NI_RING_{label}_SUBMITTED");
            tokio::select! {
                biased;
                _ = stop.changed() => break,
                () = sleep(Duration::from_millis(dwell_ms)) => {}
            }
        }
        Ok::<_, anyhow::Error>(())
    }
    .await;
    let clear = service.probe_left_ring(None).await;
    service.close();
    clear.context("left ring clear unconfirmed")?;
    println!("NI_RING_CLEAR_SUBMITTED");
    trial
}
