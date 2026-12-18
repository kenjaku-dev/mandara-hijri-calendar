# Hijri & Gregorian Calendar (`hijri-calendar`)

A 100% offline, Arabic (RTL) and English (LTR) WebAssembly component plugin for [Mandara Shell](https://github.com/theHamdiz/mandara).

## Features

- **Offline Hijri ↔ Gregorian Conversion**
  - **Umm al-Qura** (default): compact 290-byte bit-packed table covering `1356–1500 AH` (`1937-03-14` to `2077-11-16`), derived from Unicode ICU4C's `UMALQURA_MONTHLENGTH` table (Unicode-3.0 license), with a continuous **Tabular Islamic (Kuwaiti / Civil)** seam outside that range.
  - **Tabular Islamic (Civil)**: selectable directly in settings (`calculation_method = "tabular_civil"`).
  - **Moon sighting adjustment** (`hijri_offset_days`, `-2..=+2`): `+1` shifts the displayed Hijri date forward by 1 day (e.g., to match an earlier local moon sighting), `-1` shifts it backward by 1 day.
  - **Local UTC offset** (`utc_offset_hours`, `-12..=+14`): Mandara's WASM sandbox exposes UTC epoch milliseconds (`host::now_unix_ms()`) without a timezone database, so this shifts the midnight rollover to your local zone.
- **Two-Way Interactive Converter**
  - **Gregorian → Hijri (`G to H` / `م إلى هـ`)**: live conversion from `YYYY-MM-DD` (accepts both Western `0-9` and Eastern Arabic `٠-٩` digits).
  - **Hijri → Gregorian (`H to G` / `هـ إلى م`)**: year input + direction-agnostic month/day steppers with automatic clamping for 29- vs 30-day months.
  - One-click **Reset to Today** and **Copy** actions.
- **9 Annual Islamic Events Countdown**
  - Core (always shown): Ramadan (`1 Ramadan`), Laylat al-Qadr (`27 Ramadan`, est.), Eid al-Fitr (`1 Shawwal`), Day of Arafah (`9 Dhu al-Hijjah`), Eid al-Adha (`10 Dhu al-Hijjah`), Islamic New Year (`1 Muharram`).
  - Optional (`show_optional_events = true`): Ashura (`10 Muharram`), Mawlid al-Nabi (`12 Rabi' al-Awwal`), Isra' and Mi'raj (`27 Rajab`).
  - Sorted chronologically from nearest upcoming event, highlighting the next event in a dedicated card with proper English and Arabic pluralization (`اليوم` / `غداً` / `بعد يومين` / `بعد ٥ أيام` / `بعد ٤٢ يوماً`).
- **Four Native Mandara Surfaces**
  - **Bar Pill**: compact Hijri date, next event countdown, or both.
  - **Floating Panel** (`380 × 700`): dual-date header card with copy actions, interactive converter, highlighted next event card, and scrollable remaining events list.
  - **Sidebar Card**: compact dual-date summary with nearest event countdown.
  - **Desktop Widget** (`id = "today"`): minimalist card honoring Mandara's per-widget `calendar` (`hijri`, `gregorian`, `both`, `none`), `numerals`, and `language` settings.

## Permissions

| Permission | Purpose |
|---|---|
| `clipboard.write` | Required only when clicking **Copy Hijri**, **Copy Gregorian**, or **Copy** on a converted date. If ungranted in Studio → Plugins → Permissions, the panel shows a polite hint instead of failing. |

- **Network permissions:** None (100% offline).
- **Filesystem permissions:** None.
- **Commands permission:** None.

## Settings (`plugin.toml`)

| Key | Type | Default | Values / Range |
|---|---|---|---|
| `language` | `choice` | `"auto"` | `"auto"`, `"ar"`, `"en"` |
| `hijri_offset_days` | `number` (slider) | `0` | `-2..=2` (step `1`, unit ` d`) |
| `bar_display_mode` | `choice` | `"hijri_date"` | `"hijri_date"`, `"next_event_countdown"`, `"both"` |
| `numeral_style` | `choice` | `"latin"` | `"latin"`, `"eastern_arabic"` |
| `show_optional_events` | `bool` | `true` | `true` / `false` |
| `calculation_method` | `choice` | `"umm_al_qura"` | `"umm_al_qura"`, `"tabular_civil"` |
| `utc_offset_hours` | `number` (slider) | `0` | `-12..=14` (step `1`, unit ` h`) |

## Build & Test

Mandara third-party plugins compile to a **WebAssembly component** targeting **`wasm32-wasip2`** (using `wit-bindgen = "0.63"` against `mandara:plugin@0.2.0` in `wit/plugin.wit`).

```bash
# Install the WebAssembly component target once
rustup target add wasm32-wasip2

# Run native pure-Rust unit tests (calendar, events, i18n, converter)
cargo test --lib

# Build the stripped, size-optimized WebAssembly component
cargo build --release --target wasm32-wasip2

# Lint the WASM build strictly
cargo clippy --release --target wasm32-wasip2 -- -D warnings
```

The compiled component is emitted at:
`target/wasm32-wasip2/release/hijri_calendar.wasm`

## Install Locally into Mandara

```bash
mkdir -p ~/.local/share/mandara/plugins-dev/hijri-calendar
cp plugin.toml icon.png cover.png ~/.local/share/mandara/plugins-dev/hijri-calendar/
cp -r locales ~/.local/share/mandara/plugins-dev/hijri-calendar/
cp target/wasm32-wasip2/release/hijri_calendar.wasm ~/.local/share/mandara/plugins-dev/hijri-calendar/plugin.wasm
```

Mandara hot-reloads plugins inside `plugins-dev/` automatically. Open the panel with:

```bash
mandara msg panel open hijri-calendar
```

To grant clipboard copying, open **Studio → Plugins → Hijri & Gregorian Calendar → Permissions** and enable **Copy text**.

## Package & Vet for Distribution

```bash
mkdir -p dist/hijri-calendar
cp plugin.toml icon.png cover.png dist/hijri-calendar/
cp -r locales dist/hijri-calendar/
cp target/wasm32-wasip2/release/hijri_calendar.wasm dist/hijri-calendar/plugin.wasm
tar -czf dist/hijri-calendar.mandara.tar.gz -C dist hijri-calendar

# Run Mandara's sandbox compliance check (when Mandara is installed)
mandara msg plugins vet ./dist/hijri-calendar
```

## UI & Preview Notes

- Uses Mandara's semantic tones (`Normal`, `Muted`, `Accent`, `Warning`) only—no hardcoded colors—so it adapts automatically to light/dark looks and Material You (HCT) wallpaper palettes.
- Layouts follow a 4 px spacing rhythm (`4`, `8`, `12` px) with `Group` sections, a single accented `Card` for the nearest event, and direction-agnostic `chevron-up` / `chevron-down` steppers so RTL mirroring in Arabic keeps controls intuitive.
- View strings are localized in `src/i18n.rs`, while `locales/ar.toml` holds Studio settings and widget catalog labels without colliding with view labels; forcing `language = "en"` works even when Mandara's shell locale is `ar`.
- Verified with `mandara msg plugins vet ./dist/hijri-calendar` (`{"ok": true}`). Live screenshots were not captured during this build.
