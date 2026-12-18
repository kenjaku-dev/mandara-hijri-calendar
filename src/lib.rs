//! Hijri & Gregorian Calendar plugin for Mandara Shell.
//!
//! Pure calculation and localization modules (`calendar`, `events`, `i18n`,
//! `converter`) remain host-independent so `cargo test --lib` runs natively
//! without a WebAssembly runtime.

pub mod calendar;
pub mod events;
pub mod i18n;

#[cfg(target_arch = "wasm32")]
mod tree;

/// Pure converter navigation helpers (kept outside `wasm_plugin` for native tests).
pub mod converter {
    use crate::calendar::{CalcMethod, HIJRI_YEAR_RANGE, HijriDate, parse_digits};

    /// Conversion direction in the interactive panel.
    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub enum ConvMode {
        GregorianToHijri,
        HijriToGregorian,
    }

    impl ConvMode {
        pub fn from_choice(value: &str) -> Self {
            if value == "h2g" {
                Self::HijriToGregorian
            } else {
                Self::GregorianToHijri
            }
        }

        pub const fn key(self) -> &'static str {
            match self {
                Self::GregorianToHijri => "g2h",
                Self::HijriToGregorian => "h2g",
            }
        }
    }

    /// Parses a Hijri year input string (accepts Eastern Arabic digits) within `1..=1600`.
    pub fn parse_hijri_year(input: &str) -> Option<i64> {
        let normalized = parse_digits(input.trim());
        if normalized.is_empty() || !normalized.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let year: i64 = normalized.parse().ok()?;
        HIJRI_YEAR_RANGE.contains(&year).then_some(year)
    }

    /// Re-clamps `day` to the target `method`'s month length when `year_input` is valid.
    pub fn sync_hijri_day_for_method(
        year_input: &str,
        month: u32,
        day: u32,
        method: CalcMethod,
    ) -> u32 {
        match parse_hijri_year(year_input) {
            Some(year) => clamp_hijri_day(year, month, day, method),
            None => day,
        }
    }

    /// Clamps `day` to the valid length (`29` or `30`) of `(year, month)` under `method`.
    pub fn clamp_hijri_day(year: i64, month: u32, day: u32, method: CalcMethod) -> u32 {
        let max_day = HijriDate::days_in_month(year, month, method).max(1);
        day.clamp(1, max_day)
    }

    /// Steps `(year, month, day)` by `delta` months (`-1` or `+1`), staying within
    /// `HIJRI_YEAR_RANGE` and clamping `day` to the target month's length.
    pub fn step_hijri_month(
        year: i64,
        month: u32,
        day: u32,
        delta: i32,
        method: CalcMethod,
    ) -> (i64, u32, u32) {
        let zero_based =
            year.saturating_mul(12) + i64::from(month.clamp(1, 12)) - 1 + i64::from(delta);
        let min_idx = *HIJRI_YEAR_RANGE.start() * 12;
        let max_idx = *HIJRI_YEAR_RANGE.end() * 12 + 11;
        let clamped_idx = zero_based.clamp(min_idx, max_idx);
        let new_year = clamped_idx.div_euclid(12);
        let new_month = (clamped_idx.rem_euclid(12) + 1) as u32;
        let new_day = clamp_hijri_day(new_year, new_month, day, method);
        (new_year, new_month, new_day)
    }

    /// Steps `day` by `delta` (`-1` or `+1`), wrapping cleanly within `1..=max_day`.
    pub fn step_hijri_day(year: i64, month: u32, day: u32, delta: i32, method: CalcMethod) -> u32 {
        let max_day = HijriDate::days_in_month(year, month, method).max(1) as i32;
        let current = clamp_hijri_day(year, month, day, method) as i32;
        let wrapped = (current - 1 + delta).rem_euclid(max_day) + 1;
        wrapped as u32
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn month_step_clamps_30_day_to_29_day_month() {
            // Ramadan 1447 has 30 days in Umm al-Qura; check Sha'ban 1447 has 29 days.
            assert_eq!(HijriDate::days_in_month(1447, 8, CalcMethod::UmmAlQura), 29);
            assert_eq!(
                step_hijri_month(1447, 9, 30, -1, CalcMethod::UmmAlQura),
                (1447, 8, 29)
            );
            // Stepping backward past 1 Muharram 1 AH clamps at year 1 month 1.
            assert_eq!(
                step_hijri_month(1, 1, 15, -1, CalcMethod::TabularCivil),
                (1, 1, 15)
            );
            // Stepping forward past 12/1630 clamps at 1630-12.
            assert_eq!(
                step_hijri_month(1630, 12, 10, 1, CalcMethod::TabularCivil),
                (1630, 12, 10)
            );
            // Stepping across year boundary works cleanly.
            assert_eq!(
                step_hijri_month(1447, 12, 29, 1, CalcMethod::UmmAlQura),
                (1448, 1, 29)
            );
        }

        #[test]
        fn day_step_wraps_and_year_parser_handles_eastern_digits() {
            assert_eq!(step_hijri_day(1447, 8, 29, 1, CalcMethod::UmmAlQura), 1);
            assert_eq!(step_hijri_day(1447, 8, 1, -1, CalcMethod::UmmAlQura), 29);
            assert_eq!(parse_hijri_year("١٤٤٨"), Some(1448));
            assert_eq!(parse_hijri_year("0"), None);
            assert_eq!(parse_hijri_year("1631"), None);
            assert_eq!(parse_hijri_year("-5"), None);
            assert_eq!(parse_hijri_year("14a8"), None);
        }

        #[test]
        fn method_switch_reclamps_day_before_stepping() {
            // 1448 Muharram has 30 days in TabularCivil, 29 days in UmmAlQura.
            assert_eq!(
                HijriDate::days_in_month(1448, 1, CalcMethod::TabularCivil),
                30
            );
            assert_eq!(HijriDate::days_in_month(1448, 1, CalcMethod::UmmAlQura), 29);
            let clamped = sync_hijri_day_for_method("1448", 1, 30, CalcMethod::UmmAlQura);
            assert_eq!(clamped, 29);
            assert_eq!(
                step_hijri_month(1448, 1, clamped, 1, CalcMethod::UmmAlQura),
                (1448, 2, 29)
            );
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm_plugin {
    use std::cell::RefCell;

    wit_bindgen::generate!({ world: "plugin", path: "wit" });

    use mandara::plugin::broker;
    use mandara::plugin::host;
    use mandara::plugin::types::Tone;
    use mandara::plugin::ui::{self, Kind as K, Surface, Value};

    use crate::calendar::{
        CalcMethod, GregorianDate, HijriDate, MAX_HIJRI_OFFSET_DAYS, MAX_UTC_OFFSET_HOURS,
        MIN_HIJRI_OFFSET_DAYS, MIN_UTC_OFFSET_HOURS, format_digits,
    };
    use crate::converter::{
        ConvMode, clamp_hijri_day, parse_hijri_year, step_hijri_day, step_hijri_month,
        sync_hijri_day_for_method,
    };
    use crate::events::{EventOccurrence, upcoming_events};
    use crate::i18n::{
        Lang, NumStyle, Settings, format_bar_pill, format_days_until, json_string, parse_bar_mode,
        parse_bool_default, parse_clamped_int, parse_num_style, resolve_eastern, resolve_lang, tr,
    };
    use crate::tree::Tree;

    /// Features negotiated with Mandara (`mandara:plugin@0.2.0`).
    const FEATURES: &[&str] = &["ui.layout", "ui.input", "ui.choice", "ui.scroll", "broker"];

    /// Refresh once per minute so midnight rollover and offset edits appear promptly.
    const REFRESH_MS: u32 = 60_000;

    // Layout and typography constants on Mandara's 4 px rhythm.
    const SECTION_GAP: f32 = 12.0;
    const ROW_GAP: f32 = 8.0;
    const TIGHT_GAP: f32 = 4.0;
    const CARD_PAD_PX: f32 = 12.0;
    const CARD_RADIUS_PX: f32 = 12.0;
    const HERO_PX: f32 = 20.0;
    const TITLE_PX: f32 = 16.0;
    const BODY_PX: f32 = 13.0;
    const CAPTION_PX: f32 = 11.0;
    const BAR_ICON_PX: f32 = 15.0;
    const ROW_ICON_PX: f32 = 16.0;
    const EVENTS_SCROLL_H: f32 = 148.0;
    const MAX_GREG_INPUT_CHARS: usize = 32;
    const MAX_YEAR_INPUT_CHARS: usize = 8;

    type EventsCacheKey = (i64, i32, CalcMethod, bool);

    struct State {
        initialized: bool,
        conv_mode: ConvMode,
        greg_input: String,
        hijri_year_input: String,
        hijri_month: u32,
        hijri_day: u32,
        last_method: Option<CalcMethod>,
        events_key: Option<EventsCacheKey>,
        cached_events: Vec<EventOccurrence>,
        clipboard_req: Option<u64>,
        status_key: &'static str,
        status_raw: String,
    }

    impl Default for State {
        fn default() -> Self {
            Self {
                initialized: false,
                conv_mode: ConvMode::GregorianToHijri,
                greg_input: String::new(),
                hijri_year_input: String::new(),
                hijri_month: 1,
                hijri_day: 1,
                last_method: None,
                events_key: None,
                cached_events: Vec::new(),
                clipboard_req: None,
                status_key: "",
                status_raw: String::new(),
            }
        }
    }

    thread_local! {
        static STATE: RefCell<State> = RefCell::new(State::default());
    }

    fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> R {
        STATE.with(|cell| f(&mut cell.borrow_mut()))
    }

    fn read_settings(widget_lang: &str) -> Settings {
        let shell_locale = host::locale();
        let lang_setting = host::setting("language");
        let offset_setting = host::setting("hijri_offset_days");
        let bar_setting = host::setting("bar_display_mode");
        let numeral_setting = host::setting("numeral_style");
        let optional_setting = host::setting("show_optional_events");
        let method_setting = host::setting("calculation_method");
        let utc_setting = host::setting("utc_offset_hours");
        Settings {
            lang: resolve_lang(lang_setting.as_deref(), &shell_locale, widget_lang),
            hijri_offset_days: parse_clamped_int(
                offset_setting.as_deref(),
                MIN_HIJRI_OFFSET_DAYS,
                MAX_HIJRI_OFFSET_DAYS,
                0,
            ),
            bar_mode: parse_bar_mode(bar_setting.as_deref()),
            num_style: parse_num_style(numeral_setting.as_deref()),
            show_optional_events: parse_bool_default(optional_setting.as_deref(), true),
            calc_method: CalcMethod::from_setting(method_setting.as_deref()),
            utc_offset_hours: parse_clamped_int(
                utc_setting.as_deref(),
                MIN_UTC_OFFSET_HOURS,
                MAX_UTC_OFFSET_HOURS,
                0,
            ),
        }
    }

    fn today_gregorian(settings: &Settings) -> GregorianDate {
        GregorianDate::from_unix_ms(host::now_unix_ms(), settings.utc_offset_hours)
    }

    fn reset_converter_to_today(s: &mut State, today: GregorianDate, settings: &Settings) {
        let h = HijriDate::from_gregorian(today, settings.calc_method, settings.hijri_offset_days);
        s.greg_input = today.iso();
        s.hijri_year_input = h.year.to_string();
        s.hijri_month = h.month;
        s.hijri_day = h.day;
        s.last_method = Some(settings.calc_method);
        s.initialized = true;
    }

    fn sync_state_for_method(s: &mut State, method: CalcMethod) {
        if s.last_method != Some(method) {
            s.hijri_day =
                sync_hijri_day_for_method(&s.hijri_year_input, s.hijri_month, s.hijri_day, method);
            s.last_method = Some(method);
        }
    }

    fn ensure_initialized_and_cached(
        today: GregorianDate,
        settings: &Settings,
    ) -> Vec<EventOccurrence> {
        let key: EventsCacheKey = (
            today.days,
            settings.hijri_offset_days,
            settings.calc_method,
            settings.show_optional_events,
        );
        with_state(|s| {
            if !s.initialized {
                reset_converter_to_today(s, today, settings);
            } else {
                sync_state_for_method(s, settings.calc_method);
            }
            if s.events_key != Some(key) {
                s.cached_events = upcoming_events(
                    today,
                    settings.calc_method,
                    settings.hijri_offset_days,
                    settings.show_optional_events,
                );
                s.events_key = Some(key);
            }
            s.cached_events.clone()
        })
    }

    fn is_clipboard_denied(why: &str) -> bool {
        !broker::granted().iter().any(|c| c == "clipboard.write")
            || why.contains("granted")
            || why.contains("denied")
    }

    fn copy_text(text: &str) {
        let payload = format!("{{\"text\": {}}}", json_string(text));
        let request = broker::Request {
            capability: "clipboard.write".into(),
            operation: "text".into(),
            payload,
        };
        match broker::submit(&request) {
            Ok(id) => with_state(|s| {
                s.clipboard_req = Some(id);
                s.status_key = "copying";
                s.status_raw.clear();
            }),
            Err(why) => with_state(|s| {
                s.clipboard_req = None;
                if is_clipboard_denied(&why) {
                    s.status_key = "copy_denied";
                    s.status_raw.clear();
                } else {
                    s.status_key = "";
                    s.status_raw = why;
                }
            }),
        }
    }

    fn format_greg_with_weekday(g: GregorianDate, lang: Lang, eastern: bool) -> String {
        let sep = if lang.is_arabic() { "، " } else { ", " };
        format!(
            "{}{sep}{}",
            g.weekday_name(lang.is_arabic()),
            g.format_long(lang.is_arabic(), eastern)
        )
    }

    fn format_hijri_copy(
        h: HijriDate,
        g: Option<GregorianDate>,
        lang: Lang,
        eastern: bool,
    ) -> String {
        let ar = lang.is_arabic();
        let date = h.format_full(ar, eastern);
        match g {
            Some(greg) => {
                let sep = if ar { "، " } else { ", " };
                format!("{}{sep}{date}", greg.weekday_name(ar))
            }
            None => date,
        }
    }

    fn format_greg_copy(g: GregorianDate, lang: Lang, eastern: bool) -> String {
        if lang.is_arabic() {
            format_greg_with_weekday(g, lang, eastern)
        } else {
            format!(
                "{} · {}",
                g.iso(),
                format_greg_with_weekday(g, lang, eastern)
            )
        }
    }

    fn format_offset_caption(offset: i32, lang: Lang, eastern: bool) -> String {
        let sign = if offset > 0 { "+" } else { "" };
        let num = format_digits(&format!("{sign}{offset}"), eastern);
        format!(
            "{} {num} {}",
            tr("offset_label", lang),
            tr("day_unit", lang)
        )
    }

    fn is_converter_at_today(s: &State, today: GregorianDate, settings: &Settings) -> bool {
        let today_h =
            HijriDate::from_gregorian(today, settings.calc_method, settings.hijri_offset_days);
        match s.conv_mode {
            ConvMode::GregorianToHijri => GregorianDate::parse_iso(&s.greg_input) == Some(today),
            ConvMode::HijriToGregorian => {
                parse_hijri_year(&s.hijri_year_input) == Some(today_h.year)
                    && s.hijri_month == today_h.month
                    && clamp_hijri_day(
                        today_h.year,
                        s.hijri_month,
                        s.hijri_day,
                        settings.calc_method,
                    ) == today_h.day
            }
        }
    }

    fn icon_button(t: &mut Tree, id: &str, icon_name: &str, action: &str, hint: &str) -> u32 {
        let glyph = t.icon(icon_name, ROW_ICON_PX, Tone::Normal);
        let btn = t.add(K::Button, "");
        t.set(btn, |n| {
            n.id = id.into();
            n.action = action.into();
            n.hint = hint.into();
            n.style.tone = Tone::Muted;
        });
        t.children(btn, &[glyph])
    }

    fn action_button(
        t: &mut Tree,
        id: &str,
        icon_name: &str,
        label: &str,
        action: &str,
        disabled: bool,
    ) -> u32 {
        let glyph = t.icon(icon_name, BAR_ICON_PX, Tone::Muted);
        let btn = t.add(K::Button, label);
        t.set(btn, |n| {
            n.id = id.into();
            n.action = action.into();
            n.disabled = disabled;
            n.style.size = CAPTION_PX;
        });
        t.children(btn, &[glyph])
    }

    fn bar_view(today: GregorianDate, settings: &Settings, events: &[EventOccurrence]) -> ui::View {
        let ar = settings.lang.is_arabic();
        let eastern = settings.num_style == NumStyle::EasternArabic;
        let today_h =
            HijriDate::from_gregorian(today, settings.calc_method, settings.hijri_offset_days);
        let hijri_short = today_h.format_short(ar, eastern);
        let pill_text = match events.first() {
            Some(next) => format_bar_pill(
                &hijri_short,
                next.event.name(ar),
                next.days_until,
                settings.bar_mode,
                settings.lang,
                eastern,
            ),
            None => hijri_short,
        };
        let mut t = Tree::default();
        let icon = t.icon("calendar", BAR_ICON_PX, Tone::Accent);
        let label = t.text(&pill_text, 0.0);
        let root = t.row(TIGHT_GAP, &[icon, label]);
        t.view(root, "")
    }

    fn header_group(
        t: &mut Tree,
        today: GregorianDate,
        today_h: HijriDate,
        settings: &Settings,
        eastern: bool,
    ) -> u32 {
        let lang = settings.lang;
        let ar = lang.is_arabic();
        let method_label = match settings.calc_method {
            CalcMethod::UmmAlQura => tr("umm_al_qura_short", lang),
            CalcMethod::TabularCivil => tr("tabular_short", lang),
        };
        let caption_text = if settings.hijri_offset_days != 0 {
            format!(
                "{} · {} · {}",
                today.weekday_name(ar),
                method_label,
                format_offset_caption(settings.hijri_offset_days, lang, eastern)
            )
        } else {
            format!("{} · {method_label}", today.weekday_name(ar))
        };
        let caption = t.text(&caption_text, CAPTION_PX);
        t.tone(caption, Tone::Muted);
        t.bold(caption);

        let hero = t.text(&today_h.format_full(ar, eastern), HERO_PX);
        t.bold(hero);

        let sub = t.text(&today.format_long(ar, eastern), BODY_PX);
        t.tone(sub, Tone::Muted);

        let copy_h = action_button(
            t,
            "copy-hijri",
            "copy",
            tr("copy_hijri", lang),
            "copy-hijri",
            false,
        );
        let copy_g = action_button(
            t,
            "copy-gregorian",
            "copy",
            tr("copy_gregorian", lang),
            "copy-gregorian",
            false,
        );
        let spacer = t.add(K::Spacer, "");
        let actions = t.row(ROW_GAP, &[copy_h, copy_g, spacer]);
        t.grow(actions);

        let body = t.column(TIGHT_GAP, &[caption, hero, sub, actions]);
        t.group(&[body])
    }

    fn converter_group(
        t: &mut Tree,
        today: GregorianDate,
        settings: &Settings,
        eastern: bool,
    ) -> u32 {
        let lang = settings.lang;
        let ar = lang.is_arabic();
        let (mode, greg_input, year_input, h_month, h_day, at_today) = with_state(|s| {
            (
                s.conv_mode,
                s.greg_input.clone(),
                s.hijri_year_input.clone(),
                s.hijri_month,
                s.hijri_day,
                is_converter_at_today(s, today, settings),
            )
        });

        let title = t.text(tr("converter_title", lang), CAPTION_PX);
        t.tone(title, Tone::Muted);
        t.bold(title);
        let sp = t.add(K::Spacer, "");
        let reset = action_button(
            t,
            "reset-today",
            "refresh",
            tr("reset_today", lang),
            "reset-today",
            at_today,
        );
        let top_row = t.row(ROW_GAP, &[title, sp, reset]);
        t.grow(top_row);

        let choice = t.add(K::Choice, "");
        t.set(choice, |n| {
            n.id = "conv-mode".into();
            n.action = "conv-mode".into();
            n.options = vec![
                ui::OptionItem {
                    value: "g2h".into(),
                    label: tr("g2h", lang).into(),
                },
                ui::OptionItem {
                    value: "h2g".into(),
                    label: tr("h2g", lang).into(),
                },
            ];
            n.index = if mode == ConvMode::HijriToGregorian {
                1
            } else {
                0
            };
        });

        let mut rows = vec![top_row, choice];
        match mode {
            ConvMode::GregorianToHijri => {
                let input = t.add(K::Input, &greg_input);
                t.set(input, |n| {
                    n.id = "greg-input".into();
                    n.action = "greg-input".into();
                    n.hint = tr("gregorian_placeholder", lang).into();
                });
                rows.push(input);
                match GregorianDate::parse_iso(&greg_input).and_then(|g| {
                    HijriDate::try_from_gregorian(
                        g,
                        settings.calc_method,
                        settings.hijri_offset_days,
                    )
                    .map(|h| (g, h))
                }) {
                    Some((g, h)) => {
                        let res_text = t.text(&h.format_full(ar, eastern), TITLE_PX);
                        t.bold(res_text);
                        let wk = t.text(g.weekday_name(ar), CAPTION_PX);
                        t.tone(wk, Tone::Muted);
                        let col = t.column(TIGHT_GAP, &[res_text, wk]);
                        t.grow(col);
                        let copy_btn = icon_button(
                            t,
                            "copy-converted",
                            "copy",
                            "copy-converted",
                            tr("copy", lang),
                        );
                        let res_row = t.row(ROW_GAP, &[col, copy_btn]);
                        t.grow(res_row);
                        rows.push(res_row);
                        if HijriDate::used_fallback(h.year, settings.calc_method) {
                            let note_text = format_digits(tr("fallback_note", lang), eastern);
                            let note = t.text(&note_text, CAPTION_PX);
                            t.tone(note, Tone::Warning);
                            rows.push(note);
                        }
                    }
                    None => {
                        let err_text = format_digits(tr("invalid_gregorian", lang), eastern);
                        let err = t.text(&err_text, CAPTION_PX);
                        t.tone(err, Tone::Muted);
                        rows.push(err);
                    }
                }
            }
            ConvMode::HijriToGregorian => {
                let y_label = t.text(tr("year_label", lang), BODY_PX);
                let y_input = t.add(K::Input, &year_input);
                let y_hint = format_digits(tr("hijri_year_placeholder", lang), eastern);
                t.set(y_input, |n| {
                    n.id = "hijri-year".into();
                    n.action = "hijri-year".into();
                    n.hint = y_hint;
                    n.style.grow = true;
                });
                let y_row = t.row(ROW_GAP, &[y_label, y_input]);
                t.grow(y_row);
                rows.push(y_row);

                let maybe_year = parse_hijri_year(&year_input);
                let calc_year = maybe_year.unwrap_or(1448);
                let clamped_day = clamp_hijri_day(calc_year, h_month, h_day, settings.calc_method);
                let max_day = HijriDate::days_in_month(calc_year, h_month, settings.calc_method);

                let m_label = t.text(tr("month_label", lang), BODY_PX);
                let m_sp = t.add(K::Spacer, "");
                let m_prev = icon_button(
                    t,
                    "h-month-prev",
                    "chevron-down",
                    "h-month-prev",
                    tr("prev", lang),
                );
                let m_name = HijriDate {
                    year: calc_year,
                    month: h_month,
                    day: clamped_day,
                }
                .month_name(ar);
                let m_num = format_digits(&h_month.to_string(), eastern);
                let m_val = t.text(&format!("{m_num} · {m_name}"), BODY_PX);
                let m_next = icon_button(
                    t,
                    "h-month-next",
                    "chevron-up",
                    "h-month-next",
                    tr("next", lang),
                );
                let m_row = t.row(TIGHT_GAP, &[m_label, m_sp, m_prev, m_val, m_next]);
                t.grow(m_row);
                rows.push(m_row);

                let d_label = t.text(tr("day_label", lang), BODY_PX);
                let d_sp = t.add(K::Spacer, "");
                let d_prev = icon_button(
                    t,
                    "h-day-prev",
                    "chevron-down",
                    "h-day-prev",
                    tr("prev", lang),
                );
                let d_text = format!(
                    "{} / {}",
                    format_digits(&clamped_day.to_string(), eastern),
                    format_digits(&max_day.to_string(), eastern)
                );
                let d_val = t.text(&d_text, BODY_PX);
                let d_next = icon_button(
                    t,
                    "h-day-next",
                    "chevron-up",
                    "h-day-next",
                    tr("next", lang),
                );
                let d_row = t.row(TIGHT_GAP, &[d_label, d_sp, d_prev, d_val, d_next]);
                t.grow(d_row);
                rows.push(d_row);

                match maybe_year.and_then(|year| {
                    HijriDate {
                        year,
                        month: h_month,
                        day: clamped_day,
                    }
                    .to_gregorian(settings.calc_method, settings.hijri_offset_days)
                }) {
                    Some(g) => {
                        let iso = t.text(&format_digits(&g.iso(), eastern), TITLE_PX);
                        t.bold(iso);
                        let sub = t.text(&format_greg_with_weekday(g, lang, eastern), CAPTION_PX);
                        t.tone(sub, Tone::Muted);
                        let col = t.column(TIGHT_GAP, &[iso, sub]);
                        t.grow(col);
                        let copy_btn = icon_button(
                            t,
                            "copy-converted",
                            "copy",
                            "copy-converted",
                            tr("copy", lang),
                        );
                        let res_row = t.row(ROW_GAP, &[col, copy_btn]);
                        t.grow(res_row);
                        rows.push(res_row);
                        if HijriDate::used_fallback(calc_year, settings.calc_method) {
                            let note_text = format_digits(tr("fallback_note", lang), eastern);
                            let note = t.text(&note_text, CAPTION_PX);
                            t.tone(note, Tone::Warning);
                            rows.push(note);
                        }
                    }
                    None => {
                        let err_text = format_digits(tr("invalid_hijri_year", lang), eastern);
                        let err = t.text(&err_text, CAPTION_PX);
                        t.tone(err, Tone::Muted);
                        rows.push(err);
                    }
                }
            }
        }

        let body = t.column(ROW_GAP, &rows);
        t.group(&[body])
    }

    fn events_section(
        t: &mut Tree,
        events: &[EventOccurrence],
        settings: &Settings,
        eastern: bool,
    ) -> u32 {
        let lang = settings.lang;
        let ar = lang.is_arabic();
        let heading = t.text(tr("upcoming_events", lang), CAPTION_PX);
        t.tone(heading, Tone::Muted);
        t.bold(heading);

        let Some((next, rest)) = events.split_first() else {
            let empty = t.text(tr("no_events", lang), BODY_PX);
            t.tone(empty, Tone::Muted);
            return t.column(ROW_GAP, &[heading, empty]);
        };

        let hero_icon = t.icon(next.event.icon(), ROW_ICON_PX + 4.0, Tone::Accent);
        let hero_name = t.text(next.event.name(ar), TITLE_PX);
        t.bold(hero_name);
        let hero_dates = format!(
            "{} · {}",
            next.hijri.format_short(ar, eastern),
            next.gregorian.format_day_month(ar, eastern)
        );
        let hero_sub = t.text(&hero_dates, CAPTION_PX);
        t.tone(hero_sub, Tone::Muted);
        let hero_words = t.column(TIGHT_GAP, &[hero_name, hero_sub]);
        t.grow(hero_words);
        let hero_badge = t.text(&format_days_until(next.days_until, lang, eastern), BODY_PX);
        t.tone(hero_badge, Tone::Accent);
        t.bold(hero_badge);
        let hero_row = t.row(ROW_GAP, &[hero_icon, hero_words, hero_badge]);
        t.grow(hero_row);
        let hero_card = t.card(CARD_PAD_PX, CARD_RADIUS_PX, &[hero_row]);

        let mut list_rows = Vec::with_capacity(rest.len());
        for occ in rest {
            let icon = t.icon(occ.event.icon(), BAR_ICON_PX, Tone::Muted);
            let name = t.text(occ.event.name(ar), BODY_PX);
            let date_txt = t.text(&occ.gregorian.format_day_month(ar, eastern), CAPTION_PX);
            t.tone(date_txt, Tone::Muted);
            let sp = t.add(K::Spacer, "");
            let badge = t.text(
                &format_days_until(occ.days_until, lang, eastern),
                CAPTION_PX,
            );
            t.tone(
                badge,
                if occ.days_until == 0 {
                    Tone::Accent
                } else {
                    Tone::Normal
                },
            );
            let row = t.row(ROW_GAP, &[icon, name, sp, date_txt, badge]);
            t.grow(row);
            list_rows.push(row);
        }
        let rest_group = t.group(&list_rows);
        let scroll = t.scroll(EVENTS_SCROLL_H, rest_group);
        t.column(ROW_GAP, &[heading, hero_card, scroll])
    }

    fn panel_view(
        today: GregorianDate,
        settings: &Settings,
        events: &[EventOccurrence],
    ) -> ui::View {
        let lang = settings.lang;
        let eastern = settings.num_style == NumStyle::EasternArabic;
        let today_h =
            HijriDate::from_gregorian(today, settings.calc_method, settings.hijri_offset_days);

        let mut t = Tree::default();
        let header = header_group(&mut t, today, today_h, settings, eastern);
        let converter = converter_group(&mut t, today, settings, eastern);
        let upcoming = events_section(&mut t, events, settings, eastern);

        let mut sections = vec![header, converter, upcoming];
        let status = with_state(|s| {
            if !s.status_key.is_empty() {
                tr(s.status_key, lang).to_string()
            } else {
                s.status_raw.clone()
            }
        });
        if !status.is_empty() {
            let note = t.text(&status, CAPTION_PX);
            t.tone(note, Tone::Muted);
            sections.push(note);
        }
        let root = t.column(SECTION_GAP, &sections);
        t.view(root, "")
    }

    fn sidebar_view(
        today: GregorianDate,
        settings: &Settings,
        events: &[EventOccurrence],
    ) -> ui::View {
        let lang = settings.lang;
        let ar = lang.is_arabic();
        let eastern = settings.num_style == NumStyle::EasternArabic;
        let today_h =
            HijriDate::from_gregorian(today, settings.calc_method, settings.hijri_offset_days);

        let mut t = Tree::default();
        let hijri = t.text(&today_h.format_full(ar, eastern), TITLE_PX);
        t.bold(hijri);
        let greg = t.text(&format_greg_with_weekday(today, lang, eastern), CAPTION_PX);
        t.tone(greg, Tone::Muted);
        let date_col = t.column(TIGHT_GAP, &[hijri, greg]);

        let mut rows = vec![date_col];
        if let Some(next) = events.first() {
            let icon = t.icon(next.event.icon(), BAR_ICON_PX, Tone::Accent);
            let name = t.text(next.event.name(ar), BODY_PX);
            let sp = t.add(K::Spacer, "");
            let badge = t.text(
                &format_days_until(next.days_until, lang, eastern),
                CAPTION_PX,
            );
            t.tone(badge, Tone::Accent);
            t.bold(badge);
            let ev_row = t.row(ROW_GAP, &[icon, name, sp, badge]);
            t.grow(ev_row);
            rows.push(ev_row);
        }
        let group = t.group(&rows);
        t.view(group, "")
    }

    fn desktop_view(
        context: &ui::Context,
        today: GregorianDate,
        settings: &Settings,
        events: &[EventOccurrence],
    ) -> ui::View {
        let lang = settings.lang;
        let ar = lang.is_arabic();
        let eastern = resolve_eastern(settings.num_style, &context.numerals, lang);
        let today_h =
            HijriDate::from_gregorian(today, settings.calc_method, settings.hijri_offset_days);

        let mut t = Tree::default();
        let mut kids = Vec::new();
        match context.calendar.trim() {
            "none" => {}
            "hijri" => {
                let h = t.text(&today_h.format_full(ar, eastern), HERO_PX);
                t.bold(h);
                kids.push(h);
            }
            "gregorian" => {
                let g = t.text(&today.format_long(ar, eastern), HERO_PX);
                t.bold(g);
                kids.push(g);
            }
            _ => {
                let h = t.text(&today_h.format_full(ar, eastern), HERO_PX);
                t.bold(h);
                let g = t.text(&format_greg_with_weekday(today, lang, eastern), BODY_PX);
                t.tone(g, Tone::Muted);
                kids.push(h);
                kids.push(g);
            }
        }
        if let Some(next) = events.first() {
            let icon = t.icon(next.event.icon(), BAR_ICON_PX, Tone::Accent);
            let label = t.text(
                &format!(
                    "{} · {}",
                    next.event.name(ar),
                    format_days_until(next.days_until, lang, eastern)
                ),
                CAPTION_PX,
            );
            t.tone(label, Tone::Accent);
            t.bold(label);
            let ev_row = t.row(TIGHT_GAP, &[icon, label]);
            kids.push(ev_row);
        } else if kids.is_empty() {
            let fallback = t.text(tr("no_events", lang), CAPTION_PX);
            t.tone(fallback, Tone::Muted);
            kids.push(fallback);
        }
        let root = t.column(TIGHT_GAP, &kids);
        t.align(root, ui::Align::Start);
        t.view(root, "")
    }

    fn handle_event(event: ui::Event) {
        let settings = read_settings(&event.context.language);
        let today = today_gregorian(&settings);
        with_state(|s| {
            if !s.initialized {
                reset_converter_to_today(s, today, &settings);
            } else {
                sync_state_for_method(s, settings.calc_method);
            }
        });
        let eastern = settings.num_style == NumStyle::EasternArabic;

        match (event.action.as_str(), event.value) {
            (_, Value::Replies(replies)) => {
                for reply in replies {
                    with_state(|s| {
                        if s.clipboard_req == Some(reply.id) {
                            s.clipboard_req = None;
                            match reply.outcome {
                                Ok(_) => {
                                    s.status_key = "copied";
                                    s.status_raw.clear();
                                }
                                Err(why) => {
                                    if is_clipboard_denied(&why) {
                                        s.status_key = "copy_denied";
                                        s.status_raw.clear();
                                    } else {
                                        s.status_key = "";
                                        s.status_raw = why;
                                    }
                                }
                            }
                        }
                    });
                }
            }
            ("conv-mode", Value::Choice(choice)) => {
                with_state(|s| s.conv_mode = ConvMode::from_choice(&choice));
            }
            ("reset-today", Value::Activate) => {
                with_state(|s| reset_converter_to_today(s, today, &settings));
            }
            ("greg-input", Value::Text(text)) | ("greg-input", Value::Submit(text)) => {
                with_state(|s| {
                    s.greg_input = text.chars().take(MAX_GREG_INPUT_CHARS).collect();
                });
            }
            ("hijri-year", Value::Text(text)) | ("hijri-year", Value::Submit(text)) => {
                with_state(|s| {
                    s.hijri_year_input = text.chars().take(MAX_YEAR_INPUT_CHARS).collect();
                    if let Some(year) = parse_hijri_year(&s.hijri_year_input) {
                        s.hijri_day =
                            clamp_hijri_day(year, s.hijri_month, s.hijri_day, settings.calc_method);
                    }
                });
            }
            ("h-month-prev", Value::Activate) => {
                with_state(|s| {
                    let year = parse_hijri_year(&s.hijri_year_input).unwrap_or(1448);
                    let (ny, nm, nd) = step_hijri_month(
                        year,
                        s.hijri_month,
                        s.hijri_day,
                        -1,
                        settings.calc_method,
                    );
                    s.hijri_year_input = ny.to_string();
                    s.hijri_month = nm;
                    s.hijri_day = nd;
                });
            }
            ("h-month-next", Value::Activate) => {
                with_state(|s| {
                    let year = parse_hijri_year(&s.hijri_year_input).unwrap_or(1448);
                    let (ny, nm, nd) =
                        step_hijri_month(year, s.hijri_month, s.hijri_day, 1, settings.calc_method);
                    s.hijri_year_input = ny.to_string();
                    s.hijri_month = nm;
                    s.hijri_day = nd;
                });
            }
            ("h-day-prev", Value::Activate) => {
                with_state(|s| {
                    let year = parse_hijri_year(&s.hijri_year_input).unwrap_or(1448);
                    s.hijri_day =
                        step_hijri_day(year, s.hijri_month, s.hijri_day, -1, settings.calc_method);
                });
            }
            ("h-day-next", Value::Activate) => {
                with_state(|s| {
                    let year = parse_hijri_year(&s.hijri_year_input).unwrap_or(1448);
                    s.hijri_day =
                        step_hijri_day(year, s.hijri_month, s.hijri_day, 1, settings.calc_method);
                });
            }
            ("copy-hijri", Value::Activate) => {
                let h = HijriDate::from_gregorian(
                    today,
                    settings.calc_method,
                    settings.hijri_offset_days,
                );
                let text = format_hijri_copy(h, Some(today), settings.lang, eastern);
                copy_text(&text);
            }
            ("copy-gregorian", Value::Activate) => {
                let text = format_greg_copy(today, settings.lang, eastern);
                copy_text(&text);
            }
            ("copy-converted", Value::Activate) => {
                let to_copy = with_state(|s| match s.conv_mode {
                    ConvMode::GregorianToHijri => {
                        GregorianDate::parse_iso(&s.greg_input).and_then(|g| {
                            let h = HijriDate::try_from_gregorian(
                                g,
                                settings.calc_method,
                                settings.hijri_offset_days,
                            )?;
                            Some(format_hijri_copy(h, Some(g), settings.lang, eastern))
                        })
                    }
                    ConvMode::HijriToGregorian => {
                        let year = parse_hijri_year(&s.hijri_year_input)?;
                        let day =
                            clamp_hijri_day(year, s.hijri_month, s.hijri_day, settings.calc_method);
                        let g = HijriDate {
                            year,
                            month: s.hijri_month,
                            day,
                        }
                        .to_gregorian(settings.calc_method, settings.hijri_offset_days)?;
                        Some(format_greg_copy(g, settings.lang, eastern))
                    }
                });
                if let Some(text) = to_copy {
                    copy_text(&text);
                }
            }
            _ => {}
        }
    }

    struct Plugin;

    impl Guest for Plugin {
        fn negotiate(_host: HostInfo) -> Vec<String> {
            FEATURES.iter().map(|f| (*f).to_string()).collect()
        }

        fn init() -> Result<(), String> {
            let settings = read_settings("");
            let today = today_gregorian(&settings);
            let _ = ensure_initialized_and_cached(today, &settings);
            Ok(())
        }

        fn render(_theme: Palette, context: ui::Context) -> Option<ui::View> {
            let settings = read_settings(&context.language);
            let today = today_gregorian(&settings);
            let events = ensure_initialized_and_cached(today, &settings);
            match context.surface {
                Surface::Bar => Some(bar_view(today, &settings, &events)),
                Surface::Panel => Some(panel_view(today, &settings, &events)),
                Surface::Sidebar => Some(sidebar_view(today, &settings, &events)),
                Surface::Desktop if context.outlet == "today" => {
                    Some(desktop_view(&context, today, &settings, &events))
                }
                _ => None,
            }
        }

        fn on_event(event: ui::Event) {
            handle_event(event);
        }

        fn refresh_ms() -> u32 {
            REFRESH_MS
        }

        fn launcher_query(_provider: String, _query: String, _limit: u32) -> Vec<ui::Hit> {
            Vec::new()
        }

        fn on_call(
            _caller: String,
            _operation: String,
            _payload: String,
        ) -> Result<String, String> {
            Err("no operations".into())
        }
    }

    export!(Plugin);
}
