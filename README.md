<div align="center">

<img src="icon.png" width="112" alt="Hijri & Gregorian Calendar icon">

# Hijri & Gregorian Calendar

**An offline Hijri ↔ Gregorian converter and Islamic events countdown for [Mandara Shell](https://github.com/theHamdiz/mandara).**
Arabic (RTL) and English (LTR) · zero network · zero filesystem · ~160 KiB of WebAssembly.

[![CI](https://github.com/kenjaku-dev/mandara-hijri-calendar/actions/workflows/ci.yml/badge.svg)](https://github.com/kenjaku-dev/mandara-hijri-calendar/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
![Rust 2024](https://img.shields.io/badge/rust-edition%202024-orange.svg)
![Target wasm32-wasip2](https://img.shields.io/badge/target-wasm32--wasip2-654ff0.svg)
![Mandara plugin API 0.2.0](https://img.shields.io/badge/mandara%20plugin-0.2.0-7063b5.svg)

[العربية](README.ar.md) · [Design spec](docs/superpowers/specs/2026-12-18-hijri-calendar-design.md) · [Implementation plan](docs/superpowers/plans/2026-12-18-hijri-calendar-plugin.md)

<img src="cover.png" alt="Hijri & Gregorian Calendar cover" width="860">

</div>

---

## Highlights

- **Fully offline and deterministic.** All conversion math is pure Rust; the plugin asks for no network and no filesystem access.
- **Two calendars, one continuous timeline.**
  - **Umm al-Qura** (default) for 1356–1500 AH (1937-03-14 → 2077-11-16), from a 290-byte bit-packed table.
  - **Tabular Islamic (civil)** selectable in settings, and used as a seamless continuation outside the Umm al-Qura range, so every date from 622 CE to 2200 CE round-trips.
- **Moon-sighting adjustment** from −2 to +2 days, applied consistently to the header, bar pill, converter and every event countdown.
- **Two-way converter** with live results, a *Reset to Today* button, and *Copy* actions.
- **Nine annual Islamic events**, sorted from the nearest, with the next one highlighted.
- **Native, themed UI.** Only Mandara's semantic tones are used, so it follows every Look and Material You palette in light and dark.
- **First-class Arabic.** Right-to-left layout, correct Arabic plural grammar for day counts, and optional Eastern Arabic digits (٠١٢٣٤٥٦٧٨٩).

## Surfaces

| Surface | What you get |
|---|---|
| **Bar pill** | Today's short Hijri date, the next-event countdown, or both (`bar_display_mode`). |
| **Panel** (380 × 700) | Dual-date header with copy buttons · Gregorian→Hijri / Hijri→Gregorian converter · highlighted next-event card · scrollable list of the remaining events. |
| **Sidebar card** | Compact dual date plus the nearest event. |
| **Desktop widget** (`today`) | Minimal card that honors the widget's own `calendar`, `numerals` and `language` choices. |

## Events

| Event | Hijri date | |
|---|---|---|
| Ramadan | 1 Ramadan | core |
| Laylat al-Qadr | 27 Ramadan *(estimated)* | core |
| Eid al-Fitr | 1 Shawwal | core |
| Day of Arafah | 9 Dhu al-Hijjah | core |
| Eid al-Adha | 10 Dhu al-Hijjah | core |
| Islamic New Year | 1 Muharram | core |
| Ashura | 10 Muharram | optional |
| Mawlid al-Nabi | 12 Rabi' al-Awwal | optional |
| Isra' and Mi'raj | 27 Rajab | optional |

Optional events can be hidden with `show_optional_events`. Each row shows the next Hijri date, the estimated Gregorian date, and a badge such as `In 42 days` / `بعد ٤٢ يوماً` (or `Today` / `اليوم`).

## Install

### From a release (recommended)

1. Download `hijri-calendar.mandara.tar.gz` from the [latest release](https://github.com/kenjaku-dev/mandara-hijri-calendar/releases/latest).
2. Unpack it into Mandara's plugin folder and enable it:

```bash
mkdir -p ~/.local/share/mandara/plugins
tar -xzf hijri-calendar.mandara.tar.gz -C ~/.local/share/mandara/plugins
mandara msg plugins enable hijri-calendar
mandara msg panel open hijri-calendar
```

Mandara hot-reloads the folder; no restart is needed. You can also add the bar item from **Studio → Plugins → Hijri & Gregorian Calendar**.

### Allow copying (optional)

The only permission requested is **`clipboard.write`**, used by the *Copy* buttons. Grant it in **Studio → Plugins → Hijri & Gregorian Calendar → Permissions**. Without it the panel shows a short hint instead of failing.

## Settings

| Key | Type | Default | Values |
|---|---|---|---|
| `language` | choice | `auto` | `auto` (follow shell), `ar`, `en` |
| `hijri_offset_days` | slider | `0` | `-2` … `+2` |
| `bar_display_mode` | choice | `hijri_date` | `hijri_date`, `next_event_countdown`, `both` |
| `numeral_style` | choice | `latin` | `latin`, `eastern_arabic` |
| `show_optional_events` | switch | `true` | Ashura, Mawlid, Isra' and Mi'raj |
| `calculation_method` | choice | `umm_al_qura` | `umm_al_qura`, `tabular_civil` |
| `utc_offset_hours` | slider | `0` | `-12` … `+14` |

> **Sighting offset sign.** `+1` moves the displayed Hijri date *forward* one day (for example, to follow an earlier local announcement); `-1` moves it back. Event dates move with it, and `G → H → G` round-trips for every offset.
>
> **Why a UTC offset?** Mandara's sandbox exposes only UTC epoch milliseconds and no time-zone database. Set `utc_offset_hours` to your local offset so "today" changes at your local midnight.

## Accuracy notes

- **Umm al-Qura** is Saudi Arabia's official civil calendar. It is *calculated* in advance and can differ by a day from local moon-sighting announcements for Ramadan and the Eids; that is what `hijri_offset_days` is for.
- **Laylat al-Qadr** is shown on 27 Ramadan as a convention, not a determination.
- Outside 1356–1500 AH the plugin continues with the tabular civil arithmetic. The converter says so when a result falls in that range.
- Valid input ranges: Gregorian years 622–2200, Hijri years 1–1630.

## Build from source

Mandara third-party plugins are WebAssembly **components** built for `wasm32-wasip2` against the `mandara:plugin@0.2.0` WIT contract in [`wit/plugin.wit`](wit/plugin.wit).

```bash
rustup target add wasm32-wasip2

cargo test --lib                                                   # native, pure-Rust unit tests
cargo clippy --release --target wasm32-wasip2 -- -D warnings       # strict lint
cargo build --release --target wasm32-wasip2                       # target/wasm32-wasip2/release/hijri_calendar.wasm
```

Install a development build (Mandara reloads it live):

```bash
D=~/.local/share/mandara/plugins-dev/hijri-calendar
mkdir -p "$D"
cp plugin.toml icon.png cover.png "$D"/ && cp -r locales "$D"/
cp target/wasm32-wasip2/release/hijri_calendar.wasm "$D"/plugin.wasm
```

Package and vet a release bundle:

```bash
mkdir -p dist/hijri-calendar
cp plugin.toml icon.png cover.png dist/hijri-calendar/ && cp -r locales dist/hijri-calendar/
cp target/wasm32-wasip2/release/hijri_calendar.wasm dist/hijri-calendar/plugin.wasm
tar -czf dist/hijri-calendar.mandara.tar.gz -C dist hijri-calendar

mandara msg plugins vet ./dist/hijri-calendar     # → {"ok": true}
```

Pushing a `v*` tag runs the [release workflow](.github/workflows/release.yml), which builds, tests, packages `hijri-calendar.mandara.tar.gz` and attaches it, with a checksum, to a GitHub release.

## Project layout

```text
.
├── plugin.toml            Mandara manifest: permissions, 7 settings, panel size, desktop widget
├── wit/plugin.wit         mandara:plugin@0.2.0 contract (copied from Mandara)
├── locales/ar.toml        Arabic labels for Studio (settings, widget catalog)
├── src/
│   ├── calendar.rs        Gregorian/Hijri math, Umm al-Qura table, tabular seam, offsets, digits
│   ├── events.rs          Nine events, next-occurrence resolution, wrap-around, sorting
│   ├── i18n.rs            Language/numeral resolution, Arabic plurals, setting parsers, string table
│   ├── tree.rs            Panic-free view-tree builder (wasm only)
│   └── lib.rs             Converter navigation helpers + Mandara lifecycle, surfaces, events (wasm)
├── icon.svg / icon.png    256 × 256 plugin icon (Mandara Twilight style)
├── cover.png              1600 × 900 store cover
└── .github/workflows/     CI and release automation
```

### Engineering notes

- **No panics on runtime paths.** No `unwrap`, `expect` or unchecked indexing outside tests; all inputs (dates, years, offsets, JSON settings) are validated and clamped.
- **Pure core, thin shell.** `calendar`, `events`, `i18n` and the converter helpers have no host dependency, so `cargo test --lib` runs natively. Only `lib.rs`'s plugin module and `tree.rs` are `wasm32`-only.
- **Cheap renders.** Events are recomputed only when the day, offset, method or optional-events setting changes; the plugin refreshes once a minute.
- **View text is localized in Rust.** `locales/ar.toml` holds only Studio metadata, and a test guarantees none of its keys equals a view string, so forcing `language = "en"` on an Arabic shell is never re-translated by the host.
- **Tested edge cases:** every single day from 623 CE to 2200 CE round-trips Gregorian → Hijri → Gregorian with no gaps or repeats (both methods, offsets −2/0/+2), Umm al-Qura table boundaries (1355→1356, 1500→1501), 29- vs 30-day months, leap years, pre-Hijri dates, and Arabic plural rules for 0–112 and beyond.

## Contributing

Issues and pull requests are welcome. Before opening a PR please run:

```bash
cargo fmt --check && cargo test --lib && cargo clippy --release --target wasm32-wasip2 -- -D warnings
```

Corrections to Arabic wording are especially appreciated.

## License

Released under the **GNU General Public License v3.0 or later** (see [LICENSE](LICENSE)), matching Mandara Shell and its example plugins. Third-party data and attributions, including the Unicode-licensed Umm al-Qura month-length table, are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
