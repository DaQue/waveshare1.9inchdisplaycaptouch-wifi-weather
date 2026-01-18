# Waveshare ESP32-C6 Touch LCD 1.9"

Firmware bring-up for the Waveshare ESP32-C6 Touch LCD 1.9 (ST7789V2 + CST816). Hardware truth, phases, and pin locks live in `AGENTS.md`—read that first.

## Build/flash
- Release build/flash/monitor (default port already set): `cargo run --release`
- If the port changes: `ESPFLASH_PORT=/dev/serial/by-id/your-port cargo run --release`
- Clippy/format before handoff or phase complete: `cargo fmt && cargo clippy --release`

## Status
- Phase 1–5: heartbeat + serial console + ST7789 fill + baseline UI OK.
- Phase 6: I2C scan (GPIO18 SDA / GPIO8 SCL) finds CST816 @0x15 and QMI8658 @0x6B; CST816 chip ID read as 0xB4.
- Phase 7: Touch polling draws dots and drives up/down buttons with a ramping counter (hold to speed up).
- Phase 8: scaffold moved to `esp-radio`/`esp-rtos` (git `esp-hal` mono-repo). `--features wifi` now builds and runs a scan stub (no connect/HTTP yet).
- Phase 9.5: Inter font system (24/32/48 px) generated and wired for UI text.
- UI: dark palette + top bar, right-side info cards, and bottom forecast strip; forecast screen cards simplified for Inter fit.

## Fonts (Inter)
- Regenerate bitmap fonts from the Inter zip: `python3 tools/gen_inter_fonts.py --zip /home/david/Downloads/Inter-4.0.zip`

## Touch UI (Phase 7)
- Blue “UP” button: x=12–158, y=24–112.
- Red “DOWN” button: x=12–158, y=208–296.
- Hold to ramp: +/–1 every 250 ms, then +/–2 every 150 ms, then +/–5 every 75 ms.

## Notes
- Backlight on GPIO15; display SPI on GPIO4/5/6/7/14 as locked in `AGENTS.md`.
- No touch INT/RESET wired; polling only.
- Keep `AGENTS.md` in sync with any hardware evidence changes.
