# Renode notes

Renode is the chosen emulator for this project. It can boot the real firmware
ELF, model the STM32F401RE closely enough to reach the USART/DMA setup, and
expose a PTY that the host CLI can open like a serial port.

QEMU was rejected for this firmware. See [Alternatives](alternatives.md).

## Why a copied platform file

Renode ships `platforms/cpus/stm32f4.repl`, which is sized for an STM32F407:
2 MB flash and 256 KB SRAM. The STM32F401RE has 512 KB flash and 96 KB SRAM.
The stock file also needs the USART2 clock and DMA request wired correctly.

We use a **copy** of the stock platform, edited in place, rather than an
overlay. The overlay approach made it harder to see which connections were
actually present. A copy is easier to diff, inspect, and debug.

`renode/run-f401.sh` regenerates:

```text
renode/generated/stm32f401re.repl
renode/generated/f401-sil.resc
renode/generated/renode.log
```

The important platform edits are:

```text
sram: Memory.MappedMemory @ sysbus 0x20000000
    size: 0x00018000          # 96 KiB

flash: Memory.MappedMemory @ sysbus 0x08000000
    size: 0x00080000          # 512 KiB

usart2: UART.STM32_UART @ sysbus <0x40004400, +0x100>
    -> nvic@38
    frequency: 42000000       # APB1 = 84 MHz / 2
    DMARequest -> dma1@5      # USART2 RX request -> DMA1 stream 5

timer4: Timers.STM32_Timer @ sysbus 0x40000800
    -> nvic@30
    frequency: 84000000       # APB1 timer clock
```

The USART2 frequency matters because the firmware runs USART2 at 115200 baud.
At 42 MHz the observed `BRR` was `0x16D`.

The TIM4 frequency matters because Embassy uses TIM4 as its time driver
(`time-driver-tim4` in `firmware/Cargo.toml`).

The clock tree in the firmware is, in one line:

```text
16 MHz HSI / 8 * 168 / 4 = 84 MHz SYSCLK
APB1 / 2                = 42 MHz USART2 clock
APB1 timer clock        = 84 MHz TIM4 clock
```

That is why the platform uses `frequency: 42000000` for USART2 and
`frequency: 84000000` for TIM4.

## The launcher

Run:

```sh
./renode/run-f401.sh
```

Useful environment variables:

```sh
RENODE_BIN=renode
RENODE_PREFIX="$(brew --prefix renode)"
STOCK_REPL="$(brew --prefix renode)/libexec/platforms/cpus/stm32f4.repl"
ELF=firmware/target/thumbv7em-none-eabihf/release/protocol-auditor-firmware
PTY=/tmp/f401-uart
MONITOR_PORT=12345
```

What the script does:

1. Checks that Renode and the firmware ELF exist.
2. Copies the stock `stm32f4.repl` into `renode/generated/`.
3. Applies the F401 memory, clock, and DMA edits.
4. Writes a Renode script that loads the platform and ELF.
5. Creates a PTY and connects it to `sysbus.usart2`.
6. Starts the machine.
7. Waits for `/tmp/f401-uart` and the log line `Machine started`.
8. Runs the host CLI with `--test valid`.

The generated Renode script is:

```text
using sysbus

mach create "f401"
machine LoadPlatformDescription @.../stm32f401re.repl
sysbus LoadELF @.../protocol-auditor-firmware

emulation CreateUartPtyTerminal "uart" "/tmp/f401-uart"
connector Connect sysbus.usart2 uart

start
```

The checked-in `renode/f401-sil.resc` is a hand-written reference and does not
include the final `start` command. Prefer the generated script from the
launcher.

## USART2 and DMA

Relevant addresses and interrupts:

| Item | Address / IRQ |
| --- | --- |
| USART2 base | `0x40004400` |
| USART2 `SR` | `0x40004400` |
| USART2 `DR` | `0x40004404` |
| USART2 `BRR` | `0x40004408` |
| USART2 `CR1` | `0x4000440C` |
| USART2 `CR3` | `0x40004414` |
| USART2 IRQ | 38 |
| DMA1 base | `0x40026000` |
| DMA1 stream 5 `CR` | `0x40026088` |
| DMA1 stream 5 `NDTR` | `0x4002608C` |
| DMA1 stream 5 `PAR` | `0x40026090` |
| DMA1 stream 5 `FCR` | `0x40026094` |
| DMA1 stream 6 `CR` | `0x400260A0` |
| DMA1 stream 6 `NDTR` | `0x400260A4` |
| TIM4 IRQ | 30 |

On the STM32F401:

- DMA1 stream 5 is USART2 RX.
- DMA1 stream 6 is USART2 TX.
- USART2 `CR3.DMAR` is bit 6 (`0x40`), which enables the DMA request.
- The DMA stream's `PAR` should point at USART2 `DR` (`0x40004404`) for data
  transfers.

Observed after boot under Renode:

```text
BRR = 0x16D
CR1 = 0x201C
CR3 = 0x40
```

`CR3 = 0x40` means `DMAR` was set. `CR1 = 0x201C` includes `UE`, `TE`, `RE`,
and the IDLE interrupt enable.

Renode's `STM32_UART` exposes a `DMARequest` for receive. The platform line
`DMARequest -> dma1@5` connects that request to DMA1 stream 5. Renode's
`STM32DMA` model is simplified: it primarily uses the stream index and does
not enforce every channel-selection detail of the real DMA controller.

The TX path is different: Renode's UART model does not expose a separate TX
DMA request line in the same way. TX DMA starts when the stream is enabled, so
the firmware's TX stream can still make progress once configured.

### Verifying DMA RX

After the firmware arms its receive DMA, read the stream 5 count:

```text
sysbus ReadDoubleWord 0x4002608C
```

Then send bytes from the host through the PTY. A working request path should
make `NDTR` decrease as data arrives.

Check, in order:

1. `CR3` at `0x40004414` has bit 6 set (`0x40`).
2. DMA1 stream 5 `CR` at `0x40026088` has `EN` set.
3. Stream 5 `PAR` points at `0x40004404`.
4. The generated platform contains `DMARequest -> dma1@5`.
5. Renode is not reporting a platform-connection warning in
   `renode/generated/renode.log`.

If `NDTR` stays at its initial value, the firmware may not have armed the
stream, the request line may not be delivered, or the simplified DMA model may
need a bridge. See [Troubleshooting](troubleshooting.md).

## Monitor commands worth knowing

Start Renode with the monitor on port 12345:

```sh
renode --disable-gui -P 12345 renode/generated/f401-sil.resc
```

Then connect with `telnet localhost 12345` or use another Renode monitor
client.

Useful commands:

```text
help
sysbus ReadDoubleWord 0x4000440C
sysbus ReadDoubleWord 0x40004414
sysbus ReadDoubleWord 0x40026088
sysbus ReadDoubleWord 0x4002608C
logLevel 0 sysbus.usart2
logLevel 0 sysbus.dma1
quit
```

`logLevel 0` enables verbose tracing for the named peripheral, which is useful
when chasing missing DMA requests. Remember to remove or lower the logging
after debugging; it can be noisy.

## GDB

Renode can expose a GDB stub for source-level debugging. Add this to the Renode
script after the ELF is loaded:

```text
machine StartGdbServer 3333
```

Then connect a suitable GDB:

```sh
arm-none-eabi-gdb firmware/target/thumbv7em-none-eabihf/release/protocol-auditor-firmware
```

Inside GDB:

```gdb
target remote :3333
break main
continue
info registers
```

The ELF is already loaded by `sysbus LoadELF`, so you normally do not need
GDB's `load` command. Renode is not a probe; probe-rs cannot attach to it.

## PTY and the host CLI

Renode creates a PTY and symlinks it to `/tmp/f401-uart`. The host CLI opens
that path with the `serialport` crate.

On Unix, `serialport` 4.10.1 defaults to exclusive mode, which issues
`TIOCEXCL`. macOS PTYs do not support that ioctl, so opening fails with:

```text
failed to open /tmp/f401-uart: Not a typewriter
```

The fix is in `src/transport.rs`:

```rust
let port = serialport::new(path, baud)
    .timeout(timeout)
    .exclusive(false)
    .open()
```

That disables the exclusive lock for this process. It is appropriate for the
SIL PTY and is also fine for a single hardware client. Do not run two clients
against the same real serial port.

## What Renode does not provide

- No probe-rs target. Use `sysbus LoadELF` and the GDB stub.
- No built-in RTT. `defmt-rtt` output will not appear in Renode automatically.
- No full electrical model. Timing, signal integrity, and USB behaviour are
  outside its scope.

For logging, use the UART path or a custom RTT reader rather than expecting
`defmt-rtt` to work in the emulator.
