# STM32F401RE hardware acceptance checklist

Use the existing NUCLEO-F401RE pins only. This checklist verifies the
analog-capture and digital-PWM paths after the software build passes.
For the complete pin/function map, see [PROJECT_MAP.md](PROJECT_MAP.md).

## Observed hardware status

**Not run in the current environment:** `probe-rs list` found no connected
debug probe. There are no observed ADC voltages/counts, PWM frequency/duty
measurements, missed-sample counts, or physical CRC results to publish yet.
The tolerances below are acceptance criteria, not measured results.

## Safety and setup

- [ ] Use a NUCLEO-F401RE with its onboard ST-Link connected.
- [ ] Do not apply 5 V to PA0, PA1, or PA6. Keep analog inputs between ground
  and the board's measured 3.3 V rail.
- [ ] Connect board ground to the signal ground. Use a multimeter to confirm
  source voltages before connecting them.
- [ ] Build and flash one firmware mode at a time. Analog is the default;
  digital is built with `--no-default-features --features digital`.
- [ ] Keep probe-rs RTT output available to observe firmware messages.

## Analog capture and UART frame

1. Build and run the analog firmware from `firmware/`:

   ```sh
   cargo run --release --locked
   ```

2. Connect PA0 and PA1 to ground. From the workspace root, capture a frame:

   ```sh
   cargo run --release -p capture -- \
     --port /dev/cu.usbmodemXXXX --out /tmp/ground.csv --baud 921600
   ```

   On Linux, replace the example serial path with the ST-Link VCP path, often
   `/dev/ttyACM0`.

3. Check the host summary and CSV:

   - Exactly 8,192 sample-pair rows, plus one CSV header row.
   - Frame reports 10,000 pairs/second and a nominal capture duration of
     0.8192 seconds.
   - CRC verification succeeds; the host tool exits successfully.
   - Both channels read near zero. Allow up to 20 counts for offset/noise.

4. Repeat with a measured, stable voltage applied to each channel in turn:

   - At approximately 1.65 V with VDDA near 3.30 V, expect about 2,048 counts;
     use a tolerance of ±80 counts.
   - At the measured 3.3 V rail, expect near full scale (4,095 counts), within
     ±80 counts, without exceeding VDDA.
   - For other voltages, estimate expected counts as
     `Vin / VDDA * 4095`; allow ±80 counts for this basic acceptance check.
   - CSV millivolts use a nominal 3,300 mV reference. They are not a calibrated
     measurement unless the actual VDDA/reference is known.

5. If any check fails, verify the selected serial port and baud, the common
   ground, and that neither input exceeds the board's analog supply range.

## PWM generation and input capture

1. Build and run the digital ELF without overwriting the analog ELF:

   ```sh
   cd firmware
   cargo run --release --locked --no-default-features --features digital \
     --target-dir ../target/digital
   ```

2. Connect PA8 to PA6 with a jumper wire. Check RTT output from
   `capture_task`:

   - Expected PWM frequency: 10 kHz (nominal period 100 us).
   - Expected PA8 duty cycle: 25%, within ±1 percentage point.
   - Expected period: 100 us, within ±1% when independently measured.
   - Firmware capture uses a 1 MHz counter tick and reports measured frequency,
     frequency error in ppm, duty, and duty error in basis points relative to
     the nearest configured output duty.
   - At 10 kHz, the 1 us counter tick gives about 100 Hz (1%) frequency
     resolution; ppm output is not a claim of ppm-level accuracy.

3. Repeat with PA9, PA10, and PA11 connected to PA6:

   | Output | Expected duty |
   |---|---:|
   | PA9 | 50% |
   | PA10 | 75% |
   | PA11 | 10% |

   Each output should remain at 10 kHz. The reported nearest duty should match
   the output under test; independently verify the signal with an oscilloscope
   or logic analyzer.

4. Remove the jumper before changing modes or rewiring.

## Record the result

For reproducibility, record the board revision, firmware commit, feature mode,
measured VDDA/input voltages, host OS/serial port, and observed counts or PWM
measurements. A software cross-build alone does not establish that these
electrical and timing checks pass on a physical board.

The analog firmware currently has only the DMA acquisition path. It logs DMA
ring-overrun events, but Embassy's ring API does not expose an exact number of
lost samples for an overrun. Polling-versus-interrupt-versus-DMA CPU-cost and
missed-sample comparisons have not been measured or implemented as selectable
acquisition modes; do not report the DMA build or its overrun-event count as
that comparison.

| Test | Observed result | Board/instrument/settings |
|---|---|---|
| PA0/PA1 ground ADC counts | Pending | |
| PA0/PA1 known voltage counts | Pending | |
| Frame row count and CRC | Pending | |
| PA8/PA9/PA10/PA11 loopback frequency/duty | Pending | |
| Acquisition CPU cost / missed samples | Pending | |
