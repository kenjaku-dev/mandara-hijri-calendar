# Hijri & Gregorian Calendar (`hijri-calendar`) — Design Spec

**Target Path:** `/home/achraf/projects/moon-phase/` (standalone Rust crate + Mandara plugin bundle)
**Platform:** Mandara Shell (`https://github.com/theHamdiz/mandara`), plugin contract `mandara:plugin@0.2.0` (`crates/mandara-plugins/wit/plugin.wit`), target `wasm32-wasip2`, `wit-bindgen = "0.63"`

## Intent & Why
Provide a fast, 100% offline, Arabic (RTL) and English (LTR) Mandara Shell plugin for two-way Hijri ↔ Gregorian date conversion and annual Islamic event countdowns, styled natively with Mandara's semantic view primitives and tones.

## Goals
1. **Pure-Rust offline conversion:** Support both **Umm al-Qura** (bit-packed KACST/van Gent table for 1356–1500 AH, default) and **Tabular Islamic (Kuwaiti / Civil)** (30-year arithmetic cycle, also used as automatic fallback outside 1356–1500 AH).
2. **Configurable sighting adjustment:** `hijri_offset_days` integer slider from `-2` to `+2` (default `0`).
3. **Timezone safety without TZ database:** `host::now_unix_ms()` returns UTC epoch ms only. Include `utc_offset_hours` integer slider (`-12..=14`, default `0`) so "today" stays accurate near local midnight.
4. **Two-way interactive converter:** Gregorian → Hijri (`YYYY-MM-DD` input) and Hijri → Gregorian (`year` input + month selector/steppers + day steppers, clamped to 29/30 days for the selected month/year), with live output, a one-click **Today** reset, and **Copy** actions for Hijri and Gregorian formatted dates (plus ISO string).
5. **9 annual Islamic events countdown:** Sorted chronologically from nearest upcoming event, highlighting the next event:
   - Core (always shown): Ramadan (`1 Ramadan`), Laylat al-Qadr (`27 Ramadan`), Eid al-Fitr (`1 Shawwal`), Day of Arafah (`9 Dhu al-Hijjah`), Eid al-Adha (`10 Dhu al-Hijjah`), Islamic New Year (`1 Muharram`).
   - Optional (controlled by `show_optional_events`, default `true`): Ashura (`10 Muharram`), Mawlid al-Nabi (`12 Rabi' al-Awwal`), Isra' and Mi'raj (`27 Rajab`).
6. **Surfaces:** Bar Pill (`hijri_date` | `next_event_countdown` | `both`), Interactive Panel (`380 × 620`), compact Sidebar card, and Desktop Widget (`[[widgets]] id = "today"`, honoring `context.numerals`, `context.calendar`, `context.language`).
7. **Full bilingual RTL/LTR support:** `language = "auto" | "ar" | "en"` (default `"auto"`), `numeral_style = "latin" | "eastern_arabic"` (default `"latin"`), with `locales/ar.toml` for Studio metadata (`plugin.toml` settings/widget labels) and Rust-side `tr(key, lang)` so explicit `language = "en"` works cleanly even when the Mandara shell runs in Arabic (`catalogs.rs` translates view nodes matching `locales/ar.toml` keys).

## Non-Goals & Anti-Goals
- No network access (`net:*`, `net.images`), no filesystem permissions (`files.*`), no shell commands (`commands`), no background polling faster than `refresh_ms() = 60_000`, and no `sparkles` icon (reserved for AI in Mandara).
- No third-party date/JSON crates; pure `std` + `wit-bindgen` only to keep `plugin.wasm` tiny.
- No panics (`unwrap`, `expect`, unchecked indexing) on runtime paths.

## Permissions & Capabilities
- `permissions = ["clipboard.write"]` — requested solely for the Copy Date buttons via `broker::submit("clipboard.write", "text", {"text": ...})`. Copying works only after the user grants it in Studio; if ungranted, the plugin displays a localized hint in the panel footer.
- Zero network or filesystem permissions.

## Approaches Considered
1. **Tabular Islamic only:** Smallest code (~30 lines) but drifts ±1 day from Saudi Arabia's official Umm al-Qura calendar on several months each year.
2. **Umm al-Qura bit-packed lookup table (1356–1500 AH, 290 bytes) + Tabular Kuwaiti/Civil fallback & setting (chosen):** Matches official Umm al-Qura dates across modern years (1937–2077 CE) with only 290 bytes of static data, falls back cleanly outside that range, and lets users switch to `tabular_civil` in settings.
3. **External crate (`hijri_date` / `icu_calendar`):** Adds significant `.wasm` binary bloat for a single calendar conversion; rejected in favor of pure Rust.

## Settings Schema (`plugin.toml`)
1. `language`: `choice` — `"auto" | "ar" | "en"` (default `"auto"`)
2. `hijri_offset_days`: `number` slider — `-2..=2`, step `1`, unit `" d"` (default `0`)
3. `bar_display_mode`: `choice` — `"hijri_date" | "next_event_countdown" | "both"` (default `"hijri_date"`)
4. `numeral_style`: `choice` — `"latin" | "eastern_arabic"` (default `"latin"`)
5. `show_optional_events`: `bool` (default `true`)
6. `calculation_method`: `choice` — `"umm_al_qura" | "tabular_civil"` (default `"umm_al_qura"`)
7. `utc_offset_hours`: `number` slider — `-12..=14`, step `1`, unit `" h"` (default `0`)

## Left to the Builder
- Exact visual polish constants on Mandara's 4 px rhythm (matching `moon-phase` conventions).
- Exact `Copy` button placement (Header Card dual-copy + Converter result copy button).
- Optional icon/cover assets (omitted unless designed cleanly as PNGs; not required by `plugin.toml` or `vet.rs`).
