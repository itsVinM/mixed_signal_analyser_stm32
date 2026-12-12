# Docker and OrbStack notes

The container exists so a clean checkout can build and test both the host tool
and the firmware without installing Rust, the ARM target, or probe-rs on the
host.

On macOS, OrbStack provides the Docker-compatible engine.

## Start the engine

OrbStack was already running during this investigation, but the normal start
commands are:

```sh
orb start
# or:
open -a OrbStack
```

Wait until Docker answers:

```sh
docker info
```

Check the active context if commands seem to go to the wrong engine:

```sh
docker context ls
```

The OrbStack context is usually named `orbstack`.

## Build from the repository root

The Dockerfile lives in `container/`, but its build context must be the
**repository root**.

Why: the Dockerfile copies files that live at the root:

```dockerfile
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY firmware/src ./firmware/src
```

If the context is `container/`, those files are not in the context at all.

Use the current helper script:

```sh
./container/init-docker.sh build
```

Or build directly:

```sh
docker build -f container/Dockerfile -t protocol-auditor-stm32 .
```

The tag must match what you pass to `docker run`. The current helper uses
`protocol-auditor-stm32` as `IMAGE_NAME`. Some comments in the Dockerfile still
use the older name `faultforge`; that is only a tag.

Then:

```sh
docker run --rm protocol-auditor-stm32 --help
```

## The error this avoids

This command is wrong from the repository root:

```sh
docker build -t faultforge .
```

It fails with:

```text
failed to read dockerfile: open Dockerfile: no such file or directory
```

There is no `Dockerfile` at the repository root. Docker looked there because
`docker build` defaults to `./Dockerfile` and uses `.` as the context. The
two separate ideas are:

- **Dockerfile path**: `-f container/Dockerfile`
- **Build context**: the final `.` or an absolute path

The context must be the repository root because of the `COPY` instructions.

The current `container/init-docker.sh` already handles this:

```bash
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
docker build -f "$ROOT/container/Dockerfile" -t "$IMAGE_NAME" "$ROOT"
```

If you see the old `open Dockerfile: no such file or directory` error, you are
running an older copy of the script or invoking `docker build` manually from
the wrong directory.

## Compose caveat

`container/compose.yaml` uses:

```yaml
build:
  context: .
```

Docker Compose resolves a relative build context relative to the compose
file's directory. With the compose file in `container/`, that context is
`container/`, not the repository root. The Dockerfile's `COPY` steps will then
fail to find `Cargo.toml`, `src/`, and `firmware/src/`.

Options:

- Use the direct `docker build -f container/Dockerfile ... .` command.
- Change the compose build context to `..`.
- Move the compose file to the repository root.

Do not assume `docker compose -f container/compose.yaml build` will use the
repository root just because you invoked it from there.

## macOS serial-port caveat

Docker on macOS runs Linux inside a VM. A macOS device such as
`/dev/cu.usbmodem1101` is not automatically a Linux device inside the
container. Passing it with `--device` is a Linux-style operation and commonly
fails or is ignored on macOS.

The helper's `run` command uses:

```sh
--device "$SERIAL_DEVICE:$SERIAL_DEVICE"
```

That pattern is intended for Linux, where the ST-LINK VCP is usually
`/dev/ttyACM0` or `/dev/ttyUSB0`.

For the SIL workflow:

- Use the container for building and running host-side tests.
- Run the host CLI on macOS against `/tmp/f401-uart` (Renode PTY).
- Run the host CLI on macOS against the real `/dev/cu.*` device for hardware.
- If you need serial access from inside a Linux container on macOS, use a TCP
  serial bridge or verify that your specific OrbStack/Docker setup supports
  USB passthrough.

Do not spend time debugging `--device /dev/cu.*` until you have confirmed the
container can see a Linux-side serial device.

## Useful container commands

Build:

```sh
./container/init-docker.sh build
```

Run the image and show CLI help:

```sh
docker run --rm protocol-auditor-stm32 --help
```

Open a shell in the image:

```sh
./container/init-docker.sh shell
```

List serial ports visible **inside** the container:

```sh
./container/init-docker.sh ports
```

If `ports` shows nothing, the host serial device was not passed through. That
is expected on most macOS Docker setups.

## Learning note: BUILDPLATFORM

The Dockerfile uses:

```dockerfile
FROM --platform=$BUILDPLATFORM rust:${RUST_VERSION}-slim AS sender-builder
```

That is deliberate. The Rust compiler runs natively on the build machine
instead of being emulated under QEMU. On Apple Silicon this makes the build
much faster. The resulting image is a native host tool image, not a
multi-architecture distribution.
