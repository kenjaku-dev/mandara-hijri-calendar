//! Localization, Arabic pluralization, setting parsers, and JSON escaping.

use crate::calendar::{CalcMethod, format_digits};

/// Effective UI language.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Ar,
}

impl Lang {
    pub const fn is_arabic(self) -> bool {
        matches!(self, Self::Ar)
    }
}

/// What the Mandara top-bar pill displays.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BarMode {
    HijriDate,
    NextEventCountdown,
    Both,
}

/// Digit rendering style.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum NumStyle {
    Latin,
    EasternArabic,
}

/// Resolved plugin configuration from Mandara's `host::setting`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub lang: Lang,
    pub hijri_offset_days: i32,
    pub bar_mode: BarMode,
    pub num_style: NumStyle,
    pub show_optional_events: bool,
    pub calc_method: CalcMethod,
    pub utc_offset_hours: i32,
}

/// Resolves the active language.
///
/// Precedence: explicit desktop `widget_lang` (`"ar"` / `"en"`) > explicit
/// plugin setting (`"\"ar\""` / `"\"en\""`) > `shell_locale == "ar"`.
pub fn resolve_lang(setting_json: Option<&str>, shell_locale: &str, widget_lang: &str) -> Lang {
    match widget_lang.trim() {
        "ar" => return Lang::Ar,
        "en" => return Lang::En,
        _ => {}
    }
    match setting_json.map(str::trim) {
        Some("\"ar\"") => Lang::Ar,
        Some("\"en\"") => Lang::En,
        _ => {
            if shell_locale.trim() == "ar" {
                Lang::Ar
            } else {
                Lang::En
            }
        }
    }
}

pub fn parse_bar_mode(json: Option<&str>) -> BarMode {
    match json.map(str::trim) {
        Some("\"next_event_countdown\"") => BarMode::NextEventCountdown,
        Some("\"both\"") => BarMode::Both,
        _ => BarMode::HijriDate,
    }
}

pub fn parse_num_style(json: Option<&str>) -> NumStyle {
    match json.map(str::trim) {
        Some("\"eastern_arabic\"") => NumStyle::EasternArabic,
        _ => NumStyle::Latin,
    }
}

pub fn parse_bool_default(json: Option<&str>, default: bool) -> bool {
    match json.map(str::trim) {
        Some("false") => false,
        Some("true") => true,
        _ => default,
    }
}

/// Parses a JSON integer or float string (Studio sliders may emit `"2.0"`), clamped to `min..=max`.
pub fn parse_clamped_int(json: Option<&str>, min: i32, max: i32, default: i32) -> i32 {
    let Some(raw) = json.map(str::trim) else {
        return default.clamp(min, max);
    };
    let parsed = raw.parse::<i32>().ok().or_else(|| {
        raw.parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .map(|v| v.round() as i32)
    });
    parsed.unwrap_or(default).clamp(min, max)
}

/// Resolves whether Eastern Arabic digits should be used.
///
/// On desktop widgets, Mandara's `context.numerals` (`"eastern-arabic"`, `"western"`,
/// or `"auto"`) overrides the plugin default; empty uses `style`.
pub fn resolve_eastern(style: NumStyle, widget_numerals: &str, lang: Lang) -> bool {
    match widget_numerals.trim() {
        "eastern-arabic" => true,
        "western" => false,
        "auto" => lang == Lang::Ar,
        _ => style == NumStyle::EasternArabic,
    }
}

/// Formats a non-negative day countdown with proper Arabic plural grammar.
pub fn format_days_until(days: i64, lang: Lang, eastern: bool) -> String {
    let n = days.max(0);
    match lang {
        Lang::En => match n {
            0 => "Today".to_string(),
            1 => "Tomorrow".to_string(),
            _ => format!("In {} days", format_digits(&n.to_string(), eastern)),
        },
        Lang::Ar => match n {
            0 => "اليوم".to_string(),
            1 => "غداً".to_string(),
            2 => "بعد يومين".to_string(),
            _ => {
                let digits = format_digits(&n.to_string(), eastern);
                match n % 100 {
                    3..=10 => format!("بعد {digits} أيام"),
                    11..=99 => format!("بعد {digits} يوماً"),
                    _ => format!("بعد {digits} يوم"),
                }
            }
        },
    }
}

/// Formats the compact top-bar pill text for the selected `BarMode`.
pub fn format_bar_pill(
    hijri_short: &str,
    next_name: &str,
    days: i64,
    mode: BarMode,
    lang: Lang,
    eastern: bool,
) -> String {
    match mode {
        BarMode::HijriDate => hijri_short.to_string(),
        BarMode::NextEventCountdown => {
            let when = format_days_until(days, lang, eastern);
            format!("{next_name} · {when}")
        }
        BarMode::Both => {
            let when = format_days_until(days, lang, eastern);
            format!("{hijri_short} · {next_name} · {when}")
        }
    }
}

/// All static UI keys handled by [`tr`] (tested for zero collisions with `locales/ar.toml`).
#[cfg(test)]
pub const ALL_UI_KEYS: &[&str] = &[
    "copy_hijri",
    "copy_gregorian",
    "copy",
    "reset_today",
    "converter_title",
    "g2h",
    "h2g",
    "gregorian_placeholder",
    "invalid_gregorian",
    "hijri_year_placeholder",
    "invalid_hijri_year",
    "year_label",
    "month_label",
    "day_label",
    "prev",
    "next",
    "upcoming_events",
    "next_event",
    "copied",
    "copy_denied",
    "copying",
    "fallback_note",
    "offset_label",
    "no_events",
    "umm_al_qura_short",
    "tabular_short",
    "estimated_short",
    "day_unit",
];

/// Returns the localized UI string for `key` without relying on host catalog translation.
pub fn tr(key: &str, lang: Lang) -> &'static str {
    match (key, lang) {
        ("copy_hijri", Lang::En) => "Copy Hijri",
        ("copy_hijri", Lang::Ar) => "نسخ الهجري",
        ("copy_gregorian", Lang::En) => "Copy Gregorian",
        ("copy_gregorian", Lang::Ar) => "نسخ الميلادي",
        ("copy", Lang::En) => "Copy",
        ("copy", Lang::Ar) => "نسخ",
        ("reset_today", Lang::En) => "Reset to Today",
        ("reset_today", Lang::Ar) => "العودة لليوم",
        ("converter_title", Lang::En) => "Date converter",
        ("converter_title", Lang::Ar) => "محوّل التاريخ",
        ("g2h", Lang::En) => "G to H",
        ("g2h", Lang::Ar) => "م إلى هـ",
        ("h2g", Lang::En) => "H to G",
        ("h2g", Lang::Ar) => "هـ إلى م",
        ("gregorian_placeholder", Lang::En) => "YYYY-MM-DD (e.g. 2026-12-18)",
        ("gregorian_placeholder", Lang::Ar) => "YYYY-MM-DD (مثال: 2026-12-18)",
        ("invalid_gregorian", Lang::En) => "Enter a valid date (0622-2200), e.g. 2026-12-18",
        ("invalid_gregorian", Lang::Ar) => "أدخل تاريخاً صحيحاً (0622-2200) مثل 2026-12-18",
        ("hijri_year_placeholder", Lang::En) => "Hijri year (1-1630)",
        ("hijri_year_placeholder", Lang::Ar) => "السنة الهجرية (1-1630)",
        ("invalid_hijri_year", Lang::En) => "Enter a Hijri year between 1 and 1630",
        ("invalid_hijri_year", Lang::Ar) => "أدخل سنة هجرية بين 1 و1630",
        ("year_label", Lang::En) => "Year",
        ("year_label", Lang::Ar) => "السنة",
        ("month_label", Lang::En) => "Month",
        ("month_label", Lang::Ar) => "الشهر",
        ("day_label", Lang::En) => "Day",
        ("day_label", Lang::Ar) => "اليوم",
        ("prev", Lang::En) => "Previous",
        ("prev", Lang::Ar) => "السابق",
        ("next", Lang::En) => "Next",
        ("next", Lang::Ar) => "التالي",
        ("upcoming_events", Lang::En) => "Upcoming events",
        ("upcoming_events", Lang::Ar) => "المناسبات القادمة",
        ("next_event", Lang::En) => "Next event",
        ("next_event", Lang::Ar) => "المناسبة القادمة",
        ("copied", Lang::En) => "Copied to clipboard",
        ("copied", Lang::Ar) => "تم النسخ إلى الحافظة",
        ("copy_denied", Lang::En) => "Allow clipboard write in Studio -> Plugins",
        ("copy_denied", Lang::Ar) => "اسمح بالكتابة إلى الحافظة من الاستوديو -> الإضافات",
        ("copying", Lang::En) => "Copying...",
        ("copying", Lang::Ar) => "جارٍ النسخ...",
        ("fallback_note", Lang::En) => "Tabular estimate outside 1356-1500 AH",
        ("fallback_note", Lang::Ar) => "تقدير حسابي خارج نطاق 1356-1500 هـ",
        ("offset_label", Lang::En) => "Sighting offset",
        ("offset_label", Lang::Ar) => "تعديل الرؤية",
        ("no_events", Lang::En) => "No upcoming events",
        ("no_events", Lang::Ar) => "لا توجد مناسبات قادمة",
        ("umm_al_qura_short", Lang::En) => "Umm al-Qura",
        ("umm_al_qura_short", Lang::Ar) => "أم القرى",
        ("tabular_short", Lang::En) => "Tabular",
        ("tabular_short", Lang::Ar) => "حسابي",
        ("estimated_short", Lang::En) => "est.",
        ("estimated_short", Lang::Ar) => "تقريبي",
        ("day_unit", Lang::En) => "d",
        ("day_unit", Lang::Ar) => "ي",
        _ => "",
    }
}

/// Encodes `s` as a JSON string literal (handles quotes, backslashes, and control chars).
pub fn json_string(s: &str) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::{GregorianDate, HijriDate};
    use crate::events::IslamicEvent;

    #[test]
    fn resolve_lang_precedence() {
        assert_eq!(resolve_lang(Some("\"ar\""), "ar", "en"), Lang::En);
        assert_eq!(resolve_lang(Some("\"en\""), "en", "ar"), Lang::Ar);
        assert_eq!(resolve_lang(Some("\"en\""), "ar", ""), Lang::En);
        assert_eq!(resolve_lang(Some("\"ar\""), "en", ""), Lang::Ar);
        assert_eq!(resolve_lang(Some("\"auto\""), "ar", ""), Lang::Ar);
        assert_eq!(resolve_lang(Some("\"auto\""), "fr", ""), Lang::En);
        assert_eq!(resolve_lang(None, "ar", ""), Lang::Ar);
    }

    #[test]
    fn arabic_days_until_plural_rules() {
        assert_eq!(format_days_until(0, Lang::Ar, false), "اليوم");
        assert_eq!(format_days_until(1, Lang::Ar, false), "غداً");
        assert_eq!(format_days_until(2, Lang::Ar, false), "بعد يومين");
        assert_eq!(format_days_until(3, Lang::Ar, false), "بعد 3 أيام");
        assert_eq!(format_days_until(5, Lang::Ar, true), "بعد ٥ أيام");
        assert_eq!(format_days_until(10, Lang::Ar, false), "بعد 10 أيام");
        assert_eq!(format_days_until(11, Lang::Ar, false), "بعد 11 يوماً");
        assert_eq!(format_days_until(42, Lang::Ar, true), "بعد ٤٢ يوماً");
        assert_eq!(format_days_until(99, Lang::Ar, false), "بعد 99 يوماً");
        assert_eq!(format_days_until(100, Lang::Ar, false), "بعد 100 يوم");
        assert_eq!(format_days_until(101, Lang::Ar, false), "بعد 101 يوم");
        assert_eq!(format_days_until(102, Lang::Ar, false), "بعد 102 يوم");
        assert_eq!(format_days_until(105, Lang::Ar, false), "بعد 105 أيام");
        assert_eq!(format_days_until(112, Lang::Ar, false), "بعد 112 يوماً");
    }

    #[test]
    fn english_days_until_and_bar_modes() {
        assert_eq!(format_days_until(0, Lang::En, false), "Today");
        assert_eq!(format_days_until(1, Lang::En, false), "Tomorrow");
        assert_eq!(format_days_until(42, Lang::En, false), "In 42 days");
        assert_eq!(format_days_until(42, Lang::En, true), "In ٤٢ days");

        assert_eq!(
            format_bar_pill(
                "9 Rajab",
                "Ramadan",
                52,
                BarMode::HijriDate,
                Lang::En,
                false
            ),
            "9 Rajab"
        );
        assert_eq!(
            format_bar_pill(
                "9 Rajab",
                "Ramadan",
                52,
                BarMode::NextEventCountdown,
                Lang::En,
                false
            ),
            "Ramadan · In 52 days"
        );
        assert_eq!(
            format_bar_pill("9 Rajab", "Ramadan", 52, BarMode::Both, Lang::En, false),
            "9 Rajab · Ramadan · In 52 days"
        );
        assert_eq!(
            format_bar_pill(
                "٩ رجب",
                "رمضان",
                52,
                BarMode::NextEventCountdown,
                Lang::Ar,
                true
            ),
            "رمضان · بعد ٥٢ يوماً"
        );
    }

    #[test]
    fn settings_parsers_handle_floats_and_garbage() {
        assert_eq!(parse_clamped_int(Some("2.0"), -2, 2, 0), 2);
        assert_eq!(parse_clamped_int(Some("-1.0"), -2, 2, 0), -1);
        assert_eq!(parse_clamped_int(Some("-5"), -2, 2, 0), -2);
        assert_eq!(parse_clamped_int(Some("9"), -2, 2, 0), 2);
        assert_eq!(parse_clamped_int(Some("bad"), -2, 2, 0), 0);
        assert_eq!(parse_clamped_int(None, -2, 2, 1), 1);
        assert!(!parse_bool_default(Some("false"), true));
        assert!(parse_bool_default(Some("true"), false));
        assert!(parse_bool_default(None, true));
        assert_eq!(parse_bar_mode(Some("\"both\"")), BarMode::Both);
        assert_eq!(
            parse_bar_mode(Some("\"next_event_countdown\"")),
            BarMode::NextEventCountdown
        );
        assert_eq!(parse_bar_mode(Some("\"unknown\"")), BarMode::HijriDate);
        assert_eq!(
            parse_num_style(Some("\"eastern_arabic\"")),
            NumStyle::EasternArabic
        );
        assert_eq!(parse_num_style(Some("\"latin\"")), NumStyle::Latin);
    }

    #[test]
    fn json_string_escapes_quotes_and_controls() {
        assert_eq!(json_string("a\"b\\c\nd"), "\"a\\\"b\\\\c\\u000ad\"");
        assert_eq!(json_string("9 رجب 1448 هـ"), "\"9 رجب 1448 هـ\"");
    }

    #[test]
    fn desktop_numeral_override() {
        assert!(resolve_eastern(NumStyle::Latin, "eastern-arabic", Lang::En));
        assert!(!resolve_eastern(
            NumStyle::EasternArabic,
            "western",
            Lang::Ar
        ));
        assert!(resolve_eastern(NumStyle::Latin, "auto", Lang::Ar));
        assert!(!resolve_eastern(NumStyle::EasternArabic, "auto", Lang::En));
        assert!(resolve_eastern(NumStyle::EasternArabic, "", Lang::En));
        assert!(!resolve_eastern(NumStyle::Latin, "", Lang::Ar));
    }

    #[test]
    fn no_locale_key_shadows_english_view_strings() {
        let toml_text = include_str!("../locales/ar.toml");
        let keys: Vec<&str> = toml_text
            .lines()
            .filter_map(|line| {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    return None;
                }
                let rest = trimmed.strip_prefix('"')?;
                let (key, _) = rest.split_once("\" =")?;
                Some(key)
            })
            .collect();
        assert!(!keys.is_empty(), "locales/ar.toml should have entries");

        let mut view_outputs: Vec<&'static str> = vec!["Today", "Tomorrow"];
        for &key in ALL_UI_KEYS {
            view_outputs.push(tr(key, Lang::En));
        }
        for event in IslamicEvent::ALL {
            view_outputs.push(event.name(false));
        }
        let sample = GregorianDate::try_new(2026, 1, 1).unwrap();
        for d in 0..7 {
            view_outputs.push(GregorianDate::from_days(sample.days + d).weekday_name(false));
        }
        for m in 1..=12 {
            let g = GregorianDate::try_new(2026, m, 1).unwrap();
            view_outputs.push(g.month_name(false));
            view_outputs.push(g.month_short(false));
            view_outputs.push(
                HijriDate {
                    year: 1448,
                    month: m,
                    day: 1,
                }
                .month_name(false),
            );
        }
        for locale_key in &keys {
            assert!(
                !view_outputs.contains(locale_key),
                "locales/ar.toml key `{locale_key}` collides with an English view string"
            );
        }
    }
}
