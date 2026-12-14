//! Windows output declarations use explicit addresses on a disjoint shared bus.

use anyhow::Context as _;
use plist::{Dictionary, Value};

use crate::{midi_layout, midi_transport::Backend};

pub fn generate(jog: &super::jog::Config, backend: Backend) -> anyhow::Result<Value> {
    let Some(port_name) = backend.port_name() else {
        return super::generate_with_jog(jog);
    };
    let mut mapping = super::generate_controls(jog, false)?;
    let root = mapping.as_dictionary_mut().context("mapping root")?;
    route(root, port_name)?;
    Ok(mapping)
}

fn route_output(output: &mut Dictionary, parent: Option<&Dictionary>) -> anyhow::Result<()> {
    let field = |key| -> anyhow::Result<u8> {
        Ok(u8::try_from(
            output
                .get(key)
                .or_else(|| parent?.get(key))
                .and_then(Value::as_unsigned_integer)
                .context("feedback MIDI address")?,
        )?)
    };
    let kind = field("midiMessageType")?;
    let (channel, number) =
        midi_layout::feedback_address(field("midiChannel")?, kind, field("midiData")?)
            .context("feedback address")?;
    output.insert("midiChannel".into(), Value::Integer(channel.into()));
    output.insert("midiData".into(), Value::Integer(number.into()));
    output.insert("midiMessageType".into(), Value::Integer(kind.into()));
    Ok(())
}

pub(super) fn route(root: &mut Dictionary, port_name: &str) -> anyhow::Result<()> {
    root.insert(
        "endpointName".to_owned(),
        Value::String(port_name.to_owned()),
    );
    for item in root
        .get_mut("controls")
        .and_then(Value::as_array_mut)
        .context("controls")?
    {
        let control = item.as_dictionary_mut().context("control")?;
        if let Some(mut output) = control.remove("output") {
            route_output(
                output.as_dictionary_mut().context("embedded output")?,
                Some(control),
            )?;
            control.insert("output".into(), output);
        }
    }
    for item in root
        .get_mut("outputs")
        .and_then(Value::as_array_mut)
        .context("outputs")?
    {
        let output = item.as_dictionary_mut().context("output")?;
        for deck in 1..=4 {
            if output.get("keyPath").and_then(Value::as_string)
                == Some(format!("turntable{deck}.playing").as_str())
            {
                output.insert(
                    "keyPath".to_owned(),
                    Value::String(format!("turntable{deck}.isPlaying")),
                );
            }
        }
        route_output(output, None)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "windows_tests.rs"]
mod tests;
