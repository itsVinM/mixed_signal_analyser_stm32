//! YAML-driven robustness scenarios.
//!
//! A scenario is a list of host -> device byte transactions with the device's
//! declared response and the events the host parser must observe. It runs
//! against `SimulatedUart`, so the exact same file is a unit test in CI and a
//! scripted fault-injection sequence on the bench.

use std::fmt;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::bus::{self, BusKind};
use crate::protocol::{Decoded, FrameParser};
use crate::transport::SimulatedUart;

#[derive(Debug, Deserialize)]
pub struct Scenario {
    pub name: String,
    #[serde(default)]
    pub bus: BusKind,
    #[serde(default)]
    pub steps: Vec<Step>,
}

#[derive(Debug, Deserialize)]
pub struct Step {
    /// Hex bytes sent by the host. Spaces, commas, underscores and `0x` are OK.
    pub tx: String,
    /// Hex bytes returned by the simulated device for this step.
    #[serde(default)]
    pub rx: String,
    /// Parser events required, in order. Empty means "don't check".
    #[serde(default)]
    pub expect: Vec<Expected>,
    /// Optional exact frame assertion for the first decoded frame in the step.
    #[serde(default)]
    pub expect_frame: Option<ExpectedFrame>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Expected {
    Garbage,
    BadCrc,
    Frame,
}

impl From<&Decoded> for Expected {
    fn from(decoded: &Decoded) -> Self {
        match decoded {
            Decoded::Garbage => Self::Garbage,
            Decoded::BadCrc { .. } => Self::BadCrc,
            Decoded::Frame { .. } => Self::Frame,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ExpectedFrame {
    pub kind: u8,
    #[serde(default)]
    pub payload: String,
}

#[derive(Debug)]
pub struct ReplayReport {
    pub name: String,
    pub bus: BusKind,
    pub events: Vec<Vec<Decoded>>,
    pub notes: Vec<Option<String>>,
}

impl fmt::Display for ReplayReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "scenario '{}' [{}]: {} step(s)", self.name, self.bus, self.events.len())?;
        for (i, events) in self.events.iter().enumerate() {
            let events: Vec<&'static str> = events
                .iter()
                .map(|e| match e {
                    Decoded::Frame { .. } => "frame",
                    Decoded::BadCrc { .. } => "bad_crc",
                    Decoded::Garbage => "garbage",
                })
                .collect();
            match &self.notes[i] {
                Some(note) => writeln!(f, "  {i}: {} — {note}", events.join(", "))?,
                None => writeln!(f, "  {i}: {}", events.join(", "))?,
            }
        }
        Ok(())
    }
}

/// Parse a human-friendly hex string into bytes.
pub fn parse_hex(text: &str) -> Result<Vec<u8>, String> {
    let cleaned: String = text
        .to_ascii_lowercase()
        .replace("0x", "")
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .collect();
    if !cleaned.len().is_multiple_of(2) {
        return Err(format!("odd number of hex digits in {text:?}"));
    }
    (0..cleaned.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&cleaned[i..i + 2], 16)
                .map_err(|e| format!("invalid hex in {text:?}: {e}"))
        })
        .collect()
}

pub fn load(path: &Path) -> Result<Scenario, String> {
    let text = fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    serde_yaml_rust2::from_str(&text)
        .map_err(|e| format!("invalid scenario {}: {e}", path.display()))
}

/// Replay a scenario against the simulated UART and validate every step.
pub fn replay(scenario: &Scenario) -> Result<ReplayReport, String> {
    let mut parser = FrameParser::new();
    let mut device = SimulatedUart::new();
    let mut all_events = Vec::with_capacity(scenario.steps.len());
    let mut notes = Vec::with_capacity(scenario.steps.len());

    for (index, step) in scenario.steps.iter().enumerate() {
        let tx = parse_hex(&step.tx)
            .map_err(|e| format!("step {index} tx: {e}"))?;
        let rx = parse_hex(&step.rx)
            .map_err(|e| format!("step {index} rx: {e}"))?;

        device
            .exchange(scenario.bus, &tx, &rx)
            .map_err(|e| format!("step {index} bus exchange: {e}"))?;
        let packets = device.drain_packets();
        let stream = bus::unmap(scenario.bus, &packets)
            .map_err(|e| format!("step {index} bus unmap: {e}"))?;

        let events: Vec<Decoded> = stream
            .into_iter()
            .filter_map(|byte| parser.push(byte))
            .collect();

        let observed: Vec<Expected> = events.iter().map(Expected::from).collect();
        if !step.expect.is_empty() && observed != step.expect {
            return Err(format!(
                "step {index}: expected {:?}, observed {:?}",
                step.expect, observed
            ));
        }

        if let Some(want) = &step.expect_frame {
            let payload = parse_hex(&want.payload)
                .map_err(|e| format!("step {index} expect_frame payload: {e}"))?;
            let found = events.iter().any(|event| {
                matches!(
                    event,
                    Decoded::Frame { kind, payload: got, len }
                        if *kind == want.kind
                            && *len == payload.len()
                            && got[..*len] == payload[..]
                )
            });
            if !found {
                return Err(format!(
                    "step {index}: no frame kind=0x{:02X} payload={:?} in {events:?}",
                    want.kind, payload
                ));
            }
        }

        all_events.push(events);
        notes.push(step.note.clone());
    }

    Ok(ReplayReport {
        name: scenario.name.clone(),
        bus: scenario.bus,
        events: all_events,
        notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{encode, K_PING};

    const YAML: &str = r#"
name: resync-then-pong
bus: uart
steps:
  - tx: "A5 00 FF"
    rx: "A5 00 FF 7E 00 83 00"
    expect: [garbage, garbage, garbage, bad_crc]
    note: "three junk bytes in the reply, then a PONG with bad CRC"
  - tx: "7E 00 02 7D"
    rx: "7E 00 83 80"
    expect: [frame]
    expect_frame: { kind: 131, payload: "" }
"#;

    #[test]
    fn parses_and_replays_yaml() {
        let scenario: Scenario = serde_yaml_rust2::from_str(YAML).unwrap();
        let report = replay(&scenario).unwrap();
        assert_eq!(report.events.len(), 2);
        assert_eq!(report.events[1].len(), 1);
    }

    #[test]
    fn detects_wrong_expectation() {
        let mut scenario: Scenario = serde_yaml_rust2::from_str(YAML).unwrap();
        scenario.steps[1].expect = vec![Expected::Garbage];
        assert!(replay(&scenario).is_err());
    }

    #[test]
    fn hex_parser_accepts_common_styles() {
        assert_eq!(parse_hex("7E 00 02").unwrap(), vec![0x7E, 0x00, 0x02]);
        assert_eq!(parse_hex("0x7e,0x00,0x02").unwrap(), vec![0x7E, 0x00, 0x02]);
        assert_eq!(parse_hex("7E_00_02").unwrap(), vec![0x7E, 0x00, 0x02]);
        assert!(parse_hex("7E0").is_err());
    }

    #[test]
    fn bus_variants_replay_identically() {
        let (frame, n) = encode(K_PING, &[]);
        let hex = frame[..n]
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(" ");
        for bus in [BusKind::Uart, BusKind::Can, BusKind::Spi, BusKind::I2c] {
            let scenario = Scenario {
                name: format!("{bus}-ping"),
                bus,
                steps: vec![Step {
                    tx: hex.clone(),
                    rx: "7E 00 83 80".to_string(),
                    expect: vec![Expected::Frame],
                    expect_frame: Some(ExpectedFrame {
                        kind: 0x83,
                        payload: String::new(),
                    }),
                    note: None,
                }],
            };
            assert!(replay(&scenario).is_ok(), "{bus}");
        }
    }
}
