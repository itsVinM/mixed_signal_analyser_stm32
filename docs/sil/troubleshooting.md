# Troubleshooting log

These are the failures actually encountered while bringing up the SIL setup,
with the checks that isolate them.

## Renode monitor port is already in use

Symptom:

```text
Fatal error:
Unable to create '0.0.0.0:12345' socket:[AddressAlreadyInUse]
Address already in use
```

Renode aborts with `Abort trap: 6`.

Find the process:

```sh
lsof -nP -iTCP:12345 -sTCP:LISTEN
```

Kill it:

```sh
kill <PID>
```

Or kill the stale emulator:

```sh
pkill -f 'Renode.dll.*f401-sil.resc'
```

Then rerun:

```sh
./renode/run-f401.sh
```

Alternatively, choose another monitor port:

```sh
MONITOR_PORT=12346 ./renode/run-f401.sh
```

This usually happens when a previous run was interrupted before its cleanup
trap could kill Renode, or when a Renode instance was started manually.

## The launcher prints paths but no cargo output

If you see:

```text
Renode pid: ...
Monitor:    localhost:12345
PTY:        /tmp/f401-uart
Log:        ...
```

and then immediately get your shell prompt, check the end of the script:

```sh
tail -5 renode/run-f401.sh
```

It must end with:

```bash
cargo run -- --port "$PTY" --test valid
```

A truncated script starts Renode, prints the paths, exits, and the `EXIT` trap
kills Renode. That looks like a silent failure but is just a missing last line.

## `failed to open /tmp/f401-uart: Not a typewriter`

Full example:

```text
failed to open /tmp/f401-uart: Not a typewriter
```

Cause: `serialport` 4.10.1 opens Unix serial ports in exclusive mode by
default, which issues `TIOCEXCL`. macOS PTYs do not support that ioctl.

Fix in `src/transport.rs`:

```rust
let port = serialport::new(path, baud)
    .timeout(timeout)
    .exclusive(false)
    .open()
```

Rebuild the host CLI and rerun.

For real hardware, disabling exclusive mode is harmless as long as only one
process opens the port. Do not run two clients against the same device.

## `failed to open : No such file or directory`

This means the path was empty:

```sh
cargo run -- --port $PTY --test valid
```

with `PTY` unset expands to:

```sh
cargo run -- --port '' --test valid
```

Use the launcher, or set the variable explicitly:

```sh
PTY=/tmp/f401-uart
cargo run -- --port "$PTY" --test valid
```

## `Renode did not start cleanly`

The launcher checks two things:

- `/tmp/f401-uart` exists.
- `renode/generated/renode.log` contains `Machine started`.

Read the log:

```sh
tail -80 renode/generated/renode.log
```

Common causes:

- The firmware ELF is missing or out of date.
- The monitor port is already in use.
- The platform file failed to load.
- The PTY path could not be created.

Remove stale state if needed:

```sh
rm -f /tmp/f401-uart
```

## Firmware ELF not found

Symptom:

```text
firmware ELF not found: .../protocol-auditor-firmware
```

Build it first:

```sh
cd firmware
cargo build --release --locked --target thumbv7em-none-eabihf
```

The launcher does not build the firmware for you. It only checks for the ELF.

## `Machine started` but no protocol frames

Check, in order:

1. The host CLI is running against the same PTY:

   ```sh
   ls -l /tmp/f401-uart
   ```

2. The firmware was built for the correct target and copied to the path the
   launcher uses.

3. The host CLI baud rate matches the firmware (115200 unless changed).

4. Renode is still running. If the launcher exits, its `EXIT` trap kills the
   emulator.

5. The Renode log does not contain a platform-connection warning.

6. The host CLI is not failing to open the port; check its stderr.

If the CLI opens the port but no bytes arrive, move on to the DMA checks.

## DMA RX `NDTR` does not decrement

Initial state to verify:

```text
USART2 CR3 (0x40004414) = 0x40   # DMAR set
DMA1 stream 5 CR (0x40026088)    # EN set
DMA1 stream 5 NDTR (0x4002608C)  # non-zero after arming
DMA1 stream 5 PAR (0x40026090)   # should point at 0x40004404
```

Read them from the Renode monitor:

```text
sysbus ReadDoubleWord 0x40004414
sysbus ReadDoubleWord 0x40026088
sysbus ReadDoubleWord 0x4002608C
sysbus ReadDoubleWord 0x40026090
```

Enable peripheral tracing:

```text
logLevel 0 sysbus.usart2
logLevel 0 sysbus.dma1
```

Then send data from the host and watch the log.

In the first overlay-based attempt, RX `NDTR` stayed at `64`. That is the
symptom to chase: the stream looked armed, but no request was being delivered
(or the model was not consuming it). The copied-platform setup exists to test
that wiring more directly.

Common causes:

- The platform line is missing or misspelled:

  ```text
  DMARequest -> dma1@5
  ```

- The firmware has not armed the DMA stream yet.
- `CR3.DMAR` is not set.
- The DMA stream `EN` bit is not set.
- The DMA stream is pointed at the wrong peripheral address.
- Renode's simplified DMA model does not deliver the request in the way the
  firmware expects.

Renode's `STM32DMA` is not a cycle-accurate STM32 DMA controller. It uses the
stream index and does not enforce every channel-selection detail. If the
built-in model cannot be made to work, the next step is a small bridge or
custom peripheral, not a switch to QEMU.

Do not declare the DMA path validated until `NDTR` moves and the host observes
the expected frames.

## Docker: `open Dockerfile: no such file or directory`

Symptom:

```text
ERROR: failed to build: failed to solve: failed to read dockerfile:
open Dockerfile: no such file or directory
```

Cause: `docker build` was run with the repository root as context and no `-f`,
so it looked for `./Dockerfile`. The Dockerfile is in `container/`, and it
expects the repository root as context.

Correct:

```sh
docker build -f container/Dockerfile -t protocol-auditor-stm32 .
```

The helper script does the same:

```sh
./container/init-docker.sh build
```

## Docker: compose cannot find `Cargo.toml`

Docker Compose resolves `context: .` relative to the compose file's directory.
With `container/compose.yaml`, that is `container/`, not the repository root.
The Dockerfile's `COPY Cargo.toml ...` then fails.

Use the direct `docker build -f container/Dockerfile ... .` command, change the
compose context to `..`, or move the compose file to the repository root.

## Docker on macOS cannot see `/dev/cu.*`

Docker on macOS runs Linux in a VM. A macOS serial device is not automatically
a Linux device inside the container. `--device /dev/cu.usbmodem...` is not a
reliable macOS passthrough mechanism.

Use the container for build/tests. Run the host CLI on macOS for `/tmp/f401-uart`
or the real serial device. If you need serial inside a Linux container, use a
TCP serial bridge or verify your OrbStack USB configuration.

## Renode starts but GDB cannot connect

Confirm the Renode script contains:

```text
machine StartGdbServer 3333
```

Check that port 3333 is free:

```sh
lsof -nP -iTCP:3333 -sTCP:LISTEN
```

Then connect:

```sh
arm-none-eabi-gdb firmware/target/thumbv7em-none-eabihf/release/protocol-auditor-firmware
```

```gdb
target remote :3333
```

Renode is not a probe. `probe-rs` cannot connect to this GDB port.
