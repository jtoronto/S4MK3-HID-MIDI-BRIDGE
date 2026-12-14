// Isolated Djay filter-selection comparison; offline modes do not open MIDI.
use std::io::{self, BufRead, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail, ensure};
use midir::os::unix::{VirtualInput as _, VirtualOutput as _};
use midir::{MidiInput, MidiOutput};
use plist::{Dictionary, Value};

const PORT: &str = "Djay Session1 MIDI Comparison";
const ACTIONS: [(&str, &str, Option<&str>); 9] = [
    ("mixer", "mixer.filterFXSelectNext", None),
    ("mixer", "mixer.filterFXSelectPrevious", None),
    ("mixer", "mixer.filterFXSelect", Some("FilterFXFilter")),
    ("a", "turntable1.filterFXSelectNext", None),
    ("a", "turntable1.filterFXSelectPrevious", None),
    ("a", "turntable1.filterFXSelectFilter", None),
    ("b", "turntable2.filterFXSelectNext", None),
    ("b", "turntable2.filterFXSelectPrevious", None),
    ("b", "turntable2.filterFXSelectFilter", None),
];

fn epoch_ns() -> Result<u128> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos())
}

fn entry(key: &str, number: u8, message_type: i64) -> Dictionary {
    let mut entry = Dictionary::new();
    entry.insert("keyPath".into(), Value::String(key.into()));
    entry.insert("midiChannel".into(), Value::Integer(0.into()));
    entry.insert("midiData".into(), Value::Integer(i64::from(number).into()));
    entry.insert(
        "midiMessageType".into(),
        Value::Integer(message_type.into()),
    );
    entry
}

fn mapping() -> Value {
    let controls = ACTIONS
        .iter()
        .zip(0_u8..)
        .map(|((_, key, parameter), number)| {
            let mut control = entry(key, number, 1);
            if let Some(parameter) = parameter {
                control.insert("actionParameter".into(), Value::String((*parameter).into()));
            }
            Value::Dictionary(control)
        })
        .collect();
    let outputs = [
        "turntable1.effects.filter.isDefaultFilter",
        "turntable2.effects.filter.isDefaultFilter",
    ]
    .iter()
    .zip(32_u8..)
    .map(|(key, number)| {
        let mut output = entry(key, number, 3);
        output.insert("midiMinValue".into(), Value::Integer(0.into()));
        output.insert("midiMaxValue".into(), Value::Integer(127.into()));
        Value::Dictionary(output)
    })
    .collect();
    let mut root = Dictionary::new();
    root.insert("endpointName".into(), Value::String(PORT.into()));
    root.insert("schemeVersion".into(), Value::Integer(1.into()));
    root.insert("version".into(), Value::Integer(0.into()));
    root.insert("controls".into(), Value::Array(controls));
    root.insert("outputs".into(), Value::Array(outputs));
    Value::Dictionary(root)
}

fn command(line: &str) -> Option<u8> {
    let mut parts = line.split_whitespace();
    let target = parts.next()?;
    let action = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let base = match target {
        "mixer" => 0,
        "a" => 3,
        "b" => 6,
        _ => return None,
    };
    let offset = match action {
        "next" => 0,
        "previous" => 1,
        "plain" => 2,
        _ => return None,
    };
    Some(base + offset)
}

fn self_test() -> Result<()> {
    let mut bytes = Vec::new();
    mapping().to_writer_xml(&mut bytes)?;
    let parsed = Value::from_reader_xml(bytes.as_slice())?;
    let root = parsed.as_dictionary().context("mapping root")?;
    let controls = root
        .get("controls")
        .and_then(Value::as_array)
        .context("controls")?;
    let outputs = root
        .get("outputs")
        .and_then(Value::as_array)
        .context("outputs")?;
    ensure!(
        controls.len() == 9 && outputs.len() == 2,
        "wrong mapping size"
    );
    for (number, (target, key, parameter)) in ACTIONS.iter().enumerate() {
        let control = controls[number].as_dictionary().context("control")?;
        ensure!(
            control.get("keyPath").and_then(Value::as_string) == Some(*key),
            "wrong key"
        );
        ensure!(
            control.get("midiData").and_then(Value::as_unsigned_integer)
                == Some(u64::try_from(number)?),
            "wrong MIDI note"
        );
        ensure!(
            control.get("actionParameter").and_then(Value::as_string) == *parameter,
            "wrong parameter"
        );
        let action = ["next", "previous", "plain"][number % 3];
        ensure!(
            command(&format!("{target} {action}")) == Some(u8::try_from(number)?),
            "wrong command routing"
        );
    }
    ensure!(
        command("a next extra").is_none() && command("c next").is_none(),
        "invalid command accepted"
    );
    let (sender, receiver) = crossbeam_channel::bounded(1);
    sender.try_send(1)?;
    ensure!(sender.try_send(2).is_err(), "overflow was not detected");
    ensure!(receiver.try_recv()? == 1, "queue corrupted");
    println!("offline self-test passed; no MIDI opened");
    Ok(())
}

fn run_live() -> Result<()> {
    let (sender, receiver) = crossbeam_channel::bounded(4096);
    let dropped = Arc::new(AtomicU64::new(0));
    let callback_dropped = Arc::clone(&dropped);
    let destination = MidiInput::new("Djay Session1 comparison")?
        .create_virtual(
            PORT,
            move |midir_timestamp, bytes, ()| {
                let epoch = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|v| v.as_nanos());
                if sender
                    .try_send((epoch, midir_timestamp, bytes.to_vec()))
                    .is_err()
                {
                    callback_dropped.fetch_add(1, Ordering::Relaxed);
                }
            },
            (),
        )
        .map_err(|e| anyhow::anyhow!("create virtual destination: {e}"))?;
    let mut source = MidiOutput::new("Djay Session1 comparison")?
        .create_virtual(PORT)
        .map_err(|e| anyhow::anyhow!("create virtual source: {e}"))?;
    let logger = std::thread::spawn(move || {
        for (epoch, timestamp, bytes) in receiver {
            match epoch {
                Ok(epoch) => {
                    println!("RECV unix_ns={epoch} midir_timestamp={timestamp} bytes={bytes:02x?}");
                }
                Err(error) => eprintln!(
                    "RECV unix_ns_error={error} midir_timestamp={timestamp} bytes={bytes:02x?}"
                ),
            }
        }
    });
    println!("READY port={PORT}; commands: mixer|a|b next|previous|plain; quit");
    let result = (|| -> Result<()> {
        for line in io::stdin().lock().lines() {
            let line = line?;
            if line.trim() == "quit" {
                break;
            }
            if let Some(note) = command(&line) {
                for velocity in [127, 0] {
                    let bytes = [0x90, note, velocity];
                    let before = epoch_ns()?;
                    let sent = source.send(&bytes);
                    let after = epoch_ns()?;
                    println!(
                        "SEND unix_ns_before={before} unix_ns_after={after} bytes={bytes:02x?} result={}",
                        if sent.is_ok() { "ok" } else { "error" }
                    );
                    sent.context("send MIDI")?;
                }
            } else {
                eprintln!("invalid command: use mixer|a|b next|previous|plain, or quit");
            }
        }
        Ok(())
    })();
    drop(destination);
    logger
        .join()
        .map_err(|_| anyhow::anyhow!("feedback logger panicked"))?;
    let count = dropped.load(Ordering::Relaxed);
    ensure!(
        count == 0,
        "feedback queue overflow: {count} packets lost; capture incomplete"
    );
    result
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [arg] if arg == "--self-test" => self_test(),
        [arg] if arg == "--generate-mapping" => {
            let path = std::env::temp_dir().join(format!(
                "djay-session1-{}-{}.djayMidiMapping",
                std::process::id(),
                epoch_ns()?
            ));
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)?;
            mapping().to_writer_xml(&mut file)?;
            file.flush()?;
            println!("{}", path.display());
            Ok(())
        }
        [arg] if arg == "--live" => run_live(),
        _ => bail!("usage: djay-session1-midi --self-test | --generate-mapping | --live"),
    }
}
