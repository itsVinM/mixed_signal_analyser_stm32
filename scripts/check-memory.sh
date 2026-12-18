#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SIZE_TOOL="${ARM_SIZE:-arm-none-eabi-size}"
MAX_FIRMWARE_FLASH=$((432 * 1024))
MAX_BOOTLOADER_FLASH=$((28 * 1024))
MAX_STATIC_RAM=$((64 * 1024))

check_image() {
  local name="$1"
  local flash_budget="$2"
  local ram_budget="$3"
  local elf="$4"
  local text data bss

  if [[ ! -f "$elf" ]]; then
    echo "missing ELF for $name: $elf" >&2
    return 1
  fi

  read -r text data bss < <(
    "$SIZE_TOOL" --format=berkeley "$elf" |
      awk 'NR == 2 { print $1, $2, $3 }'
  )

  local flash_used=$((text + data))
  local ram_used=$((data + bss))

  printf '%s: flash %d/%d bytes (text=%d data=%d), static RAM %d/%d bytes (data=%d bss=%d)\n' \
    "$name" "$flash_used" "$flash_budget" "$text" "$data" \
    "$ram_used" "$ram_budget" "$data" "$bss"

  if (( flash_used > flash_budget )); then
    echo "$name exceeds its flash budget" >&2
    return 1
  fi
  if (( ram_used > ram_budget )); then
    echo "$name exceeds its static RAM budget" >&2
    return 1
  fi
}

check_image \
  "analog firmware" "$MAX_FIRMWARE_FLASH" "$MAX_STATIC_RAM" \
  "$ROOT/target/thumbv7em-none-eabihf/release/firmware"
check_image \
  "digital firmware" "$MAX_FIRMWARE_FLASH" "$MAX_STATIC_RAM" \
  "$ROOT/target/digital/thumbv7em-none-eabihf/release/firmware"
check_image \
  "bootloader" "$MAX_BOOTLOADER_FLASH" "$MAX_STATIC_RAM" \
  "$ROOT/target/thumbv7em-none-eabihf/release/bootloader"
