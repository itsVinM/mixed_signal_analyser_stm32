#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

RENODE_BIN="${RENODE_BIN:-renode}"
RENODE_PREFIX="${RENODE_PREFIX:-$(brew --prefix renode 2>/dev/null || true)}"
STOCK_REPL="${STOCK_REPL:-$RENODE_PREFIX/libexec/platforms/cpus/stm32f4.repl}"
ELF="${ELF:-$ROOT/target/thumbv7em-none-eabihf/release/firmware}"
PTY="${PTY:-/tmp/f401-uart}"
MONITOR_PORT="${MONITOR_PORT:-12345}"

OUT="$ROOT/renode/generated"
REPL="$OUT/stm32f401re.repl"
RESC="$OUT/f401-sil.resc"
LOG="$OUT/renode.log"

command -v "$RENODE_BIN" >/dev/null || { echo "renode not found"; exit 1; }
[[ -f "$STOCK_REPL" ]] || { echo "stock platform not found: $STOCK_REPL"; exit 1; }
[[ -f "$ELF" ]] || {
  echo "firmware ELF not found: $ELF"
  echo "build it first:"
  echo "  (cd firmware && cargo build --release --locked --target thumbv7em-none-eabihf)"
  exit 1
}

mkdir -p "$OUT"
cp "$STOCK_REPL" "$REPL"

python3 - "$REPL" <<'PY'
import sys

path = sys.argv[1]
s = open(path).read()

edits = [
    (
        "sram: Memory.MappedMemory @ sysbus 0x20000000\n"
        "    size: 0x00040000",
        "sram: Memory.MappedMemory @ sysbus 0x20000000\n"
        "    size: 0x00018000",
    ),
    (
        "flash: Memory.MappedMemory @ sysbus 0x08000000\n"
        "    size: 0x200000",
        "flash: Memory.MappedMemory @ sysbus 0x08000000\n"
        "    size: 0x00080000",
    ),
    (
        "usart2: UART.STM32_UART @ sysbus <0x40004400, +0x100>\n"
        "    -> nvic@38",
        "usart2: UART.STM32_UART @ sysbus <0x40004400, +0x100>\n"
        "    -> nvic@38\n"
        "    frequency: 42000000\n"
        "    DMARequest -> dma1@5",
    ),
    (
        "timer4: Timers.STM32_Timer @ sysbus 0x40000800\n"
        "    -> nvic@30\n"
        "    frequency: 10000000",
        "timer4: Timers.STM32_Timer @ sysbus 0x40000800\n"
        "    -> nvic@30\n"
        "    frequency: 84000000",
    ),
]

for old, new in edits:
    if old not in s:
        sys.exit(f"platform format changed; missing:\n{old}")
    s = s.replace(old, new, 1)

open(path, "w").write(s)
PY

cat > "$RESC" <<EOF
:name: STM32F401RE SIL
:description: Boot the protocol auditor firmware and expose USART2 on a PTY.

using sysbus

mach create "f401"
machine LoadPlatformDescription @$REPL
sysbus LoadELF @$ELF

emulation CreateUartPtyTerminal "uart" "$PTY"
connector Connect sysbus.usart2 uart

start
EOF

rm -f "$PTY" "$LOG"

"$RENODE_BIN" --disable-gui -P "$MONITOR_PORT" "$RESC" >"$LOG" 2>&1 &
PID=$!

trap 'kill "$PID" 2>/dev/null || true; wait "$PID" 2>/dev/null || true' EXIT

for _ in $(seq 1 100); do
    if [[ -e "$PTY" ]] && grep -q "Machine started" "$LOG" 2>/dev/null; then
        break
    fi
    sleep 0.1
done

if [[ ! -e "$PTY" ]] || ! grep -q "Machine started" "$LOG"; then
    echo "Renode did not start cleanly"
    tail -60 "$LOG"
    exit 1
fi

echo "Renode pid: $PID"
echo "Monitor:    localhost:$MONITOR_PORT"
echo "PTY:        $PTY"
echo "Log:        $LOG"

cargo run -p capture --release -- --port "$PTY" --out /tmp/f401-capture.csv --baud 921600