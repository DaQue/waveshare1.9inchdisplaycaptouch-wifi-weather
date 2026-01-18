# AGENTS.md — ESP32-C6 Touch LCD 1.9" (ST7789V2 + CST816) → Weather Dashboard (Rust)

This file is the single source of truth for this repo: hardware truth + bring-up order + rules.  
Follow it exactly. No guessing, no pin inventing, no “helpful” rewires.

---

## 0) Non-Negotiable Working Rules (Codex)

These rules exist to protect working hardware, avoid regressions, and keep the repo postable.  
Some are **always-on**, some are **push / phase-complete gates**.

---

### 0.1 Always build before asking me to try (ALWAYS)

After ANY code change that should compile:
- Run: `cargo build`
- If the phase targets release flashing/perf: `cargo build --release`

Only then ask me to flash/test.

If build fails:
- Fix it yourself.
- Do NOT ask me to try broken code.

---

### 0.2 Formatting + lint gates (PUSH / PHASE COMPLETE)

These are **quality gates**, not bring-up blockers.

Run when:
- a phase is completed, or  
- you are about to push, or  
- you are handing me a build to test.

Required:
- `cargo fmt`
- `cargo clippy` (fix warnings where reasonable)

---

### 0.3 Baby steps only (ALWAYS)

- Add one subsystem per phase.  
- Each phase has an **exit test** (serial + visible proof).  
- Do not refactor during bring-up phases unless required to proceed.

---

### 0.4 Do not drift hardware truth (PUSH / EVIDENCE CHANGE)

All pins/ICs in this file are locked.

Update this file when:
- a phase is completed and pushed, or  
- new evidence changes the hardware truth (schematic, demo code, probing, scans).

Never silently change pins in code without updating this file.

---

### 0.5 No giant main.rs (PUSH / PHASE COMPLETE)

Target: keep `src/main.rs` under **350 lines** by moving functionality into modules.

This is a **push / phase-complete requirement**, not a bring-up requirement:
- During active bring-up, `main.rs` may temporarily exceed 350 lines.  
- Before any “phase completed” push (or when making the repo share/post-ready), refactor into modules so `main.rs` is ~350 lines or less.  
- Exception: Comments may push it slightly over 350.

---

## 1) North Star

A reliable Rust firmware that:
- Connects to Wi-Fi  
- Fetches local weather from the internet  
- Displays via embedded-graphics:
  - Temperature  
  - Humidity  
  - “Feels like”  
  - Wind speed + direction  
  - Condition (rain/snow/clouds/etc)  
  - Last updated time  
- Uses capacitive touch for interaction (tap to refresh, etc.)  
- Handles failures (offline/cache/backoff) safely

---

## 2) Hardware Truth (LOCKED)

### MCU
- ESP32-C6 (RISC-V, Wi-Fi 6 2.4 GHz, BLE 5, native USB)  
- Onboard flash: 8 MB (ESP32-C6FH8)

### Board
- Waveshare **ESP32-C6-Touch-LCD-1.9**

---

### Display

- Size: 1.9"  
- Resolution: 170×320  
- Panel: IPS  
- Interface: 4-wire SPI  
- Driver IC: **ST7789V2**

**Orientation (landscape, USB on right, text left-to-right):**
- MADCTL = `0x60` (swap X/Y + mirror X).
- Display width/height = 320×170 with `x_offset=0`, `y_offset=35`.

**LCD pins**
- GPIO4  → LCD_DIN (MOSI)  
- GPIO5  → LCD_CLK  
- GPIO6  → LCD_DC  
- GPIO7  → LCD_CS  
- GPIO14 → LCD_RST  
- GPIO15 → LCD_BL  

SPI is shared with microSD.

---

### Touch

- Type: Capacitive  
- Interface: I²C  
- Touch IC: **CST816**

**Touch pins**
- GPIO8  → TP_SCL  
- GPIO18 → TP_SDA  
- GPIO21 → TP_RST (**not connected on PCB**)  
- GPIO22 → TP_INT (**not connected on PCB**)

Touch is **polling-only** on this hardware.  
Do not implement reset or interrupt paths unless new hardware evidence appears.

---

### IMU

- Chip: **QMI8658** (6-axis accel + gyro)  
- Interface: I²C (shared with touch)

**IMU pins**
- GPIO8  → IMU_SCL  
- GPIO18 → IMU_SDA  
- GPIO1  → IMU_INT1  
- GPIO2  → IMU_INT2  

---

### microSD

- Slot: TF / microSD  
- Interface: SPI (shared with LCD)

**SD pins**
- GPIO4  → SD_MOSI  
- GPIO5  → SD_CLK  
- GPIO19 → SD_MISO  
- GPIO20 → SD_CS  

---

### IO Expander

- Chip: **TCA9554** (8-bit I²C GPIO expander)  
- Interface: I²C (shared bus)

Pins exposed through the expander only.  
Do not treat expander pins as MCU GPIOs.

---

### Power / Misc

- Li-ion battery connector (3.7 V)  
- Onboard charger + charge LED  
- BOOT and RESET buttons  
- USB-C for power/programming/serial  

No WS2812 RGB LED on the **touch** version.

---

## 3) Architecture Plan (keep main small)

Target module layout (adjust as needed):
- `src/main.rs` — minimal orchestration (init + app loop)  
- `src/board.rs` — pin map + peripheral setup helpers  
- `src/display.rs` — ST7789 glue + embedded-graphics DrawTarget  
- `src/touch.rs` — CST816 driver (polling)  
- `src/ui.rs` — UI layout + drawing  
- `src/wifi.rs` — connect/reconnect + status  
- `src/weather.rs` — HTTP fetch + JSON parse  
- `src/time.rs` — NTP/time formatting (optional)  
- `src/log.rs` — log helpers/tags

---

## 4) Bring-up Roadmap (PHASES)

### Phase 0 — Repo scaffold + truth files
Goal: repo structure exists; this file is accurate.

Exit: documentation only.

---

### Phase 1 — Heartbeat
Goal: visible “alive”.

- Pulse LCD backlight (GPIO15) and log.

Exit:
- visible heartbeat  
- `cargo build`

---

### Phase 2 — Flash + serial hello

- `[BOOT] hello`  
- uptime log every second

Exit:
- stable serial output  
- `cargo build`

---

### Phase 3 — Serial debug console

Commands:
- `i` → info  
- `p` → print pins/ICs  
- `r` → reboot

Exit:
- commands always work  
- `cargo build`

---

### Phase 4 — Display power + solid fill

- SPI init  
- reset (GPIO14)  
- BL on (GPIO15)  
- real ST7789 init from Waveshare demo  
- fill screen

Exit:
- solid fill every boot  
- `cargo build` or `--release`

---

### Phase 5 — embedded-graphics baseline

- shapes + text  
- show “DISPLAY OK”

Exit:
- stable UI  
- `cargo build`

---

### Phase 6 — Touch bring-up

6A: I²C scan  
6B: polling touch, log coords, draw dot  
6C: INT not applicable on this hardware

Exit:
- stable coordinates  
- `cargo build`

---

### Phase 7 — Touch + UI smoke test

- buttons, counters, logs

Exit:
- reliable UI  
- `cargo build`

---

### Phase 8 — Wi-Fi bring-up

- connect, IP, RSSI, HTTP GET

Exit:
- reconnect stable  
- `cargo build`

---

### Phase 9 — Weather fetch + parse

- HTTP + JSON parse  
- clean serial output

Exit:
- stable parse  
- `cargo build`

---

### Phase 9.5 — UI font system (Inter, mandatory)

- All UI text must use Inter (from https://rsms.me/inter/); allowed TTFs: Inter-Regular.ttf (normal), Inter-Bold.ttf (emphasis only).  
- Generate embedded-graphics bitmap fonts at exact heights: 24 px (labels/buttons), 32 px (headers/values), 48 px (primary counters). Do not scale smaller fonts.  
- File layout: `src/fonts/inter_24.rs`, `src/fonts/inter_32.rs`, `src/fonts/inter_48.rs`, `src/fonts/mod.rs`; each module exposes `pub static INTER_24/32/48: MonoFont` and all are re-exported from `fonts::`.  
- Character set only: 0–9, A–Z, a–z, symbols `: . - _ % + / ( ) [ ] ,`. Built-in ASCII fonts are forbidden for UI (OK for temporary debug).  
- Usage rule: UI text must call these Inter fonts (e.g., `MonoTextStyle::new(&INTER_32, ...)`); hero numbers/counters must use `INTER_48`. Target appearance: modern, clean, high readability on the 1.9" touch display.

Exit:
- Inter font modules generated + wired; UI renders with Inter only  
- `cargo build`

---

### Phase 10 — Weather UI

- full dashboard  
- cache + stale mode  
- refresh timer + touch refresh

Exit:
- readable + stable  
- `cargo build`

---

### Phase 11 — SD card screen capture (post‑completion add‑on)

Goal: optional SD card support to save rendered screens for later inspection.

- Add a reusable `sdcard` module/crate for init + mount + read/write.
- Start with FAT32 (broad embedded support).
- Save full screen buffers and UI snapshots on demand.

Exit:
- SD card mount + write/read smoke test  
- `cargo build`

---

## 5) Near-the-end Cleanup / Refactor Phase (MANDATORY)

- split modules  
- comments on init/pins/weirdness  
- `cargo fmt`  
- `cargo clippy`

Exit:
- clean build  
- `main.rs` ~350 lines or less

---

## 6) Definition of Done

- boots reliably  
- display always works  
- touch works  
- Wi-Fi stable  
- weather fetch stable  
- UI complete  
- cached fallback works  
- cleanup phase done

---

## 7) Current Progress (log)

- Date: 2026-01-16 — Added `esp_bootloader_esp_idf::esp_app_desc!()` and heartbeat logs (500 ms) with `[HB]` serial lines. `cargo fmt` + `cargo clippy --release` clean. Phase 2 wired: `serial.rs` prints `[BOOT] hello` and 1 Hz uptime logs. Phase 3 console wired: USB Serial/JTAG polling `i` (info), `p` (pins), `r` (software reset). Phase 4 started: ST7789V2 init over SPI (GPIO4 MOSI, GPIO5 CLK, GPIO7 CS, GPIO6 DC, GPIO14 RST) with solid fill (backlight GPIO15). Phase 5 baseline: embedded-graphics overlay draws a border, “DISPLAY OK”, and two diagonal button blocks. Default flash/monitor port still `/dev/serial/by-id/usb-Espressif_USB_JTAG_serial_debug_unit_A0:85:E3:AE:78:B0-if00`.  
- Build/flash: `cargo run --release` succeeds; default `ESPFLASH_PORT` set to `/dev/serial/by-id/usb-Espressif_USB_JTAG_serial_debug_unit_A0:85:E3:AE:78:B0-if00`. `ModemManager` may need to be stopped if it grabs `/dev/ttyACM1`.  
- Phase: Phase 1 heartbeat implemented (visible backlight blink expected) with release build OK.
- Date: 2026-01-17 — Phase 6A scan wired into `main` (GPIO18 SDA / GPIO8 SCL) and finds CST816 @0x15 + QMI8658 @0x6B. Phase 6B polling logs touch coords and draws dots; CST816 chip ID read (0xB4/B6 variant observed). Phase 7 UI: up/down buttons with ramping counter draw + serial logs. Added Phase 9.5 Inter font requirement. Phase 8 scaffold updated to esp-radio/esp-rtos (git `esp-hal` mono-repo); `wifi` feature now builds and starts RTOS + scan stub (no connect yet).
- Date: 2026-01-18 — Display orientation confirmed for landscape (USB right, text LTR): MADCTL `0x60`, size 320x170, offsets x=0 y=35. UI palette shifted to dark UI with top bar, right-side info cards, and bottom forecast strip; forecast screen cards simplified for Inter font fit. Forecast top bar now shows time; battery indicator removed.
