# ROADMAP.md  
## Waveshare ESP32-C6 Touchscreen (no_std, embedded-graphics)

### Project purpose
Build a Rust-native touchscreen app stack on the Waveshare ESP32-C6 1.9" board using:

- esp-hal  
- mipidsi (ST7789)  
- embedded-graphics  
- CST816 touch (I²C, polled)  
- a small custom UI framework (buttons, screens, state)

This repo is hardware-truth.  
All future features build on top of a stable display + touch base.

---

## 🔒 Guardrails

- no_std only  
- embedded-graphics only (no LVGL)  
- Display must never regress once stable  
- Touch must be validated before any UI work  
- Hardware init code is “sacred” once proven  
- Visual proof at every milestone  

---

## 🧭 Milestone roadmap

---

# ✅ M0 — Toolchain & Flash Sanity

Goal: prove we can build and flash no_std firmware.

Deliverables:
- Project builds for `riscv32imac-unknown-none-elf`
- Board flashes reliably
- Serial monitor opens

Success condition:
- Firmware runs an idle loop without reset.

Non-goals:
- No peripherals yet.

---

# ✅ M1 — Power, Backlight, Reset

Goal: prove basic GPIO control.

Deliverables:
- Backlight GPIO configured and driven
- LCD reset line toggled with correct delays

Success condition:
- Backlight visibly turns on/off
- No display init yet

This stage isolates power + pin correctness.

---

# ✅ M2 — LCD Bring-Up (ST7789)

Goal: prove SPI + panel init.

Deliverables:
- SPI peripheral configured
- ST7789 initialized via mipidsi
- Screen clears to a solid color

Success condition:
- Screen reliably clears every boot

Notes:
- Orientation may be wrong.
- Colors may be inverted.
- That’s fine here.

This locks in hardware + timing.

---

# ✅ M3 — Graphics Proof (embedded-graphics)

Goal: prove the draw pipeline.

Deliverables:
- Full-screen border
- “HELLO” text
- At least one filled primitive

Success condition:
- Shapes and text are stable and repeatable.

At this point:
- SPI is correct
- Color format is correct
- Framebuffer logic is correct

---

# ✅ M4 — Touch Bring-Up (CST816)

Goal: raw touch data.

Deliverables:
- I²C bus configured
- CST816 detected (0x14 or 0x15)
- Polling implemented
- Raw x/y extracted

Success condition:
- Touch events printed to serial
- Touch draws a dot on screen

Notes:
- No gestures
- No UI yet
- Expect inverted/rotated coordinates

This locks in sensor correctness.

---

# ✅ M5 — Rotation Unification

Goal: display and touch agree.

Deliverables:
- Final LCD rotation selected
- Touch coordinates transformed to match
- (0,0) touch == top-left pixel

Success condition:
- Finger exactly tracks pixel position.

This milestone is critical.  
No UI work before this is perfect.

---

# ✅ M6 — Mini UI Framework

Goal: basic widgets and state.

Deliverables:
- Button struct
- hit-testing
- pressed/released visual states
- label rendering

Success condition:
- At least two on-screen buttons
- Pressing changes visuals
- Pressing triggers a state change

No heap required.  
Redraw whole screen first. Optimize later.

---

# ✅ M7 — Screen Management

Goal: app structure.

Deliverables:
- “screen” abstraction (enum or trait)
- navigation between screens
- shared draw + event interface

Success condition:
- Button moves between two different screens.

---

# 🟡 M8 — Performance & Cleanliness

Goal: make it solid.

Deliverables:
- Dirty-rectangle redraws
- touch debounce / smoothing
- frame pacing
- panic handling visuals

Success condition:
- No flicker
- No missed touches
- stable runtime

---

# 🟢 M9 — Real Application Layer

Only starts after M0–M8 are complete.

Examples:
- Counter UI
- Settings UI
- Sensor pages
- Network UI later

This is where “the product” lives.

---

## 🧠 Known hardware facts

LCD — ST7789 SPI  
Resolution: 170×320  
Color: RGB565  

Touch — CST816 I²C  
INT and RST not connected → polling only.

Backlight must be driven by GPIO.

---

## ⚠️ Common failure points

- Backlight not enabled (looks dead)
- Wrong reset timing
- SPI mode mismatch
- ST7789 orientation offsets
- Wrong CST816 address
- Touch not rotation-mapped
- UI tested before raw touch is stable

---

## 🧪 Visual checkpoints

You are blocked unless:

- screen clears
- text draws
- dots follow finger
- one button toggles state

Anything else is noise.

---

## 🏁 Definition of “hardware stable”

The platform is considered stable when:

- LCD always initializes
- no random blank boots
- touch never locks up
- rotation never changes
- backlight always controlled

Only then is refactoring allowed.

