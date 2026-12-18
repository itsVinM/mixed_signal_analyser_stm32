# Runtime and probe-rs debugging

This guide describes the firmware that is in the repository today. It focuses
on the existing STM32F401RE peripherals; it does not require adding hardware.
For a full pin table and source-file descriptions, see
[PROJECT_MAP.md](PROJECT_MAP.md).

## Is this a mini kernel?

It is a good place to learn kernel-adjacent ideas, but it is not a custom
kernel. Embassy provides the executor and STM32 HAL:

- Tasks are Rust `async` functions with statically allocated task storage.
- The executor polls ready tasks cooperatively. A task runs until it returns
  `Pending` at an `.await`; it is not preempted like a thread.
- Interrupt handlers acknowledge hardware events and wake tasks that are
  waiting for those events. They are not general-purpose threads.
- `embassy-time` uses TIM2 as its time driver. Analog sampling separately uses
  TIM3 update events to trigger ADC conversions.
- There is no heap, process/address-space isolation, or general device-driver
  interface. Rust ownership and Embassy's peripheral tokens help ensure that
  exclusive hardware resources are not accidentally shared.

The firmware modes are separate applications selected at compile time:

### Analog mode (default)

1. `main` configures the 84 MHz clock and initializes Embassy.
2. USART2 on PA2/PA3 is configured at 921,600 baud.
3. TIM3 update events trigger ADC1 conversions for PA0 and PA1.
4. DMA2 moves ADC results into an 8,192-element `u16` ring: 8,192 individual
   channel samples, or 4,096 two-channel sample pairs.
5. On the host's `S` command, firmware collects 8,192 pairs in total, then
   transmits a 12-byte header and a 32 KiB payload over USART2.
6. The `capture` host program reads and CRC-checks the frame before writing CSV.

The ring buffer and full capture buffer are different static buffers. The
capture buffer holds 16,384 `u16` values (8,192 pairs). The analog path is
currently a single async entry task; UART reads/writes are blocking, while DMA
ring reads are awaited.

To collect a frame with the host tool from the workspace root:

```sh
cargo run --release -p capture -- \
  --port /dev/cu.usbmodemXXXX --out capture.csv --baud 921600
```

Use the serial device name for the host OS. USART2 carries the command and
capture frame; RTT is a separate channel used for firmware logs.

### Digital mode

The executor starts two tasks:

- `pwm_task` configures TIM1 channels 1–4 on PA8–PA11 and sets the four duty
  cycles. It periodically yields to the executor.
- `capture_task` configures TIM3 channel 1 on PA6 and periodically reads the
  input capture measurements with a 1 MHz timer tick.

Connect one of the PWM output pins to PA6 to observe a generated signal. RTT
reports frequency, signed frequency error in ppm, duty-cycle error from the
nearest configured output, and raw period/width ticks. A nominal 10 kHz signal
has a period of about 100 ticks at the configured 1 MHz capture rate. That
gives about 100 Hz (1%) period resolution at 10 kHz; ppm is the reported
arithmetic unit, not the physical accuracy.

At startup the firmware fills the unused main-stack region bounded by the
linker symbols `_stack_end` and `_stack_start`; later reports scan that region
to estimate high-water use and remaining headroom. The estimate includes
diagnostic call depth and should be treated as a conservative runtime
observation, not a proof against every possible call path. The custom
HardFault handler reports the stacked PC/LR and SCB CFSR/HFSR/MMFAR/BFAR via
RTT, then halts.

## Prerequisites

- Rust and the `thumbv7em-none-eabihf` target:

  ```sh
  rustup target add thumbv7em-none-eabihf
  ```

- probe-rs installed and available on `PATH`:

  ```sh
  probe-rs --version
  ```

- NUCLEO-F401RE connected over USB. Its onboard ST-Link is the debug probe.
  Close other software that may already own the probe.

The firmware crate configures `probe-rs run --chip STM32F401RETx` as Cargo's
runner and enables debug-level `defmt` logs. Run Cargo commands from inside
`firmware` so `.cargo/config.toml` supplies the embedded target and linker
options.

## Build and run

Build both modes independently; they intentionally cannot be enabled together:

```sh
cd firmware
cargo build --release --locked
cargo build --release --locked --no-default-features --features digital \
  --target-dir ../target/digital
```

With the board attached, these commands build and launch the selected firmware
using the configured runner:

```sh
cargo run --release --locked
cargo run --release --locked --no-default-features --features digital \
  --target-dir ../target/digital
```

The analog and digital ELF files have separate target directories:

```text
../target/thumbv7em-none-eabihf/release/firmware
../target/digital/thumbv7em-none-eabihf/release/firmware
```

To explicitly flash and run an ELF:

```sh
probe-rs list
probe-rs info --chip STM32F401RETx
probe-rs run --chip STM32F401RETx \
  ../target/thumbv7em-none-eabihf/release/firmware
```

`probe-rs run` flashes and starts the ELF, and displays RTT/defmt output. To
observe an already-running target without reflashing or resetting it, attach
using the matching ELF (needed for RTT location and defmt decoding):

```sh
probe-rs attach --chip STM32F401RETx \
  ../target/thumbv7em-none-eabihf/release/firmware
```

The ELF and feature mode must match what is running on the target.

## Flashing through the bootloader

The linker scripts place the bootloader at `0x0800_0000` and firmware at
`0x0800_8000`. Build each image from its crate directory, then download from the
workspace root:

```sh
(cd bootloader && cargo build --release --locked)
probe-rs download --chip STM32F401RETx \
  target/thumbv7em-none-eabihf/release/bootloader

(cd firmware && cargo build --release --locked)
probe-rs download --chip STM32F401RETx \
  target/thumbv7em-none-eabihf/release/firmware
```

After reset, the bootloader checks the application vector table and branches to
the application if those two addresses look valid. It has no serial recovery or
update mode. For normal development, `probe-rs run` is the simpler route.

## Breakpoints and stepping

For source-level debugging, use probe-rs's basic command-line debugger:

```sh
cd firmware
cargo build --locked
probe-rs debug --chip STM32F401RETx --launch \
  ../target/thumbv7em-none-eabihf/debug/firmware
```

The interactive debugger supports commands such as `break`, `continue`,
`step`, `next`, `print`, and `backtrace`. Set breakpoints in the Rust source,
then inspect variables and the call stack. Starting with the unoptimized
development build is usually easier to step through than release/LTO firmware.
The development profile is unoptimized with debug information. The workspace
release profile is size-optimized with LTO and debug information. The configured
Cargo runner is not involved in `cargo build`; it is used by `cargo run`.

For a GDB frontend, probe-rs can start a GDB server:

```sh
cd firmware
cargo build --locked
probe-rs gdb --chip STM32F401RETx
```

The default server address is `localhost:1337`. In another terminal, launch an
ARM-capable GDB with the matching ELF:

```sh
arm-none-eabi-gdb ../target/thumbv7em-none-eabihf/debug/firmware
```

Then connect from the GDB prompt:

```text
target remote localhost:1337
```

Use `gdb-multiarch` instead if that is the ARM-capable GDB executable provided
by the host OS. GDB itself is not installed by Rust or probe-rs.

## RTT and logging

The firmware uses `defmt-rtt`; it does not print logs to USART2. USART2 is the
analog capture data/command channel. `probe-rs run` streams RTT logs while it
runs; `probe-rs attach` is useful when firmware is already running.

The firmware crate sets `DEFMT_LOG=debug` in its Cargo configuration. Use
`info!`/`warn!` output to follow initialization and task activity. If RTT is
silent, check that the ELF matches the flashed firmware and that RTT was not
disabled in the debugger.

## Debugging checklist

### Probe or target is not found

1. Run `probe-rs list`; check that the Nucleo's ST-Link appears.
2. Check the USB cable and board power, and close other probe clients.
3. Run `probe-rs info --chip STM32F401RETx`.
4. If the target cannot be attached while running, try connecting under reset
   with the probe-rs command's `--connect-under-reset` option.

### Build fails before flashing

1. Confirm the command is run from `firmware` or `bootloader`, not just the
   workspace root; embedded target/linker settings are per crate.
2. Install the target with `rustup target add thumbv7em-none-eabihf`.
3. Build analog and digital separately. `analog` is default; digital requires
   `--no-default-features --features digital`. Use `--target-dir
   ../target/digital` for digital so it does not replace the analog ELF.
4. Use `cargo build --locked` to match the committed dependency lockfile.

### Firmware does not start or faults immediately

1. Run the matching ELF with `probe-rs run`; probe-rs catches reset and
   hard-fault exceptions where supported.
2. Use `probe-rs debug --launch` to halt at startup and step through
   initialization.
3. Confirm the image was built for the correct feature and linked at the
   expected flash origin. The firmware's vector table starts at
   `0x0800_8000`; the bootloader is at `0x0800_0000`.
4. Read the HardFault register report over RTT if available. The stacked PC can
   be mapped back to source with `arm-none-eabi-addr2line` and the matching ELF.
5. Do not treat the unused MPU and fixed-address health-check modules as
   active protections or diagnostics.

### Analog capture produces no data

1. Confirm RTT shows the analog capture-ready message.
2. Use the `capture` host program with the correct serial port and 921,600 baud.
   The host sends `S`; verify the correct USART2 serial device is selected.
3. Check that the input voltage is within the STM32 ADC input range and that
   the signal shares board ground. No signal generator is required to build,
   but a known safe analog input is needed for meaningful sample data.
4. A frame CRC error indicates corrupted or misaligned serial data; verify the
   selected port/baud and retry.

### Digital PWM capture looks wrong

1. Build with only `digital` enabled.
2. Verify PA8–PA11 with a logic analyzer or oscilloscope.
3. Jumper one output to PA6 and ensure board ground is common.
4. Check the reported frequency and error, then confirm the nearest nominal
   duty matches the selected output. Raw period/width ticks use 1 MHz.

## No-hardware checks

These are useful before connecting a board:

```sh
cargo test --locked -p capture -p shared
(cd firmware && cargo build --release --locked)
(cd firmware && cargo build --release --locked \
  --no-default-features --features digital --target-dir ../target/digital)
(cd bootloader && cargo build --release --locked)
```

Host tests cover the shared serial frame and capture-tool logic. Cross-builds
prove that the selected firmware configurations compile and link; they do not
prove electrical behavior or timing on hardware.

The embedded CI job uses `arm-none-eabi-size` to report and enforce the flash
and static-RAM budgets. For physical checks, use the
[hardware acceptance checklist](HARDWARE_ACCEPTANCE.md).

## Renode and container tools

`./run.sh sim` first checks for Docker, builds all modes, then runs the scripted
Renode setup. The script builds a Renode platform from the installed STM32F4
model, boots the analog firmware ELF, and connects USART2 to `/tmp/f401-uart`
before running the host capture program. This optional path needs Docker,
Renode, and a compatible installed platform model; it does not replace
checking PWM/ADC timing on physical hardware. `./run.sh test` is the
no-Docker path for host tests and firmware builds.

`container/compose.yaml` defines optional containers for serial tooling and
probe-rs flashing. Neither Docker nor Renode is needed for local compile,
host-test, or ST-Link probe-rs workflows.
