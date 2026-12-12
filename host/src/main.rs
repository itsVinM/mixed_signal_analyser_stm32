//! Minimal host for the STM32 one-shot capture firmware.
//!
//! Sends `S`, reads one fixed-length frame, verifies the CRC, and writes
//! a CSV. No GUI, no streaming.

use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::process::ExitCode;
use std::time::Duration;

use serialport::SerialPort;
use shared::frame::{expected_crc, Header, HEADER_LEN, MAGIC};

const DEFAULT_BAUD: u32 = 921_600;
const VREF_MV: u32 = 3_300;
const ADC_FULL_SCALE: u32 = 4_095;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args = parse_args()?;

    let mut port = serialport::new(&args.port, args.baud)
        .timeout(Duration::from_secs(15))
        .open()
        .map_err(|err| format!("could not open {}: {err}", args.port))?;

    port.write_all(b"S")?;
    port.flush()?;

    let raw = read_header_after_magic(port.as_mut())?;
    let (header, stored_crc) =
        Header::decode(&raw).ok_or("device sent an invalid frame header")?;

    let mut payload = vec![0u8; header.payload_len()];
    port.read_exact(&mut payload)
        .map_err(|err| format!("short payload read: {err}"))?;

    let actual_crc = expected_crc(&header, &payload);
    if actual_crc != stored_crc {
        return Err(format!(
            "CRC mismatch: frame says {stored_crc:#06x}, local {actual_crc:#06x}"
        )
        .into());
    }

    write_csv(&args.out, &header, &payload)?;
    print_summary(&header, &payload, &args.out);

    Ok(())
}

struct Args {
    port: String,
    out: String,
    baud: u32,
}

fn parse_args() -> Result<Args, Box<dyn Error>> {
    let mut port = None;
    let mut out = None;
    let mut baud = DEFAULT_BAUD;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => port = Some(args.next().ok_or("--port needs a value")?),
            "--out" => out = Some(args.next().ok_or("--out needs a value")?),
            "--baud" => {
                baud = args
                    .next()
                    .ok_or("--baud needs a value")?
                    .parse()
                    .map_err(|_| "--baud must be a number")?;
            }
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }

    Ok(Args {
        port: port.ok_or("missing --port (e.g. /dev/cu.usbmodem...)")?,
        out: out.ok_or("missing --out (e.g. capture.csv)")?,
        baud,
    })
}

/// The firmware prints `READY\n` at boot. Skip anything up to the frame magic
/// instead of assuming the header is the first thing on the wire.
fn read_header_after_magic(port: &mut dyn SerialPort) -> Result<[u8; HEADER_LEN], Box<dyn Error>> {
    let mut window = [0u8; 2];

    port.read_exact(&mut window)
        .map_err(|err| format!("no frame from device: {err}"))?;

    while window != MAGIC {
        window[0] = window[1];
        let mut next = [0u8; 1];
        port.read_exact(&mut next)
            .map_err(|err| format!("no frame from device: {err}"))?;
        window[1] = next[0];
    }

    let mut raw = [0u8; HEADER_LEN];
    raw[0..2].copy_from_slice(&MAGIC);
    port.read_exact(&mut raw[2..])
        .map_err(|err| format!("short header read: {err}"))?;

    Ok(raw)
}

fn write_csv(path: &str, header: &Header, payload: &[u8]) -> Result<(), Box<dyn Error>> {
    let mut out = BufWriter::new(File::create(path)?);
    writeln!(out, "index,time_s,ch0_counts,ch0_mv,ch1_counts,ch1_mv")?;

    for i in 0..header.n_pairs as usize {
        let base = i * 4;
        let ch0 = u16::from_le_bytes([payload[base], payload[base + 1]]);
        let ch1 = u16::from_le_bytes([payload[base + 2], payload[base + 3]]);
        let time_s = i as f64 / header.rate_hz as f64;

        writeln!(
            out,
            "{i},{time_s:.6},{ch0},{},{ch1},{}",
            counts_to_mv(ch0),
            counts_to_mv(ch1)
        )?;
    }

    out.flush()?;
    Ok(())
}

fn counts_to_mv(counts: u16) -> u32 {
    counts as u32 * VREF_MV / ADC_FULL_SCALE
}

fn print_summary(header: &Header, payload: &[u8], out: &str) {
    let mut min0 = u16::MAX;
    let mut max0 = 0u16;
    let mut min1 = u16::MAX;
    let mut max1 = 0u16;

    for i in 0..header.n_pairs as usize {
        let base = i * 4;
        let ch0 = u16::from_le_bytes([payload[base], payload[base + 1]]);
        let ch1 = u16::from_le_bytes([payload[base + 2], payload[base + 3]]);

        min0 = min0.min(ch0);
        max0 = max0.max(ch0);
        min1 = min1.min(ch1);
        max1 = max1.max(ch1);
    }

    let duration_s = header.n_pairs as f64 / header.rate_hz as f64;

    eprintln!(
        "captured {} pairs in {:.3} s at {} Hz",
        header.n_pairs, duration_s, header.rate_hz
    );
    eprintln!(
        "ch0 counts {min0}..{max0} ({}..{} mV)",
        counts_to_mv(min0),
        counts_to_mv(max0)
    );
    eprintln!(
        "ch1 counts {min1}..{max1} ({}..{} mV)",
        counts_to_mv(min1),
        counts_to_mv(max1)
    );
    eprintln!("wrote {out}");
}

fn print_help() {
    eprintln!(
        "usage: capture --port <serial-port> --out <file.csv> [--baud {DEFAULT_BAUD}]

Sends 'S', reads one fixed-length block, verifies the CRC-16, writes CSV."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_to_mv_covers_the_rails() {
        assert_eq!(counts_to_mv(0), 0);
        assert_eq!(counts_to_mv(ADC_FULL_SCALE as u16), VREF_MV);
    }
}
