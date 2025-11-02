# Pico W Embassy Blinky

Firmware for the Raspberry Pi Pico W that uses the Embassy async ecosystem to
toggle the CYW43 Wi-Fi chip’s GPIO0 (the onboard LED) and stream status logs
over USB CDC. It is intentionally minimal so you can confirm the SPI connection
to the CYW43 is alive before building out networking features.

## Prerequisites

- Rust toolchain with the `thumbv8m.main-none-eabi` target installed  
  `rustup target add thumbv8m.main-none-eabi`
- [`elf2uf2-rs`](https://github.com/JoNil/elf2uf2-rs) in `$PATH` (used by
  `.cargo/config.toml` as the `cargo run` runner)
- A USB cable connected to the Pico W’s USB port
- Optional: a serial terminal such as `screen`, `picocom`, or `minicom`

## Building & Flashing

The project is configured to convert and copy the UF2 image automatically when
you run in release mode.

```bash
cargo run --release
```

When prompted (or if nothing happens) reset the Pico W into BOOTSEL mode by
holding the BOOTSEL button while plugging it in, or by holding RESET and
releasing BOOTSEL first.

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

