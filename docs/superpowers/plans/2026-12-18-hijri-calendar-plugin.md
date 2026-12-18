# Hijri & Gregorian Calendar Mandara Plugin Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a complete, tested, 100% offline Mandara Shell WebAssembly component plugin (`hijri-calendar`) at `/home/achraf/projects/moon-phase/` with two-way Hijri ↔ Gregorian conversion, a sorted 9-event Islamic countdown, Arabic (RTL) and English (LTR) localization, clipboard copy via Mandara's broker, and native bar/panel/sidebar/desktop views.

**Architecture:** The entire plugin crate lives directly in `/home/achraf/projects/moon-phase/` targeting `wasm32-wasip2` against `mandara:plugin@0.2.0` (`wit/plugin.wit`). Pure calculation and localization modules (`calendar.rs`, `events.rs`, `i18n.rs`) have zero `wit-bindgen` dependencies so `cargo test --lib` runs natively on `x86_64-unknown-linux-gnu`; `tree.rs` and `lib.rs` (gated under `#[cfg(target_arch = "wasm32")]` for `wit_bindgen::generate!` and `export!`) wire up Mandara's lifecycle, views, events, settings, and `clipboard.write` broker calls.

**Tech Stack:** Rust (`edition = "2024"`, `rustc 1.99.0`), `wit-bindgen = { version = "0.63", default-features = false, features = ["macros", "realloc", "std"] }`, target `wasm32-wasip2`, Mandara WIT `mandara:plugin@0.2.0` (API level 1), zero other crate dependencies.

**Spec:** [2026-12-18-hijri-calendar-design.md](../specs/2026-12-18-hijri-calendar-design.md)

## Global Constraints

- Project root: `/home/achraf/projects/moon-phase/` (NOT nested under `plugins/hijri-calendar/`).
- Crate & manifest id: `id = "hijri-calendar"`, `name = "Hijri & Gregorian Calendar"`, `entry = "plugin.wasm"`, `zone = "right"`, `Cargo.toml` package `name = "hijri-calendar"`, `crate-type = ["cdylib"]`, release profile `opt-level = "s"`, `lto = true`, `strip = true`.
- Compilation target: `wasm32-wasip2` WebAssembly **component** (layer bytes `[1, 0]`, checked by Mandara's `vet.rs`); do NOT target `wasm32-unknown-unknown`.
- Dependencies: `wit-bindgen = "0.63"` only (`default-features = false, features = ["macros", "realloc", "std"]`). No regex, serde, chrono, or ICU crates.
- Permissions: `permissions = ["clipboard.write"]` only — zero network (`net:*`, `net.images`), zero filesystem (`files.*`), zero `commands`.
- Time & budget: `refresh_ms()` returns `60_000`; every call must complete well within Mandara's 100 ms budget (1 s for `init`); `view` stays well below 2048 nodes / 256 KiB text / 32 choice options.
- Runtime safety: zero `unwrap()`, `expect()`, `panic!()`, or unchecked indexing on any runtime path (test modules may use them).
- Icons: use only verified Mandara bundled icon names from `crates/mandara-ui/src/icons.rs`: `"calendar"`, `"moon"`, `"copy"`, `"check"`, `"refresh"`, `"clock"`, `"chevron-left"`, `"chevron-right"`, `"sun"`, `"sunset"`, `"bookmark"`. Never use `"sparkles"` (reserved for AI).
- RTL & localization: Arabic (`ar`) mirrors naturally inside Mandara's rows and uses proper Arabic grammar for day counts (`اليوم`, `غداً`, `بعد يومين`, `بعد X أيام` for 3–10, `بعد X يوماً` for 11+). Never put hidden directional/zero-width characters in rendered text or manifest titles.
- Manifest & `locales/ar.toml` separation: `locales/ar.toml` holds `plugin.toml` setting labels, help strings, choice labels, and widget metadata (translated by Studio). Avoid using bare view-output words (`"Today"`, `"Ramadan"`, etc.) as keys in `locales/ar.toml` so `language = "en"` is never re-translated to Arabic by Mandara's `PluginCatalogs::translate_view` when the shell locale is `ar`.
- All negotiated features must exist in Mandara `mandara:plugin@0.2.0`: `["ui.layout", "ui.input", "ui.choice", "broker"]` (only list features actually used).

## Review Focus

1. **Hijri month length clamp during H→G navigation:** User picks 30 Ramadan or 30 Dhu al-Hijjah, then steps the month to a 29-day month (or switches year/method/offset where that month has 29 days) → day must clamp to 29 instead of returning an invalid date or failing silently.
2. **Sighting offset shifting today past an event boundary:** User sets `hijri_offset_days = +1` or `-1` on the eve or day of Ramadan/Eid/New Year → "Today" display, Bar Pill, and event countdowns must all agree using the offset-adjusted effective Hijri date, and the event occurring today must report `days_until == 0` (`"Today"` / `"اليوم"`), not `354`.
3. **Out-of-range dates & Umm al-Qura boundary:** User types `"2026-02-29"` (non-leap year), `"1800-01-01"`, `"2099-01-01"` (past Umm al-Qura 1500 AH), `"abc"`, or Hijri year `1355` / `1501` / `0` / `-5` → invalid inputs show a concise localized validation message with zero panics; valid dates outside 1356–1500 AH seamlessly fall back to `tabular_civil` and indicate fallback behavior or round-trip cleanly.
4. **Arabic grammar & Eastern Arabic numerals across all surfaces:** Counts `0`, `1`, `2`, `3..=10`, `11..=99`, `100`, `101`, `102`, `103..=110`, `111..=354` → Arabic pluralization (`اليوم` / `غداً` / `بعد يومين` / `بعد ٥ أيام` / `بعد ٤٢ يوماً` / `بعد ١٠٥ أيام`) and numeral conversion (`latin` vs `eastern_arabic`) must apply consistently to header dates, converter outputs, bar pill, countdown badges, and desktop widgets.
5. **Clipboard permission ungranted or shell language mismatch:** User clicks Copy before granting `clipboard.write` in Studio → footer displays a clear localized hint (`Allow clipboard write in Studio → Plugins`) instead of hanging or panicking; user overrides `language = "en"` while shell is `"ar"` (or vice versa) → view labels render in the overridden language without `locales/ar.toml` re-translating them.

---

## File Structure

Every file lives directly inside `/home/achraf/projects/moon-phase/`:

```text
/home/achraf/projects/moon-phase/
├── Cargo.toml                  # cdylib crate, wit-bindgen 0.63 minimal features, size-opt release profile
├── Cargo.lock                  # generated by cargo build
├── plugin.toml                 # Mandara manifest, permissions = ["clipboard.write"], 7 settings, widget, panel size, [i18n.ar]
├── wit/
│   └── plugin.wit              # exact copy of Mandara's crates/mandara-plugins/wit/plugin.wit (mandara:plugin@0.2.0)
├── locales/
│   └── ar.toml                 # Arabic catalog for plugin.toml setting labels, help, choice labels, widget metadata
├── src/
│   ├── calendar.rs             # Pure Rust: GregorianDate, HijriDate, CalcMethod, Umm al-Qura table (1356–1500 AH), Tabular Civil, offset, parsing, month/weekday names, numeral formatting
│   ├── events.rs               # Pure Rust: IslamicEvent enum (9 events, core/optional), EventOccurrence, next-occurrence resolution, countdown sorting, wrap-around across Hijri year boundary
│   ├── i18n.rs                 # Pure Rust: Lang (En/Ar), NumStyle (Latin/EasternArabic), BarMode, resolve_lang, tr(), fill(), format_days_until(), json_string(), parse_setting_* helpers
│   ├── tree.rs                 # wasm32-only: compact view-arena builder matching Mandara's moon-phase pattern
│   └── lib.rs                  # wasm32-only: wit_bindgen bindings, Guest impl, State, Bar/Panel/Sidebar/Desktop views, event/reply handlers
├── README.md                   # Build, test, install, vet, packaging (<id>.mandara.tar.gz), and preview notes
└── docs/superpowers/
    ├── specs/2026-12-18-hijri-calendar-design.md
    └── plans/2026-12-18-hijri-calendar-plugin.md
```

---

### Task 1: Project Scaffold, Toolchain, WIT Contract & Manifest

**Files:**
- Create: `/home/achraf/projects/moon-phase/Cargo.toml`
- Create: `/home/achraf/projects/moon-phase/wit/plugin.wit`
- Create: `/home/achraf/projects/moon-phase/plugin.toml`
- Create: `/home/achraf/projects/moon-phase/locales/ar.toml`
- Create: `/home/achraf/projects/moon-phase/src/lib.rs` (minimal compiling stub)

**Interfaces:**
- Produces: Valid `plugin.toml` with keys `language`, `hijri_offset_days`, `bar_display_mode`, `numeral_style`, `show_optional_events`, `calculation_method`, `utc_offset_hours`; widget outlet `"today"`; panel size `380 × 620`; `permissions = ["clipboard.write"]`; valid `wit/plugin.wit` (`mandara:plugin@0.2.0`).

- [ ] **Step 1: Initialize git repo (if absent) and install `wasm32-wasip2` target**

Run:
```bash
cd /home/achraf/projects/moon-phase && git init -b main && rustup target add wasm32-wasip2
```
Expected: git repo initialized and `wasm32-wasip2` installed (verify with `rustup target list --installed` containing `wasm32-wasip2`).

- [ ] **Step 2: Copy Mandara's `plugin.wit` into `wit/plugin.wit`**

Fetch `https://raw.githubusercontent.com/theHamdiz/mandara/main/crates/mandara-plugins/wit/plugin.wit` into `/home/achraf/projects/moon-phase/wit/plugin.wit` and confirm line 8 is `package mandara:plugin@0.2.0;`.

- [ ] **Step 3: Write `Cargo.toml`**

Match Mandara's `moon-phase` configuration exactly:
- `[package]`: `name = "hijri-calendar"`, `version = "0.1.0"`, `edition = "2024"`, `description = "Offline Hijri & Gregorian date converter and Islamic events countdown for Mandara"`, `license = "MIT"`
- `[lib]`: `crate-type = ["cdylib", "rlib"]` (`rlib` enables fast `cargo test --lib` without cdylib-only quirks)
- `[dependencies]`: `wit-bindgen = { version = "0.63", default-features = false, features = ["macros", "realloc", "std"] }`
- `[profile.release]`: `opt-level = "s"`, `lto = true`, `strip = true`

- [ ] **Step 4: Write `plugin.toml` and `locales/ar.toml`**

In `plugin.toml`:
- Top-level fields first (before any `[table]` or `[[array]]`):
  - `id = "hijri-calendar"`
  - `name = "Hijri & Gregorian Calendar"`
  - `description = "Offline Hijri and Gregorian date converter with Islamic event countdowns"`
  - `author = "hijri-calendar contributors"`
  - `version = "0.1.0"`
  - `zone = "right"`
  - `entry = "plugin.wasm"`
  - `permissions = ["clipboard.write"]`
- `[i18n.ar]`: Arabic `name` (`"التقويم الهجري والميلادي"`) and `description` (`"تحويل التاريخ بين الهجري والميلادي بدون إنترنت مع عدّاد للمناسبات الإسلامية"`).
- `[panel]`: `width = 380`, `height = 620`.
- `[[widgets]]`: `id = "today"`, `name = "Dual Date & Next Event"`, `description = "Today's Hijri and Gregorian date with the nearest Islamic event countdown"`, `icon = "calendar"`, `width = 280`, `height = 170`.
- `[[settings]]` (in order, matching spec defaults and Mandara's parser):
  1. `key = "language"`, `type = "choice"`, `default = "auto"`, `choices = [{ value = "auto", label = "Follow shell language" }, { value = "ar", label = "Arabic (RTL)" }, { value = "en", label = "English (LTR)" }]`
  2. `key = "hijri_offset_days"`, `type = "number"`, `default = 0`, `min = -2`, `max = 2`, `step = 1`, `unit = " d"`
  3. `key = "bar_display_mode"`, `type = "choice"`, `default = "hijri_date"`, `choices = [{ value = "hijri_date", label = "Current Hijri date" }, { value = "next_event_countdown", label = "Upcoming event countdown" }, { value = "both", label = "Date and event countdown" }]`
  4. `key = "numeral_style"`, `type = "choice"`, `default = "latin"`, `choices = [{ value = "latin", label = "Western numerals (0-9)" }, { value = "eastern_arabic", label = "Eastern Arabic numerals (٠-٩)" }]`
  5. `key = "show_optional_events"`, `type = "bool"`, `default = true`
  6. `key = "calculation_method"`, `type = "choice"`, `default = "umm_al_qura"`, `choices = [{ value = "umm_al_qura", label = "Umm al-Qura calendar" }, { value = "tabular_civil", label = "Tabular Islamic (civil)" }]`
  7. `key = "utc_offset_hours"`, `type = "number"`, `default = 0`, `min = -12`, `max = 14`, `step = 1`, `unit = " h"`
- In `locales/ar.toml`: translate every setting `label`, `help`, choice `label`, and widget `name` and `description`. Ensure zero bare view-label keys (like `"Today"`, `"Ramadan"`, `"Reset"`, `"Copy"`, etc.) appear in `locales/ar.toml`.

- [ ] **Step 5: Verify `plugin.toml` and `locales/ar.toml` TOML syntax and stub build**

Create a minimal `src/lib.rs` exporting `Plugin` under `#[cfg(target_arch = "wasm32")]`.
Run:
```bash
python3 -c "import tomllib; tomllib.load(open('plugin.toml','rb')); tomllib.load(open('locales/ar.toml','rb')); print('TOML OK')" && cargo check --target wasm32-wasip2
```
Expected: `TOML OK` and `cargo check` exits 0 with no errors.

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml Cargo.lock plugin.toml wit/plugin.wit locales/ar.toml src/lib.rs docs/superpowers/
git commit -m "chore: scaffold hijri-calendar Mandara WASM plugin"
```

---

### Task 2: Pure-Rust Calendar Engine (`src/calendar.rs`)

**Files:**
- Create: `/home/achraf/projects/moon-phase/src/calendar.rs`
- Modify: `/home/achraf/projects/moon-phase/src/lib.rs` (add `pub mod calendar;`)

**Interfaces:**
- Consumes: nothing (`std` only).
- Produces:
  - `pub const DAY_MS: i64 = 86_400_000;`
  - `pub const UMM_AL_QURA_START_YEAR: i64 = 1356;`
  - `pub const UMM_AL_QURA_END_YEAR: i64 = 1500;`
  - `pub const GREGORIAN_YEAR_RANGE: std::ops::RangeInclusive<i64> = 622..=2200;`
  - `pub const HIJRI_YEAR_RANGE: std::ops::RangeInclusive<i64> = 1..=1600;`
  - `#[derive(Copy, Clone, Debug, PartialEq, Eq)] pub enum CalcMethod { UmmAlQura, TabularCivil }`
  - `impl CalcMethod { pub fn from_setting(json: Option<&str>) -> Self }`
  - `#[derive(Copy, Clone, Debug, PartialEq, Eq)] pub struct GregorianDate { pub days: i64, pub year: i64, pub month: u32, pub day: u32 }`
  - `impl GregorianDate`:
    - `pub fn from_unix_ms(ms: u64, utc_offset_hours: i32) -> Self` (clamps `utc_offset_hours` to `-12..=14`, uses `div_euclid` for safe negative-safe day flooring)
    - `pub fn from_days(days: i64) -> Self` (Howard Hinnant `civil_from_days`)
    - `pub fn try_new(year: i64, month: u32, day: u32) -> Option<Self>` (validates `GREGORIAN_YEAR_RANGE`, month `1..=12`, leap-aware day count)
    - `pub fn parse_iso(text: &str) -> Option<Self>` (strict `YYYY-MM-DD`, trims spaces, accepts Eastern Arabic digits `٠-٩` too, rejects trailing junk)
    - `pub fn weekday_mon0(&self) -> usize` (`0 = Mon .. 6 = Sun`, `(days + 3).rem_euclid(7)`)
    - `pub fn is_leap_year(year: i64) -> bool`
    - `pub fn days_in_month(year: i64, month: u32) -> u32`
    - `pub fn iso(&self) -> String` (`YYYY-MM-DD` Latin digits)
    - `pub fn weekday_name(&self, arabic: bool) -> &'static str`
    - `pub fn month_name(&self, arabic: bool) -> &'static str`
    - `pub fn month_short(&self, arabic: bool) -> &'static str`
  - `#[derive(Copy, Clone, Debug, PartialEq, Eq)] pub struct HijriDate { pub year: i64, pub month: u32, pub day: u32 }`
  - `impl HijriDate`:
    - `pub fn try_new(year: i64, month: u32, day: u32, method: CalcMethod) -> Option<Self>`
    - `pub fn from_gregorian(g: GregorianDate, method: CalcMethod, offset_days: i32) -> Self` (adds `offset_days.clamp(-2, 2)` to `g.days` before converting — wait: check sign carefully! When local moon sighting is announced 1 day earlier, users enter `+1` so 18 Feb shows `2 Ramadan` instead of `1 Ramadan`, i.e., `effective_days = g.days + i64::from(offset_days.clamp(-2, 2))`! Document this sign convention explicitly in code and README.)
    - `pub fn to_gregorian(self, method: CalcMethod, offset_days: i32) -> Option<GregorianDate>` (inverse of `from_gregorian`: converts `self` to raw Unix day `d`, then returns `GregorianDate::from_days(d - i64::from(offset_days.clamp(-2, 2)))` so `G → H → G` round-trips identically for every offset!)
    - `pub fn days_in_month(year: i64, month: u32, method: CalcMethod) -> u32` (`29` or `30`; uses `UMMALQURA_MONTH_MASKS` for `1356..=1500` when `method == UmmAlQura`, otherwise `tabular_days_in_month`)
    - `pub fn is_tabular_leap_year(year: i64) -> bool` (30-year cycle: `(11 * year + 14).rem_euclid(30) < 11`, equivalent to leap years `[2, 5, 7, 10, 13, 16, 18, 21, 24, 26, 29]` — verify in unit test!)
    - `pub fn used_fallback(year: i64, method: CalcMethod) -> bool` (`method == CalcMethod::UmmAlQura && !(UMM_AL_QURA_START_YEAR..=UMM_AL_QURA_END_YEAR).contains(&year)`)
    - `pub fn month_name(&self, arabic: bool) -> &'static str` (Arabic: `محرم`, `صفر`, `ربيع الأول`, `ربيع الآخر`, `جمادى الأولى`, `جمادى الآخرة`, `رجب`, `شعبان`, `رمضان`, `شوال`, `ذو القعدة`, `ذو الحجة`; English: `Muharram`, `Safar`, `Rabi' al-Awwal`, `Rabi' al-Thani`, `Jumada al-Ula`, `Jumada al-Akhirah`, `Rajab`, `Sha'ban`, `Ramadan`, `Shawwal`, `Dhu al-Qi'dah`, `Dhu al-Hijjah`)
    - `pub fn format_short(&self, arabic: bool, eastern: bool) -> String` (e.g., `9 Rajab` or `9 رجب` / `٩ رجب`)
    - `pub fn format_full(&self, arabic: bool, eastern: bool) -> String` (e.g., `9 Rajab 1448 AH` or `9 رجب 1448 هـ`)
    - `pub fn iso(&self) -> String` (`YYYY-MM-DD` zero-padded Latin digits)
  - `pub fn parse_digits(s: &str) -> String` (converts Eastern Arabic `٠-٩` to ASCII `0-9` for input parsing)
  - `pub fn format_digits(s: &str, eastern: bool) -> String` (converts ASCII `0-9` to Eastern Arabic `٠-٩` when `eastern`)
  - **Table source:** `const UMMALQURA_MONTH_MASKS: [u16; 145]` (bit `month - 1`: `1` = 30 days, `0` = 29 days) anchored at `const UMMALQURA_EPOCH_DAYS: i64 = -12_081` (verify exact `GregorianDate::try_new(1937, 3, 14).days` in test; note `1937-03-14` is `-11981`? Wait: compute in test via `days_from_civil(1937, 3, 14)` — never hardcode a guessed integer; derive or assert `GregorianDate::from_days(UMMALQURA_EPOCH_DAYS) == (1937, 3, 14)`!). Extract the 145 `u16` year bitmasks directly from R.H. van Gent's published `UMMALQURA_DAT` / CLDR `islamic-umalqura` table (with source attribution comment) and verify all reference dates below!

- [ ] **Step 1: Obtain and cross-check the canonical Umm al-Qura 1356–1500 AH month-length data**

Fetch R.H. van Gent's `UMMALQURA_DAT` (e.g. from Unicode CLDR / ICU / established open-source port with matching MIT/Apache/Unicode attribution) in scratch, convert each year `1356..=1500` into a 12-bit `u16` mask, and confirm the anchor `1 Muharram 1356 AH = 1937-03-14` and all 8 verified dates below match exactly.

- [ ] **Step 2: Write the failing unit tests in `src/calendar.rs` (`#[cfg(test)] mod tests`)**

Test assertions (exact values):
```rust
#[test]
fn known_umm_al_qura_pairs() {
    let pairs = [
        ((1937, 3, 14), (1356, 1, 1)),   // table start
        ((1979, 11, 21), (1400, 1, 1)),  // Islamic New Year 1400 (Wed)
        ((2026, 2, 18), (1447, 9, 1)),   // 1 Ramadan 1447 (Wed)
        ((2026, 3, 20), (1447, 10, 1)),  // Eid al-Fitr 1447 (Fri)
        ((2026, 5, 27), (1447, 12, 10)), // Eid al-Adha 1447 (Wed)
        ((2026, 6, 16), (1448, 1, 1)),   // Islamic New Year 1448 (Tue)
        ((2026, 12, 18), (1448, 7, 9)),  // 9 Rajab 1448 (Fri)
        ((2027, 2, 8), (1448, 9, 1)),    // 1 Ramadan 1448 (Mon)
    ];
    for ((gy, gm, gd), (hy, hm, hd)) in pairs {
        let g = GregorianDate::try_new(gy, gm, gd).unwrap();
        let h = HijriDate::from_gregorian(g, CalcMethod::UmmAlQura, 0);
        assert_eq!((h.year, h.month, h.day), (hy, hm, hd), "G->H {gy}-{gm}-{gd}");
        assert_eq!(h.to_gregorian(CalcMethod::UmmAlQura, 0), Some(g), "H->G {hy}-{hm}-{hd}");
    }
}

#[test]
fn tabular_leap_cycle_and_round_trip() {
    let expected_leaps = [2, 5, 7, 10, 13, 16, 18, 21, 24, 26, 29];
    let actual: Vec<i64> = (1..=30).filter(|&y| HijriDate::is_tabular_leap_year(y)).collect();
    assert_eq!(actual, expected_leaps);
    assert_eq!(HijriDate::days_in_month(1445, 12, CalcMethod::TabularCivil), 30); // 1445 mod 30 == 5 (leap)
    assert_eq!(HijriDate::days_in_month(1446, 12, CalcMethod::TabularCivil), 29);
    // Epoch: 1 Muharram 1 AH == proleptic Gregorian 622-07-19
    let epoch = GregorianDate::try_new(622, 7, 19).unwrap();
    assert_eq!(HijriDate::from_gregorian(epoch, CalcMethod::TabularCivil, 0), HijriDate { year: 1, month: 1, day: 1 });
    assert_eq!(HijriDate { year: 1, month: 1, day: 1 }.to_gregorian(CalcMethod::TabularCivil, 0), Some(epoch));
}

#[test]
fn round_trip_full_range_both_methods_and_offsets() {
    let start = GregorianDate::try_new(1937, 3, 14).unwrap().days;
    let end = GregorianDate::try_new(2077, 11, 16).unwrap().days;
    for method in [CalcMethod::UmmAlQura, CalcMethod::TabularCivil] {
        for offset in -2..=2 {
            for d in (start..=end).step_by(7) {
                let g = GregorianDate::from_days(d);
                let h = HijriDate::from_gregorian(g, method, offset);
                assert_eq!(h.to_gregorian(method, offset), Some(g), "{method:?} off={offset} {g:?}");
            }
        }
    }
}

#[test]
fn offset_shifts_date_and_clamps() {
    let g = GregorianDate::try_new(2026, 2, 18).unwrap(); // 1 Ramadan 1447
    assert_eq!(HijriDate::from_gregorian(g, CalcMethod::UmmAlQura, 1).day, 2);
    assert_eq!(HijriDate::from_gregorian(g, CalcMethod::UmmAlQura, -1), HijriDate { year: 1447, month: 8, day: 29 }); // verify 29/30 Sha'ban 1447 from table
    assert_eq!(HijriDate::from_gregorian(g, CalcMethod::UmmAlQura, 99), HijriDate::from_gregorian(g, CalcMethod::UmmAlQura, 2));
}

#[test]
fn gregorian_leap_years_parsing_and_fallback() {
    assert!(GregorianDate::is_leap_year(2024));
    assert!(!GregorianDate::is_leap_year(1900));
    assert!(GregorianDate::is_leap_year(2000));
    assert!(GregorianDate::parse_iso("2024-02-29").is_some());
    assert!(GregorianDate::parse_iso("2026-02-29").is_none());
    assert!(GregorianDate::parse_iso("٢٠٢٦-١٢-١٨").is_some());
    assert!(GregorianDate::parse_iso("1800-01-01").is_some());
    assert!(GregorianDate::parse_iso("2026-13-01").is_none());
    assert!(GregorianDate::parse_iso("2026-01-01x").is_none());
    assert!(GregorianDate::parse_iso("").is_none());
    assert!(HijriDate::try_new(0, 1, 1, CalcMethod::UmmAlQura).is_none());
    assert!(HijriDate::try_new(1448, 13, 1, CalcMethod::UmmAlQura).is_none());
    assert!(HijriDate::try_new(1448, 1, 31, CalcMethod::UmmAlQura).is_none());
    // Out-of-table fallback (2099-01-01 > 1500 AH) round-trips cleanly via TabularCivil
    let far = GregorianDate::try_new(2099, 1, 1).unwrap();
    let h_far = HijriDate::from_gregorian(far, CalcMethod::UmmAlQura, 0);
    assert!(HijriDate::used_fallback(h_far.year, CalcMethod::UmmAlQura));
    assert_eq!(h_far.to_gregorian(CalcMethod::UmmAlQura, 0), Some(far));
    // Utc offset crosses midnight correctly
    let late_utc = 1_797_634_800_000_u64; // 2026-12-18 23:00:00Z
    assert_eq!(GregorianDate::from_unix_ms(late_utc, 0).iso(), "2026-12-18");
    assert_eq!(GregorianDate::from_unix_ms(late_utc, 3).iso(), "2026-12-19");
    assert_eq!(GregorianDate::from_unix_ms(late_utc, -12).iso(), "2026-12-18");
}
```
Note: In `offset_shifts_date_and_clamps`, assert `month == 8 && year == 1447 && day == HijriDate::days_in_month(1447, 8, CalcMethod::UmmAlQura)` (and check the actual length from the official table — Sha'ban 1447 in Umm al-Qura is 29 days, making 17 Feb 2026 = 29 Sha'ban 1447; verify during Step 1!). Also double-check `1_797_634_800_000` Unix ms equals `2026-12-18T23:00:00Z` programmatically in the test via `GregorianDate::try_new(2026, 12, 18).unwrap().days * DAY_MS + 23 * 3_600_000`.

- [ ] **Step 3: Run tests to verify failure**

Run: `cargo test --lib calendar`
Expected: FAIL (module/types not implemented yet).

- [ ] **Step 4: Implement `src/calendar.rs`**

Implement all types and methods specified in Interfaces above, using:
- Howard Hinnant's `civil_from_days` / `days_from_civil` for Gregorian math (identical approach to Mandara's `moon-phase`).
- Standard Fliegel-Van Flandern / Kuwaiti 30-year cycle (`TABULAR_EPOCH_DAYS` = `GregorianDate::try_new(622, 7, 19)` = `-492_148`, verify via test!) for `TabularCivil` (`is_tabular_leap_year(y) = (11 * y + 14).rem_euclid(30) < 11`).
- Precomputed `UMMALQURA_EPOCH_DAYS` + `UMMALQURA_MONTH_MASKS: [u16; 145]` (with a tiny cumulative year-start helper or loop over at most 145 `u16`s using `count_ones()` — takes < 1 µs!). Outside `1356..=1500`, seam cleanly to `TabularCivil` at exact table boundary day so `from_gregorian` and `to_gregorian` stay monotonic and bijective across boundaries: for `d < table_start` use `tabular_from_days` if year `< 1356`, for `d >= table_end` offset from `table_end` using tabular lengths starting at `1501-01-01` (Wait: verify in test that `1501-01-01` round-trips identically with `1500-12-29/30` — zero duplicate or skipped days!). Even simpler and strictly bijective: in `from_gregorian`/`to_gregorian`, if `d` is inside `[table_start, table_end)`, use the table; otherwise use `TabularCivil` anchored directly (wait — could there be a ±1-day overlap right at `1356-01-01` or `1501-01-01`? Check! Anchoring `< 1356` backward from `table_start` and `>= 1501` forward from `table_end` using `tabular_year_days` / `tabular_days_in_month` guarantees 100% continuity and bijection across the ENTIRE `622..=2200` range with zero duplicated or skipped dates!). Test `1355-12-29/30 → 1356-01-01` and `1500-12-29/30 → 1501-01-01` explicitly!

- [ ] **Step 5: Run tests to verify pass**

Run: `cargo test --lib calendar`
Expected: PASS (all assertions green).

- [ ] **Step 6: Commit**

```bash
git add src/calendar.rs src/lib.rs
git commit -m "feat: add pure-Rust Umm al-Qura and Tabular Hijri calendar engine"
```

---

### Task 3: Islamic Events Countdown Engine (`src/events.rs`)

**Files:**
- Create: `/home/achraf/projects/moon-phase/src/events.rs`
- Modify: `/home/achraf/projects/moon-phase/src/lib.rs` (add `pub mod events;`)

**Interfaces:**
- Consumes: `crate::calendar::{CalcMethod, GregorianDate, HijriDate}`
- Produces:
  - `#[derive(Copy, Clone, Debug, PartialEq, Eq)] pub enum IslamicEvent` with 9 variants:
    - `IslamicNewYear` (`1 Muharram`, core, icon `"calendar"`)
    - `Ashura` (`10 Muharram`, optional, icon `"bookmark"`)
    - `Mawlid` (`12 Rabi' al-Awwal`, optional, icon `"sun"`)
    - `IsraMiraj` (`27 Rajab`, optional, icon `"moon"`)
    - `Ramadan` (`1 Ramadan`, core, icon `"moon"`)
    - `LaylatAlQadr` (`27 Ramadan`, core, icon `"sunset"`)
    - `EidAlFitr` (`1 Shawwal`, core, icon `"sun"`)
    - `DayOfArafah` (`9 Dhu al-Hijjah`, core, icon `"sun"`)
    - `EidAlAdha` (`10 Dhu al-Hijjah`, core, icon `"calendar"`)
  - `impl IslamicEvent`:
    - `pub const ALL: [IslamicEvent; 9]`
    - `pub const fn hijri_month_day(self) -> (u32, u32)`
    - `pub const fn is_optional(self) -> bool` (`Ashura`, `Mawlid`, `IsraMiraj`)
    - `pub const fn name(self, arabic: bool) -> &'static str`:
      - `Ramadan`: `"Ramadan"` / `"رمضان"`
      - `LaylatAlQadr`: `"Laylat al-Qadr"` / `"ليلة القدر"`
      - `EidAlFitr`: `"Eid al-Fitr"` / `"عيد الفطر"`
      - `DayOfArafah`: `"Day of Arafah"` / `"يوم عرفة"`
      - `EidAlAdha`: `"Eid al-Adha"` / `"عيد الأضحى"`
      - `IslamicNewYear`: `"Islamic New Year"` / `"رأس السنة الهجرية"`
      - `Ashura`: `"Ashura"` / `"يوم عاشوراء"`
      - `Mawlid`: `"Mawlid al-Nabi"` / `"المولد النبوي"`
      - `IsraMiraj`: `"Isra' and Mi'raj"` / `"الإسراء والمعراج"`
    - `pub const fn icon(self) -> &'static str`
  - `#[derive(Copy, Clone, Debug, PartialEq, Eq)] pub struct EventOccurrence { pub event: IslamicEvent, pub hijri: HijriDate, pub gregorian: GregorianDate, pub days_until: i64 }`
  - `pub fn upcoming_events(today: GregorianDate, method: CalcMethod, offset_days: i32, include_optional: bool) -> Vec<EventOccurrence>`
    - Computes effective `today_h = HijriDate::from_gregorian(today, method, offset_days)`.
    - For each event (filtering out `is_optional()` when `!include_optional`), finds occurrence in `today_h.year` clamped to valid day of month; if `occ_g.days < today.days`, advances to `today_h.year + 1`.
    - Sets `days_until = occ_g.days - today.days` (guaranteed `>= 0`).
    - Sorts ascending by `(days_until, event.hijri_month_day())`.

- [ ] **Step 1: Write the failing unit tests in `src/events.rs`**

Tests:
1. `all_9_events_present_and_optional_filter_works`: `include_optional = true` returns 9 events; `false` returns 6 core events (no `Ashura`, `Mawlid`, `IsraMiraj`).
2. `events_sorted_chronologically_and_next_is_isra_on_2026_12_18`: On `2026-12-18` (`9 Rajab 1448`), `upcoming_events(..., true)` starts with `IsraMiraj` (`27 Rajab 1448`, `days_until == 18`), then `Ramadan` (`1 Ramadan 1448`, `2027-02-08`, `days_until == 52`), then `LaylatAlQadr`, `EidAlFitr`, `DayOfArafah`, `EidAlAdha`, `IslamicNewYear` (`1 Muharram 1449`), `Ashura` (`10 Muharram 1449`), `Mawlid` (`12 Rabi' al-Awwal 1449`). Every `days_until` is non-decreasing and `>= 0`.
3. `event_on_today_reports_zero_days_until`: On `2026-02-18` (`1 Ramadan 1447`), `Ramadan` is first with `days_until == 0`.
4. `offset_shifts_event_boundary_to_today`: On `2026-02-17` with `offset_days = +1`, `Ramadan` is first with `days_until == 0`; on `2026-02-18` with `offset_days = -1`, `Ramadan` is second or `days_until == 1`.
5. `wraps_across_hijri_year_boundary`: On `2026-06-15` (last day of Dhu al-Hijjah 1447), `IslamicNewYear` (`1 Muharram 1448`, `2026-06-16`) has `days_until == 1` and `EidAlAdha` (`10 Dhu al-Hijjah 1448`) points to year `1448`.

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test --lib events`
Expected: FAIL (module not implemented yet).

- [ ] **Step 3: Implement `src/events.rs`**

Implement the enum, constants, names, icons, `upcoming_events` using only `crate::calendar`. Zero `unwrap()`. If `to_gregorian` unexpectedly returned `None` (cannot happen for valid years in range), skip that entry defensively instead of panicking.

- [ ] **Step 4: Run tests to verify pass**

Run: `cargo test --lib events`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/events.rs src/lib.rs
git commit -m "feat: add Islamic events countdown and chronological sorting"
```

---

### Task 4: Localization, Settings Parsers, Formatting & JSON Helpers (`src/i18n.rs`)

**Files:**
- Create: `/home/achraf/projects/moon-phase/src/i18n.rs`
- Modify: `/home/achraf/projects/moon-phase/src/lib.rs` (add `pub mod i18n;`)

**Interfaces:**
- Consumes: `crate::calendar::{format_digits, CalcMethod}`
- Produces:
  - `#[derive(Copy, Clone, Debug, PartialEq, Eq)] pub enum Lang { En, Ar }`
  - `#[derive(Copy, Clone, Debug, PartialEq, Eq)] pub enum BarMode { HijriDate, NextEventCountdown, Both }`
  - `#[derive(Copy, Clone, Debug, PartialEq, Eq)] pub enum NumStyle { Latin, EasternArabic }`
  - `#[derive(Copy, Clone, Debug, PartialEq, Eq)] pub struct Settings { pub lang: Lang, pub hijri_offset_days: i32, pub bar_mode: BarMode, pub num_style: NumStyle, pub show_optional_events: bool, pub calc_method: CalcMethod, pub utc_offset_hours: i32 }`
  - `pub fn resolve_lang(setting_json: Option<&str>, shell_locale: &str, widget_lang: &str) -> Lang`:
    - Explicit widget `language` (`"ar"` / `"en"`) wins on desktop widgets; else explicit plugin setting (`"\"ar\""` / `"\"en\""`); else `shell_locale == "ar"`.
  - `pub fn parse_bar_mode(json: Option<&str>) -> BarMode` (defaults to `HijriDate`).
  - `pub fn parse_num_style(json: Option<&str>) -> NumStyle` (defaults to `Latin`).
  - `pub fn parse_bool_default(json: Option<&str>, default: bool) -> bool` (`"false"` → `false`, `"true"` → `true`, else `default`).
  - `pub fn parse_clamped_int(json: Option<&str>, min: i32, max: i32, default: i32) -> i32` (handles `"0"`, `"-2"`, `"2.0"`, `"-1.0"`, clamps to `min..=max`, handles invalid JSON gracefully).
  - `pub fn resolve_eastern(style: NumStyle, widget_numerals: &str, lang: Lang) -> bool`:
    - On desktop widget: `"eastern-arabic"` → `true`, `"western"` → `false`, `"auto"` → `lang == Lang::Ar`, empty → `style == NumStyle::EasternArabic`.
  - `pub fn format_days_until(days: i64, lang: Lang, eastern: bool) -> String`:
    - English: `0` → `"Today"`, `1` → `"Tomorrow"`, `n` → `"In {n} days"`.
    - Arabic: `0` → `"اليوم"`, `1` → `"غداً"`, `2` → `"بعد يومين"`, `n % 100 in 3..=10` → `"بعد {n} أيام"`, `n % 100 in 11..=99` → `"بعد {n} يوماً"`, else (`100`, `101`, `102`, `200`, …) → `"بعد {n} يوم"`. Digits formatted via `format_digits`.
  - `pub fn format_bar_pill(hijri_short: &str, next_name: &str, days: i64, mode: BarMode, lang: Lang, eastern: bool) -> String`
  - `pub fn tr(key: &str, lang: Lang) -> &'static str` (static match table for all ~35 UI labels — zero allocations, zero `locales/ar.toml` shadowing bugs).
  - `pub fn json_string(s: &str) -> String` (escapes `"`, `\`, control chars `< 0x20` for safe `clipboard.write` payloads).

- [ ] **Step 1: Write the failing unit tests in `src/i18n.rs`**

Tests:
1. `resolve_lang_precedence`: widget `"en"` overrides plugin `"\"ar\""` and shell `"ar"`; plugin `"\"en\""` overrides shell `"ar"`; plugin `"\"auto\""` follows shell `"ar"` → `Lang::Ar`, shell `"fr"` → `Lang::En`.
2. `arabic_days_until_plural_rules`:
   - `0` → `"اليوم"`
   - `1` → `"غداً"`
   - `2` → `"بعد يومين"`
   - `3`, `5`, `10` → `"بعد 3 أيام"`, `"بعد 5 أيام"`, `"بعد 10 أيام"` (and with `eastern = true`: `"بعد ٥ أيام"`)
   - `11`, `42`, `99` → `"بعد 11 يوماً"`, `"بعد 42 يوماً"`, `"بعد 99 يوماً"` (and with `eastern = true`: `"بعد ٤٢ يوماً"`)
   - `100`, `105`, `112` → `"بعد 100 يوم"`, `"بعد 105 أيام"`, `"بعد 112 يوماً"`
3. `english_days_until_and_bar_modes`: `0` → `"Today"`, `1` → `"Tomorrow"`, `42` → `"In 42 days"`; `HijriDate`, `NextEventCountdown`, `Both` format cleanly with `" · "`.
4. `settings_parsers_handle_floats_and_garbage`: `parse_clamped_int(Some("2.0"), -2, 2, 0) == 2`, `parse_clamped_int(Some("-5"), -2, 2, 0) == -2`, `parse_clamped_int(Some("bad"), -2, 2, 0) == 0`, `parse_bool_default(Some("false"), true) == false`, `parse_bool_default(None, true) == true`.
5. `json_string_escapes_quotes_and_controls`: `"a\"b\\c\nd"` → `"\"a\\\"b\\\\c\\u000ad\""`.
6. `desktop_numeral_override`: `"eastern-arabic"` forces true even with `Latin`; `"western"` forces false even with `EasternArabic`; `"auto"` follows `lang == Lang::Ar`; `""` uses plugin `NumStyle`.
7. `no_locale_key_shadows_english_view_strings`: Parse `locales/ar.toml` (in test via `include_str!("../locales/ar.toml")`) and assert none of its quoted keys equals any output of `tr(key, Lang::En)` or any English Islamic event/month/weekday name or `"Today"` / `"Tomorrow"`.

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test --lib i18n`
Expected: FAIL.

- [ ] **Step 3: Implement `src/i18n.rs`**

Pure `std`, zero `wit_bindgen` calls, zero `unwrap()`.

- [ ] **Step 4: Run tests to verify pass**

Run: `cargo test --lib i18n`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/i18n.rs src/lib.rs
git commit -m "feat: add RTL-aware localization, pluralization, and setting parsers"
```

---

### Task 5: View Builder & Full Mandara Plugin UI (`src/tree.rs` & `src/lib.rs`)

**Files:**
- Create: `/home/achraf/projects/moon-phase/src/tree.rs`
- Modify: `/home/achraf/projects/moon-phase/src/lib.rs`

**Interfaces:**
- Consumes: `calendar::{CalcMethod, GregorianDate, HijriDate, format_digits, parse_digits}`, `events::{EventOccurrence, upcoming_events}`, `i18n::{BarMode, Lang, NumStyle, Settings, format_bar_pill, format_days_until, json_string, parse_bar_mode, parse_bool_default, parse_clamped_int, parse_num_style, resolve_eastern, resolve_lang, tr}`.
- Produces: Complete `mandara:plugin@0.2.0` `Guest` component implementing:
  - `negotiate` → `["ui.layout", "ui.input", "ui.choice", "broker"]`
  - `init` → `Ok(())`
  - `refresh_ms` → `60_000`
  - `render(theme, context)`:
    - `Surface::Bar` → Bar Pill: `calendar` icon (`15 px`, `Tone::Accent`) + `format_bar_pill(...)` (`tabular` friendly short text).
    - `Surface::Panel` → Full interactive panel (`380 × 620`, 4 px rhythm constants: `SECTION_GAP = 16.0`, `CARD_GAP = 12.0`, `ROW_GAP = 8.0`, `TIGHT_GAP = 4.0`, `HERO_PX = 22.0`, `TITLE_PX = 16.0`, `BODY_PX = 13.0`, `CAPTION_PX = 11.0`, `ICON_PX = 15.0`):
      1. **Header Card (`group`):** Today's weekday caption (muted, bold), hero Hijri date (`HERO_PX`, bold, e.g., `9 Rajab 1448 AH`), Gregorian subtitle (`Friday, 18 December 2026` / `الجمعة، 18 ديسمبر 2026`), small sighting-offset badge when `hijri_offset_days != 0` (e.g., `+1 d` / `-1 يوم`), quick copy buttons row (`Copy Hijri`, `Copy Gregorian` — icon `"copy"`, `action = "copy-hijri"` / `"copy-gregorian"`).
      2. **Interactive Converter (`group`):**
         - Segmented `choice` (`id = "conv-mode"`, `action = "conv-mode"`, options `g2h` / `h2g`) + `"Today"` reset button (`id = "reset-today"`, `action = "reset-today"`, icon `"refresh"`, `disabled` when converter already holds today).
         - When **`g2h` (Gregorian → Hijri):** `input` (`id = "greg-input"`, `action = "greg-input"`, placeholder `"YYYY-MM-DD"`) updating live on `Value::Text` **and** `Value::Submit`. Shows converted Hijri date (weekday, full date, fallback note if outside 1356–1500 AH) + `"Copy"` button (`action = "copy-converted"`), or muted validation hint for invalid date.
         - When **`h2g` (Hijri → Gregorian):** `input` for Hijri year (`id = "hijri-year"`, `action = "hijri-year"`, live on `Text`/`Submit`), compact month row with `chevron-left` (`action = "h-month-prev"`), month name + number, `chevron-right` (`action = "h-month-next"`), compact day row with `chevron-left` (`action = "h-day-prev"`), day number, `chevron-right` (`action = "h-day-next"`) — stepping wraps month `1..=12` (adjusting year) and clamps day to `HijriDate::days_in_month(year, month, method)`! Shows converted Gregorian date (`YYYY-MM-DD`, weekday, month name) + `"Copy"` button (`action = "copy-converted"`).
      3. **Upcoming Events Section:**
         - Highlighted **Next Event Card (`card`)**: event icon (`Tone::Accent`), event name (`TITLE_PX`, bold), Hijri + Gregorian date caption (muted), prominent countdown badge (`Tone::Accent`, bold, tabular, e.g., `"In 18 days"` / `"بعد 18 يوماً"` / `"Today"` / `"اليوم"`).
         - Compact **Remaining Events (`group`)**: rows with icon (`15 px`, `Tone::Muted`), event name, spacer, muted short Gregorian/Hijri date, and right-aligned countdown badge (`Tone::Normal` / `Tone::Muted`).
      4. **Footer status line:** quiet caption showing clipboard copy result (`"Copied"` / `"تم النسخ"`, or `"Allow clipboard write in Studio → Plugins"` if broker denies `clipboard.write`).
    - `Surface::Sidebar` → Compact summary card: today's Hijri date (`TITLE_PX`, bold), Gregorian date (muted), divider, nearest event row with countdown badge.
    - `Surface::Desktop if context.outlet == "today"` → Minimalist desktop widget honoring `context.calendar` (`"gregorian"`, `"hijri"`, `"both"`, `"none"`), `context.numerals`, and `context.language`: dual date (or single/hidden for `"none"`) + nearest event countdown line.
    - `_` → `None`.
  - `on_event(event)`:
    - Updates `State` cleanly on `conv-mode`, `greg-input` (`Text`/`Submit`), `hijri-year` (`Text`/`Submit`), `h-month-prev`/`next`, `h-day-prev`/`next`, `reset-today`, `copy-hijri`, `copy-gregorian`, `copy-converted`, and `Value::Replies` (matches pending `clipboard_req: Option<u64>`, sets localized status string, clears `clipboard_req`).
    - Note on `State` caching: cache today's `GregorianDate`, `Settings`, `Vec<EventOccurrence>` keyed by `(today_days, offset, method, include_optional)` inside `thread_local! RefCell<State>` so `render()` does zero sorting or table lookups unless the day or a setting changes!
    - Note on `clipboard.write` payload: `format!("{{\"text\": {}}}", json_string(&text))`, capability `"clipboard.write"`, operation `"text"`.
    - Note on `Copy` text format: Arabic mode copies formatted Arabic string; English mode copies formatted English string (and converter Gregorian copy copies ISO `YYYY-MM-DD · <weekday>, <day> <month> <year>` or concise formatted string). Keep copy strings deterministic and free of invisible bidi characters.
    - Note on RTL chevron direction: when `lang == Lang::Ar`, keep logical `"chevron-right"` for decrement/previous (start in RTL) or `"chevron-left"` for increment/next (end in RTL) — verify visually against Mandara's row mirroring; even clearer, use `"chevron-left"` / `"chevron-right"` with `hint` tooltips (`"Previous month"` / `"Next month"`) so Mandara mirrors order while icons stay intuitive. Actually, `-` / `+` text buttons or `chevron-down` / `chevron-up` are **100% direction-agnostic in both LTR and RTL**! Use `"chevron-down"` (decrement) and `"chevron-up"` (increment) with `hint` `"Previous"` / `"Next"` so RTL mirroring never flips arrow meaning!
  - `launcher_query` → `Vec::new()`
  - `on_call` → `Err("no operations".into())`

- [ ] **Step 1: Write `src/tree.rs`**

Compact arena builder matching Mandara's `moon-phase/src/tree.rs`, gated with `#[cfg(target_arch = "wasm32")]`. Include safe helpers `add`, `node`, `text`, `icon`, `button`, `tone`, `bold`, `grow`, `align`, `children`, `row`, `column`, `group`, `card`, `view` — zero `unwrap()` (use `if let Some(n) = self.nodes.get_mut(...)` or safe wrapper). Wait: `node()` returning `Option<&mut ui::Node>` or safe setters keeps zero unchecked indexing even inside `tree.rs`!

- [ ] **Step 2: Implement `src/lib.rs`**

Keep `pub mod calendar; pub mod events; pub mod i18n;` unconditional so `cargo test --lib` runs all pure-Rust tests natively. Put `#[cfg(target_arch = "wasm32")] mod tree;`, `wit_bindgen::generate!({ world: "plugin", path: "wit" });`, `State`, views, event handlers, `impl Guest for Plugin`, and `export!(Plugin);` cleanly under `#[cfg(target_arch = "wasm32")]`.

- [ ] **Step 3: Check formatting, native tests, WASM release build, and Clippy**

Run:
```bash
cargo fmt --check
cargo test --lib
cargo build --release --target wasm32-wasip2
cargo clippy --release --target wasm32-wasip2 -- -D warnings
```
Expected:
- `cargo fmt --check`: exit 0
- `cargo test --lib`: all unit tests in `calendar`, `events`, and `i18n` pass
- `cargo build --release --target wasm32-wasip2`: exit 0, produces `target/wasm32-wasip2/release/hijri_calendar.wasm`
- `cargo clippy --release --target wasm32-wasip2 -- -D warnings`: exit 0, zero warnings

- [ ] **Step 4: Commit**

```bash
git add src/tree.rs src/lib.rs
git commit -m "feat: implement Mandara UI surfaces, converter, and clipboard copy"
```

---

### Task 6: Binary Verification, Packaging & Documentation (`README.md`)

**Files:**
- Create: `/home/achraf/projects/moon-phase/README.md`
- Output (untracked build artifact): `dist/hijri-calendar/` and `dist/hijri-calendar.mandara.tar.gz` (add `target/` and `dist/` to `.gitignore`).

**Interfaces:**
- Consumes: built `target/wasm32-wasip2/release/hijri_calendar.wasm`, `plugin.toml`, `locales/ar.toml`.
- Produces: verified WebAssembly component bundle matching Mandara's release layout (`hijri-calendar/{plugin.toml,plugin.wasm,locales/ar.toml}`) and concise `README.md`.

- [ ] **Step 1: Verify `.wasm` binary header, size, and imports**

Run a small check confirming:
1. First 8 bytes of `target/wasm32-wasip2/release/hijri_calendar.wasm` equal `\x00asm\x01\x00\x00\x00` (wait: specifically bytes `0..4 == b"\0asm"` and bytes `6..8 == [1, 0]`, Mandara's `COMPONENT_LAYER` check in `vet.rs`).
2. File size reported (target well under 300 KiB stripped).
3. If `mandara` CLI is installed locally, run `mandara msg plugins vet ./dist/hijri-calendar` and verify `{"ok":true}`; if `mandara` is not installed in this environment, document that explicitly and verify with `wasm-tools` if available or report skipped cleanly.

- [ ] **Step 2: Create `.gitignore` and assemble `dist/hijri-calendar.mandara.tar.gz`**

```bash
mkdir -p dist/hijri-calendar
cp plugin.toml dist/hijri-calendar/
cp target/wasm32-wasip2/release/hijri_calendar.wasm dist/hijri-calendar/plugin.wasm
cp -r locales dist/hijri-calendar/
tar -czf dist/hijri-calendar.mandara.tar.gz -C dist hijri-calendar
```
Verify archive contents with `tar -tzf dist/hijri-calendar.mandara.tar.gz` (must contain `hijri-calendar/plugin.toml`, `hijri-calendar/plugin.wasm`, `hijri-calendar/locales/ar.toml`, and no `src/`/`target/`/`docs/`).

- [ ] **Step 3: Write `README.md`**

Include:
- Overview & features (offline Umm al-Qura + Tabular Civil, offset `-2..=+2`, 9 events, RTL/LTR, bar/panel/sidebar/desktop widget).
- Exact permissions table (`clipboard.write` only; no network, no filesystem).
- Settings table (all 7 keys, types, ranges, defaults).
- Note on `hijri_offset_days` sign convention (`+1` shifts forward 1 Hijri day, `-1` shifts back 1 day) and `utc_offset_hours` (because Mandara exposes UTC epoch ms only).
- Build, test, install into `~/.local/share/mandara/plugins-dev/hijri-calendar/`, vet (`mandara msg plugins vet`), and release archive instructions.
- Preview notes describing the Bar Pill, Panel (Header / Converter / Upcoming Events), Sidebar card, and Desktop widget in both LTR English and RTL Arabic.

- [ ] **Step 4: Run final full verification & commit**

Run:
```bash
cargo fmt --check && cargo test --lib && cargo clippy --release --target wasm32-wasip2 -- -D warnings && git status
```
Commit:
```bash
git add .gitignore README.md
git commit -m "docs: add README, packaging layout, and gitignore"
```

---

## Self-Review Check

- **Spec coverage:**
  - Offline Umm al-Qura + Tabular Civil (`CalcMethod`) → Task 2.
  - Sighting offset `-2..=+2` → Task 1 (`plugin.toml`), Task 2 (`calendar.rs`), Task 3 (`events.rs`), Task 4 (`i18n.rs`).
  - `utc_offset_hours` `-12..=14` → Task 1, Task 2 (`from_unix_ms`), Task 5.
  - Two-way converter (`G→H` & `H→G`) + Today reset + Copy actions → Task 5.
  - All 9 Islamic events, core vs optional toggle, sorted chronologically, next highlighted → Task 3, Task 5.
  - Surfaces: Bar Pill (all 3 modes), Panel, Sidebar card, Desktop Widget → Task 5.
  - All 7 settings + `locales/ar.toml` + Arabic RTL pluralization + `language` override safe against `PluginCatalogs::translate_view` → Task 1, Task 4, Task 5.
  - Component target `wasm32-wasip2`, `wit-bindgen = "0.63"`, `clipboard.write` only, zero panics, no `sparkles`, `README.md`, `.mandara.tar.gz` packaging → Tasks 1, 5, 6.
- **Type consistency:** `CalcMethod`, `GregorianDate`, `HijriDate`, `IslamicEvent`, `EventOccurrence`, `Lang`, `BarMode`, `NumStyle`, `Settings` match identically across Tasks 2, 3, 4, and 5.
- **Review Focus coverage:** All 5 edge cases (month-length clamp, offset across event boundary, out-of-range fallback & invalid input, Arabic pluralization & Eastern numerals, ungranted clipboard & shell/plugin language override) have explicit tests or implementation invariants assigned to owning tasks.
