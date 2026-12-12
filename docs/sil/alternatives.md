# Alternatives and why they were not chosen

This page records the emulator/debug options that were considered. It is here
so the next person does not repeat the same dead ends.

## Summary

| Option | Useful for | Not suitable for |
| --- | --- | --- |
| Renode | Firmware boot, USART2, DMA wiring, PTY integration, GDB | Perfect electrical/timing fidelity |
| QEMU `netduinoplus2` | Quick Cortex-M experiments | This DMA-backed USART firmware |
| QEMU semihosting | Printing from a custom polled firmware | Modelling USART2/DMA |
| probe-rs | Real Nucleo hardware, flashing, RTT | Attaching to Renode |
| Renode GDB stub | Source-level debugging in the emulator | Flashing real hardware |

## QEMU

QEMU was considered because it is small and readily available. The closest
machine is:

```sh
qemu-system-arm -M netduinoplus2
```

`netduinoplus2` is an STM32F405RG board. The F405 is a superset of the F401:
same Cortex-M4F core and many shared peripheral addresses/interrupts, but more
flash and RAM, a higher maximum clock, and extra peripherals.

That does not make it a drop-in F401RE model. The QEMU machine does not provide
the combination this firmware needs:

- DMA controller coverage for the USART2 RX/TX streams.
- Full GPIO model for the pins used by USART2.
- Full RCC/PLL model matching the 84 MHz clock tree.
- The same USART/DMA request wiring as the real F401.

A typical QEMU invocation looks like:

```sh
qemu-system-arm \
  -M netduinoplus2 \
  -cpu cortex-m4 \
  -kernel firmware/target/thumbv7em-none-eabihf/release/protocol-auditor-firmware \
  -nographic
```

It may reach some firmware code, but it is not a trustworthy model of the
DMA-backed serial path. A successful boot in QEMU would not prove that the
USART2 DMA path works.

### Semihosting

QEMU can provide ARM semihosting:

```sh
qemu-system-arm \
  -M netduinoplus2 \
  -cpu cortex-m4 \
  -kernel firmware.elf \
  -nographic \
  -semihosting-config enable=on,target=native
```

Semihosting lets target code ask the host to print text or open files. It is a
debug channel, not a UART model. It does not create USART2, DMA1, or the
request line between them.

It would only be useful if you built a separate, polled, protocol-only firmware
that used semihosting for logging. That would test parser/framing logic, not the
real transport. It is a different experiment from SIL.

## probe-rs

probe-rs is the right tool for the physical Nucleo:

```sh
probe-rs run --chip STM32F401RETx \
  firmware/target/thumbv7em-none-eabihf/release/protocol-auditor-firmware
```

It can flash the board, attach a debugger, and read RTT output.

It cannot target Renode. Renode does not expose a CMSIS-DAP/J-Link/ST-Link probe
endpoint. There is no probe for probe-rs to open.

For Renode, use:

```text
sysbus LoadELF @.../protocol-auditor-firmware
```

and, if needed:

```text
machine StartGdbServer 3333
```

Then connect with `arm-none-eabi-gdb`:

```gdb
target remote :3333
```

## RTT and defmt

The firmware uses `defmt-rtt`. RTT relies on a control block in target RAM and
a debug probe that knows how to read it. Renode does not provide RTT out of the
box, so `defmt` log output will not appear automatically.

Options:

- Log over USART2 and read the PTY.
- Add a custom RTT reader on the Renode side.
- Use GDB to inspect state instead of relying on log output.
- On real hardware, use probe-rs, which supports RTT.

Do not assume that because `defmt-rtt` is compiled in, Renode will show it.

## Choosing the right tool

Use the host test suite when you are changing:

- Framing and length checks.
- CRC-8/ATM.
- Parser resynchronisation.
- Bus mapping.
- Scenario replay.

Use Renode when you are changing:

- Firmware boot and clock setup.
- USART2 configuration.
- DMA stream setup.
- The PTY/host integration.
- Interrupt behaviour that can be modelled.

Use real hardware when you are changing:

- Pin muxing and electrical behaviour.
- Real baud-rate tolerance.
- ST-LINK VCP behaviour.
- USB and probe interaction.
- Timing that depends on the actual board.

Use QEMU only for experiments that do not depend on the missing STM32F4
peripherals. In this project, that is a narrow set.
