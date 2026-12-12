# Software-in-the-loop (SIL) notes

These notes document the SIL setup for `protocol_auditor_stm32`. They are
written as a learning log: what we tried, why we chose it, how to reproduce it,
and where the sharp edges are.

The short version:

- Use the host test suite for protocol logic. It needs no hardware.
- Use Renode to boot the real STM32F401RE firmware and exercise USART2/DMA
  through a PTY.
- Use Docker/OrbStack for a reproducible build and test environment.
- Use QEMU only for narrow experiments; it is not a substitute for this board
  in this project.
- Use probe-rs for real hardware, not for Renode.

## Current status

Working:

- Host unit tests, scenario replay, property tests, and fuzzing.
- Renode 1.16.1 boots the firmware ELF as an STM32F401RE.
- USART2 is exposed as a PTY at `/tmp/f401-uart`.
- The host CLI can open that PTY after disabling `serialport`'s exclusive mode.
- The Renode platform has the correct F401 memory sizes, USART2 clock, TIM4
  clock, and a USART2 DMA request wired to DMA1 stream 5.
- The container helper points Docker at the repository root, which is the
  context the Dockerfile expects.

Still being verified:

- End-to-end DMA RX/TX in Renode. The platform wiring exists, but DMA request
  delivery and `NDTR` movement must be confirmed before calling the DMA path
  validated. See [Renode notes](renode.md) and
  [Troubleshooting](troubleshooting.md).

## Quick start

Build the firmware first:

```sh
cd firmware
cargo build --release --locked --target thumbv7em-none-eabihf
cd ..
```

Run the SIL launcher:

```sh
./renode/run-f401.sh
```

The script:

1. Copies Renode's stock `stm32f4.repl`.
2. Resizes it for the STM32F401RE.
3. Wires USART2 to DMA1 stream 5.
4. Boots the firmware.
5. Exposes USART2 at `/tmp/f401-uart`.
6. Runs the host CLI with `--test valid`.

If the Renode monitor port is busy:

```sh
MONITOR_PORT=12346 ./renode/run-f401.sh
```

## Container quick start

Start OrbStack, then build from the repository root:

```sh
orb start
# or: open -a OrbStack
docker info

./container/init-docker.sh build
```

Or directly:

```sh
docker build -f container/Dockerfile -t protocol-auditor-stm32 .
docker run --rm protocol-auditor-stm32 --help
```

The Dockerfile expects the **repository root** as its build context. See
[Docker notes](docker.md) for why that matters.

## Learning path

A useful order for studying the project:

1. **Host-only protocol work.** Run `cargo test --locked` and replay the YAML
   scenarios. This isolates framing, CRC, resynchronisation, and bus mapping
   from the transport.
2. **Firmware boot.** Launch Renode and confirm the firmware reaches its main
   loop. Read the generated platform description and compare it with the stock
   `stm32f4.repl`.
3. **USART2.** Inspect `CR1`, `BRR`, and `CR3` in the Renode monitor. Confirm
   the baud rate and DMA enable bit match the firmware configuration.
4. **DMA.** Watch DMA1 stream 5's `NDTR` while the firmware arms a receive.
   Confirm the request line is actually connected.
5. **Host integration.** Run the host CLI against `/tmp/f401-uart` and observe
   valid frames, malformed frames, and resynchronisation.
6. **Reproducibility.** Build the same code in the container and compare test
   results with the host.
7. **Hardware.** When available, use probe-rs against the real Nucleo and
   compare behaviour with the SIL model.

## Documents

- [Renode notes](renode.md) - platform, PTY, DMA, registers, GDB.
- [Docker notes](docker.md) - OrbStack, build context, macOS serial caveats.
- [Alternatives](alternatives.md) - QEMU, semihosting, probe-rs, RTT.
- [Troubleshooting](troubleshooting.md) - the errors we actually hit.

## Glossary

| Term | Meaning in this project |
| --- | --- |
| SIL | Software-in-the-loop: the firmware runs in an emulator instead of on the board. |
| HIL | Hardware-in-the-loop: the firmware runs on the real Nucleo, driven by host tests. |
| PTY | Pseudo-terminal. Renode creates one so the host CLI can open a normal serial path. |
| REPL | Renode platform description file. Describes memory, peripherals, and connections. |
| RESC | Renode script. Creates a machine, loads a platform and ELF, connects terminals, starts. |
| RTT | Real-time transfer. A debug channel used by `defmt-rtt`; Renode does not provide it out of the box. |
| Semihosting | ARM debug mechanism that lets target code call host services such as console output. |
| GDB stub | A debug server speaking the GDB remote protocol. Renode can expose one. |
