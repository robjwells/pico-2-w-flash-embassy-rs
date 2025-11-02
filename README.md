# Pico W Embassy Blinky

Firmware for the Raspberry Pi Pico W that uses the Embassy async ecosystem to
toggle the CYW43 Wi-Fi chip’s GPIO0 (the onboard LED) and stream status logs
over USB CDC. It is intentionally minimal so you can confirm the SPI connection
to the CYW43 is alive before building out networking features.

## Prerequisites

- Rust toolchain with the `thumbv8m.main-none-eabi` target installed  
  `rustup target add thumbv8m.main-none-eabi`
- [`picotool`](https://github.com/raspberrypi/picotool) available on your PATH
  (used by `.cargo/config.toml` to load the ELF over USB)
- A USB cable connected to the Pico W’s USB port
- Optional: a serial terminal such as `screen`, `picocom`, or `minicom`

### Platform Setup

Below are quick-start commands for installing the global tools on common
platforms. These install Rust via `rustup`, add the cross-compilation target,
and pull in `elf2uf2-rs` plus a basic serial terminal.

#### macOS (Homebrew)

```bash
brew install rustup-init picotool screen
rustup-init -y
source "$HOME/.cargo/env"
rustup target add thumbv8m.main-none-eabi
```

#### Fedora

```bash
sudo dnf install rustup gcc picotool screen
rustup-init -y
source "$HOME/.cargo/env"
rustup target add thumbv8m.main-none-eabi
```

#### Ubuntu / Debian

```bash
sudo apt update
sudo apt install curl build-essential pkg-config libusb-1.0-0-dev screen picotool
curl https://sh.rustup.rs -sSf | sh -s -- -y
source "$HOME/.cargo/env"
rustup target add thumbv8m.main-none-eabi
```

## Building & Flashing

`cargo run` is wired to `picotool`, so the board must be in BOOTSEL (USB boot)
mode before you kick off a build. Hold BOOTSEL while plugging the Pico W in (or
while tapping RESET if you have a button wired), and release once it enumerates.

```bash
cargo run --release
```

Picotool will detect the board, update only changed flash sectors, verify the
write, and then start the new firmware automatically. The `RPI-RP2` drive will
disappear once execution begins—that’s expected.

## Deploying Without a Debug Probe

If you prefer to upload the ELF manually (or your distro lacks packaged
`picotool`), build it from source:

```bash
sudo apt install cmake build-essential pkg-config libusb-1.0-0-dev git
git clone https://github.com/raspberrypi/picotool.git
cd picotool
mkdir build && cd build
cmake ..
cmake --build .
sudo cmake --install .
```

Then keep `.cargo/config.toml`’s runner set to:

```toml
[target.thumbv8m.main-none-eabi]
runner = "picotool load --update --verify --execute -t elf"
```

You can also flash manually at any time with:

```bash
picotool load --update --verify --execute -t elf target/thumbv8m.main-none-eabi/release/pico2w-embassy
```

## Viewing Logs Over USB

The firmware exposes a USB CDC serial port for human-readable logs. After the
board restarts, locate the device and connect with your favourite terminal
program:

```bash
ls /dev/tty.usbmodem*
screen /dev/tty.usbmodemXXXX 115200
```

Exit `screen` with `Ctrl+A` followed by `Ctrl+\`. You should see bring-up
messages (firmware load, MAC address, etc.) along with a heartbeat counter that
increments once per LED blink cycle.

## Project Structure

- `src/main.rs` – Embassy executor entry point and CYW43 bring-up logic
- `firmware/` – CYW43439 Wi-Fi firmware blobs required by the driver
- `memory.x` – Linker script matching the Pico W memory layout
- `.cargo/config.toml` – Target configuration and runner setup

## Customisation Ideas

- Swap the heartbeat loop for Wi-Fi scans or TCP server examples from Embassy.
- Add additional USB CDC channels (the logger already shares a builder for you).
- Change log verbosity by adjusting the `LevelFilter` in `src/main.rs`.

## License

Same as Embassy (MIT or Apache-2.0). See `Cargo.toml` for details.
