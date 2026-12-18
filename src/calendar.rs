//! Pure-Rust offline Gregorian <-> Hijri calendar engine.
//!
//! Supports the official Umm al-Qura calendar (1356-1500 AH, bit-packed from
//! Unicode ICU4C's `UMALQURA_MONTHLENGTH` table, Unicode-3.0 license) with a
//! continuous Tabular Islamic (Kuwaiti / Civil) 30-year cycle seam outside
//! that range, plus configurable sighting offset (`-2..=+2` days) and local
//! UTC offset (`-12..=+14` hours).

use std::ops::RangeInclusive;

/// Milliseconds in a solar day.
pub const DAY_MS: i64 = 86_400_000;
/// Milliseconds in an hour.
const HOUR_MS: i64 = 3_600_000;
/// First Hijri year covered by `UMMALQURA_MONTH_MASKS` (1 Muharram 1356 = 1937-03-14).
pub const UMM_AL_QURA_START_YEAR: i64 = 1356;
/// Last Hijri year covered by `UMMALQURA_MONTH_MASKS` (30 Dhu al-Hijjah 1500 = 2077-11-16).
pub const UMM_AL_QURA_END_YEAR: i64 = 1500;
/// Supported proleptic Gregorian year range.
pub const GREGORIAN_YEAR_RANGE: RangeInclusive<i64> = 622..=2200;
/// Supported Hijri year range (covers all Gregorian years 623..=2200 including +2 offset).
pub const HIJRI_YEAR_RANGE: RangeInclusive<i64> = 1..=1630;
/// Minimum / maximum configurable sighting adjustment in days.
pub const MIN_HIJRI_OFFSET_DAYS: i32 = -2;
pub const MAX_HIJRI_OFFSET_DAYS: i32 = 2;
/// Minimum / maximum configurable UTC offset in hours.
pub const MIN_UTC_OFFSET_HOURS: i32 = -12;
pub const MAX_UTC_OFFSET_HOURS: i32 = 14;

/// Unix day (days since 1970-01-01) for 1 Muharram 1356 AH (1937-03-14 CE).
const UMMALQURA_EPOCH_DAYS: i64 = -11_981;
/// Unix day for 1 Muharram 1 AH in the Tabular Civil calendar (622-07-19 proleptic Gregorian).
const TABULAR_EPOCH_DAYS: i64 = -492_148;
/// Days in one 30-year Tabular Islamic cycle (19 * 354 + 11 * 355).
const TABULAR_CYCLE_DAYS: i64 = 10_631;
/// Base days in a 12-month lunar year when every month has 29 days.
const BASE_LUNAR_YEAR_DAYS: i64 = 12 * 29;

/// Month-length bitmasks for Umm al-Qura years 1356..=1500 AH (145 years = 290 bytes).
/// Bit `month - 1` (LSB = Muharram, bit 11 = Dhu al-Hijjah): `1` = 30 days, `0` = 29 days.
///
/// Derived from Unicode ICU4C `icu4c/source/i18n/islamcal.cpp` (`UMALQURA_MONTHLENGTH`),
/// Copyright (C) 2016 and later: Unicode, Inc. and others (License: Unicode-3.0).
const UMMALQURA_MONTH_MASKS: [u16; 145] = [
    0xeaa, 0xe94, 0xd2a, 0xc56, 0x4ae, 0xa6d, 0x56a, 0xd55, 0xd4a, 0xa93, 0x52b, 0xa5b, 0x53a,
    0x6b5, 0xea9, 0xd52, 0xd29, 0xa55, 0x4ad, 0x56d, 0xaea, 0x6e4, 0xed1, 0xda2, 0xaaa, 0x95a,
    0x2da, 0x5b9, 0xbb2, 0x764, 0x6c9, 0x555, 0x2ab, 0x4db, 0xaba, 0x5b4, 0xda9, 0xd52, 0xaa5,
    0x92d, 0x26d, 0x8ed, 0x2da, 0xad5, 0xaa5, 0xa4b, 0x497, 0x937, 0x2b6, 0x975, 0xd69, 0xd52,
    0xc95, 0x92b, 0x25b, 0x4db, 0x9d5, 0x5d2, 0xda5, 0xd4a, 0xa95, 0x54d, 0xaad, 0x3aa, 0xbd2,
    0xbc4, 0xb89, 0xa95, 0x52d, 0x5ad, 0xb6a, 0x6d4, 0xdc9, 0xd92, 0xaa6, 0x956, 0x2ae, 0x56d,
    0x36a, 0xb55, 0xaaa, 0x94d, 0x49d, 0x95d, 0x2ba, 0x5b5, 0x5aa, 0xd55, 0xa9a, 0x92e, 0x26e,
    0x55d, 0xada, 0x6d4, 0x6a5, 0xb27, 0xa4d, 0x4ad, 0x56d, 0xb5a, 0x754, 0xf49, 0xe92, 0xd26,
    0xa56, 0x356, 0x6b5, 0xbaa, 0xb92, 0xb25, 0x68b, 0xa9b, 0x55a, 0xada, 0x5b4, 0xda9, 0xb52,
    0xa9a, 0x536, 0x276, 0x575, 0xaf2, 0x6d4, 0x6a9, 0x555, 0x2ad, 0x4bd, 0x9ba, 0x574, 0xb69,
    0xb52, 0xa95, 0x52d, 0xa5d, 0x4da, 0xad9, 0x6b2, 0xe95, 0xe2a, 0xc96, 0x92e, 0xaad, 0x56a,
    0xd65, 0xd4a,
];

const WEEKDAYS_EN: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const WEEKDAYS_AR: [&str; 7] = [
    "الإثنين",
    "الثلاثاء",
    "الأربعاء",
    "الخميس",
    "الجمعة",
    "السبت",
    "الأحد",
];

const GREG_MONTHS_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const GREG_MONTHS_SHORT_EN: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const GREG_MONTHS_AR: [&str; 12] = [
    "يناير",
    "فبراير",
    "مارس",
    "أبريل",
    "مايو",
    "يونيو",
    "يوليو",
    "أغسطس",
    "سبتمبر",
    "أكتوبر",
    "نوفمبر",
    "ديسمبر",
];

const HIJRI_MONTHS_EN: [&str; 12] = [
    "Muharram",
    "Safar",
    "Rabi' al-Awwal",
    "Rabi' al-Thani",
    "Jumada al-Ula",
    "Jumada al-Akhirah",
    "Rajab",
    "Sha'ban",
    "Ramadan",
    "Shawwal",
    "Dhu al-Qi'dah",
    "Dhu al-Hijjah",
];
const HIJRI_MONTHS_AR: [&str; 12] = [
    "محرم",
    "صفر",
    "ربيع الأول",
    "ربيع الآخر",
    "جمادى الأولى",
    "جمادى الآخرة",
    "رجب",
    "شعبان",
    "رمضان",
    "شوال",
    "ذو القعدة",
    "ذو الحجة",
];

const EASTERN_DIGITS: [char; 10] = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];

/// Supported Hijri calculation algorithms.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CalcMethod {
    UmmAlQura,
    TabularCivil,
}

impl CalcMethod {
    /// Parses the JSON value returned by Mandara's `host::setting("calculation_method")`.
    pub fn from_setting(json: Option<&str>) -> Self {
        match json.map(str::trim) {
            Some("\"tabular_civil\"") => Self::TabularCivil,
            _ => Self::UmmAlQura,
        }
    }
}

/// Converts Eastern Arabic digits (`٠-٩`) to ASCII (`0-9`).
pub fn parse_digits(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '٠'..='٩' => char::from(b'0' + (c as u32 - '٠' as u32) as u8),
            other => other,
        })
        .collect()
}

/// Converts ASCII digits (`0-9`) to Eastern Arabic (`٠-٩`) when `eastern` is true.
pub fn format_digits(s: &str, eastern: bool) -> String {
    if !eastern {
        return s.to_string();
    }
    s.chars()
        .map(|c| {
            c.to_digit(10)
                .and_then(|d| EASTERN_DIGITS.get(d as usize).copied())
                .unwrap_or(c)
        })
        .collect()
}

/// A proleptic Gregorian calendar date backed by days since 1970-01-01.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GregorianDate {
    pub days: i64,
    pub year: i64,
    pub month: u32,
    pub day: u32,
}

impl GregorianDate {
    /// Converts a Unix timestamp in milliseconds shifted by `utc_offset_hours` (`-12..=14`).
    pub fn from_unix_ms(ms: u64, utc_offset_hours: i32) -> Self {
        let clamped_ms = i64::try_from(ms).unwrap_or(i64::MAX);
        let offset = i64::from(utc_offset_hours.clamp(MIN_UTC_OFFSET_HOURS, MAX_UTC_OFFSET_HOURS));
        let shifted = clamped_ms.saturating_add(offset.saturating_mul(HOUR_MS));
        Self::from_days(shifted.div_euclid(DAY_MS))
    }

    /// Converts days since 1970-01-01 to a Gregorian date (Howard Hinnant's `civil_from_days`).
    pub fn from_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = yoe + era * 400 + i64::from(month <= 2);
        Self {
            days,
            year,
            month,
            day,
        }
    }

    /// Constructs a validated Gregorian date within `GREGORIAN_YEAR_RANGE`.
    pub fn try_new(year: i64, month: u32, day: u32) -> Option<Self> {
        if !GREGORIAN_YEAR_RANGE.contains(&year) || !(1..=12).contains(&month) {
            return None;
        }
        let max_day = Self::days_in_month(year, month);
        if day == 0 || day > max_day {
            return None;
        }
        let days = days_from_civil(year, month, day);
        Some(Self {
            days,
            year,
            month,
            day,
        })
    }

    /// Parses a strict `YYYY-MM-DD` string (accepts surrounding whitespace and Eastern Arabic digits).
    pub fn parse_iso(text: &str) -> Option<Self> {
        let normalized = parse_digits(text.trim());
        let mut parts = normalized.splitn(3, '-');
        let y_str = parts.next()?;
        let m_str = parts.next()?;
        let d_str = parts.next()?;
        if y_str.is_empty()
            || m_str.is_empty()
            || d_str.is_empty()
            || !y_str.bytes().all(|b| b.is_ascii_digit())
            || !m_str.bytes().all(|b| b.is_ascii_digit())
            || !d_str.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let year: i64 = y_str.parse().ok()?;
        let month: u32 = m_str.parse().ok()?;
        let day: u32 = d_str.parse().ok()?;
        Self::try_new(year, month, day)
    }

    /// Whether `year` is a proleptic Gregorian leap year.
    pub const fn is_leap_year(year: i64) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    /// Number of days in Gregorian `month` (`1..=12`) of `year`.
    pub const fn days_in_month(year: i64, month: u32) -> u32 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => {
                if Self::is_leap_year(year) {
                    29
                } else {
                    28
                }
            }
            _ => 0,
        }
    }

    /// Weekday index where `0` = Monday and `6` = Sunday (1970-01-01 was Thursday = 3).
    pub const fn weekday_mon0(&self) -> usize {
        (self.days + 3).rem_euclid(7) as usize
    }

    pub fn weekday_name(&self, arabic: bool) -> &'static str {
        let idx = self.weekday_mon0();
        let names = if arabic { &WEEKDAYS_AR } else { &WEEKDAYS_EN };
        names.get(idx).copied().unwrap_or("")
    }

    pub fn month_name(&self, arabic: bool) -> &'static str {
        let idx = self.month.saturating_sub(1) as usize;
        let names = if arabic {
            &GREG_MONTHS_AR
        } else {
            &GREG_MONTHS_EN
        };
        names.get(idx).copied().unwrap_or("")
    }

    pub fn month_short(&self, arabic: bool) -> &'static str {
        let idx = self.month.saturating_sub(1) as usize;
        let names = if arabic {
            &GREG_MONTHS_AR
        } else {
            &GREG_MONTHS_SHORT_EN
        };
        names.get(idx).copied().unwrap_or("")
    }

    /// Zero-padded ISO string (`YYYY-MM-DD`) in Latin digits.
    pub fn iso(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Human-readable full date (e.g., `18 December 2026` or `١٨ ديسمبر ٢٠٢٦`).
    pub fn format_long(&self, arabic: bool, eastern: bool) -> String {
        let day = format_digits(&self.day.to_string(), eastern);
        let year = format_digits(&self.year.to_string(), eastern);
        format!("{day} {} {year}", self.month_name(arabic))
    }

    /// Compact day-month label (e.g., `18 Dec` or `١٨ ديسمبر`).
    pub fn format_day_month(&self, arabic: bool, eastern: bool) -> String {
        let day = format_digits(&self.day.to_string(), eastern);
        format!("{day} {}", self.month_short(arabic))
    }
}

/// An Islamic (Hijri) calendar date (`month` in `1..=12`, `day` in `1..=30`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct HijriDate {
    pub year: i64,
    pub month: u32,
    pub day: u32,
}

impl HijriDate {
    /// Constructs a validated Hijri date within `HIJRI_YEAR_RANGE`.
    pub fn try_new(year: i64, month: u32, day: u32, method: CalcMethod) -> Option<Self> {
        if !HIJRI_YEAR_RANGE.contains(&year) || !(1..=12).contains(&month) {
            return None;
        }
        let max_day = Self::days_in_month(year, month, method);
        if day == 0 || day > max_day {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Whether `year` is a leap year under the Tabular Islamic (Kuwaiti / Civil) 30-year cycle.
    /// Leap years in a 30-year cycle are `[2, 5, 7, 10, 13, 16, 18, 21, 24, 26, 29]`.
    pub const fn is_tabular_leap_year(year: i64) -> bool {
        (11 * year + 14).rem_euclid(30) < 11
    }

    /// Whether converting `year` under `method` fell back to the Tabular Civil seam.
    pub fn used_fallback(year: i64, method: CalcMethod) -> bool {
        method == CalcMethod::UmmAlQura
            && !(UMM_AL_QURA_START_YEAR..=UMM_AL_QURA_END_YEAR).contains(&year)
    }

    /// Number of days (`29` or `30`) in Hijri `month` (`1..=12`) of `year`.
    pub fn days_in_month(year: i64, month: u32, method: CalcMethod) -> u32 {
        if !(1..=12).contains(&month) {
            return 0;
        }
        if method == CalcMethod::UmmAlQura
            && (UMM_AL_QURA_START_YEAR..=UMM_AL_QURA_END_YEAR).contains(&year)
        {
            let idx = (year - UMM_AL_QURA_START_YEAR) as usize;
            if let Some(&mask) = UMMALQURA_MONTH_MASKS.get(idx) {
                return if (mask & (1_u16 << (month - 1))) != 0 {
                    30
                } else {
                    29
                };
            }
        }
        tabular_days_in_month(year, month)
    }

    /// Converts a Gregorian date to Hijri, returning `None` if the shifted
    /// result falls outside `HIJRI_YEAR_RANGE` (e.g., pre-Hijri dates).
    pub fn try_from_gregorian(
        g: GregorianDate,
        method: CalcMethod,
        offset_days: i32,
    ) -> Option<Self> {
        let h = Self::from_gregorian(g, method, offset_days);
        HIJRI_YEAR_RANGE.contains(&h.year).then_some(h)
    }

    /// Converts a Gregorian date to Hijri.
    ///
    /// Sighting offset sign convention: `+1` shifts the displayed Hijri date
    /// forward by 1 day (e.g., matching an earlier local moon sighting), and
    /// `-1` shifts it backward by 1 day. Clamped to `-2..=+2`.
    pub fn from_gregorian(g: GregorianDate, method: CalcMethod, offset_days: i32) -> Self {
        let clamped_off =
            i64::from(offset_days.clamp(MIN_HIJRI_OFFSET_DAYS, MAX_HIJRI_OFFSET_DAYS));
        let effective_days = g.days.saturating_add(clamped_off);
        match method {
            CalcMethod::UmmAlQura => umm_al_qura_from_days(effective_days),
            CalcMethod::TabularCivil => tabular_from_days(effective_days),
        }
    }

    /// Converts a Hijri date back to Gregorian, reversing `offset_days` (`-2..=+2`).
    pub fn to_gregorian(self, method: CalcMethod, offset_days: i32) -> Option<GregorianDate> {
        let validated = Self::try_new(self.year, self.month, self.day, method)?;
        let raw_days = match method {
            CalcMethod::UmmAlQura => umm_al_qura_to_days(validated),
            CalcMethod::TabularCivil => tabular_to_days(validated),
        };
        let clamped_off =
            i64::from(offset_days.clamp(MIN_HIJRI_OFFSET_DAYS, MAX_HIJRI_OFFSET_DAYS));
        Some(GregorianDate::from_days(
            raw_days.saturating_sub(clamped_off),
        ))
    }

    pub fn month_name(&self, arabic: bool) -> &'static str {
        let idx = self.month.saturating_sub(1) as usize;
        let names = if arabic {
            &HIJRI_MONTHS_AR
        } else {
            &HIJRI_MONTHS_EN
        };
        names.get(idx).copied().unwrap_or("")
    }

    /// Concise date without year (e.g., `9 Rajab` or `٩ رجب`).
    pub fn format_short(&self, arabic: bool, eastern: bool) -> String {
        let day = format_digits(&self.day.to_string(), eastern);
        format!("{day} {}", self.month_name(arabic))
    }

    /// Full date with era suffix (e.g., `9 Rajab 1448 AH` or `9 رجب 1448 هـ`).
    pub fn format_full(&self, arabic: bool, eastern: bool) -> String {
        let day = format_digits(&self.day.to_string(), eastern);
        let year = format_digits(&self.year.to_string(), eastern);
        let era = if arabic { "هـ" } else { "AH" };
        format!("{day} {} {year} {era}", self.month_name(arabic))
    }

    /// Zero-padded `YYYY-MM-DD` Hijri string in Latin digits.
    pub fn iso(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Days since 1970-01-01 of a proleptic Gregorian date (Howard Hinnant's `days_from_civil`).
const fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - if month <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let m = month as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

const fn tabular_days_in_month(year: i64, month: u32) -> u32 {
    if month == 12 {
        if HijriDate::is_tabular_leap_year(year) {
            30
        } else {
            29
        }
    } else if month % 2 == 1 {
        30
    } else {
        29
    }
}

const fn tabular_year_start_days(year: i64) -> i64 {
    TABULAR_EPOCH_DAYS + (year - 1) * 354 + (3 + 11 * year).div_euclid(30)
}

fn tabular_to_days(h: HijriDate) -> i64 {
    let month = i64::from(h.month);
    let day = i64::from(h.day);
    tabular_year_start_days(h.year) + 29 * (month - 1) + month / 2 + day - 1
}

fn tabular_from_days(days: i64) -> HijriDate {
    let rel = days - TABULAR_EPOCH_DAYS;
    let mut year = (rel * 30).div_euclid(TABULAR_CYCLE_DAYS) + 1;
    while tabular_year_start_days(year + 1) <= days {
        year += 1;
    }
    while tabular_year_start_days(year) > days {
        year -= 1;
    }
    let prior_days = days - tabular_year_start_days(year);
    let mut month = ((prior_days * 11 + 330) / 325).clamp(1, 12) as u32;
    while month < 12
        && tabular_to_days(HijriDate {
            year,
            month: month + 1,
            day: 1,
        }) <= days
    {
        month += 1;
    }
    while month > 1
        && tabular_to_days(HijriDate {
            year,
            month,
            day: 1,
        }) > days
    {
        month -= 1;
    }
    let day = (days
        - tabular_to_days(HijriDate {
            year,
            month,
            day: 1,
        })
        + 1) as u32;
    HijriDate { year, month, day }
}

fn table_total_days() -> i64 {
    UMMALQURA_MONTH_MASKS
        .iter()
        .map(|&m| BASE_LUNAR_YEAR_DAYS + i64::from(m.count_ones()))
        .sum()
}

fn umm_al_qura_from_days(days: i64) -> HijriDate {
    if days < UMMALQURA_EPOCH_DAYS {
        let shift = tabular_year_start_days(UMM_AL_QURA_START_YEAR) - UMMALQURA_EPOCH_DAYS;
        return tabular_from_days(days + shift);
    }
    let mut remaining = days - UMMALQURA_EPOCH_DAYS;
    for (idx, &mask) in UMMALQURA_MONTH_MASKS.iter().enumerate() {
        let year_len = BASE_LUNAR_YEAR_DAYS + i64::from(mask.count_ones());
        if remaining < year_len {
            let year = UMM_AL_QURA_START_YEAR + idx as i64;
            for month in 1..=12_u32 {
                let m_len = if (mask & (1_u16 << (month - 1))) != 0 {
                    30_i64
                } else {
                    29_i64
                };
                if remaining < m_len {
                    return HijriDate {
                        year,
                        month,
                        day: (remaining + 1) as u32,
                    };
                }
                remaining -= m_len;
            }
        }
        remaining -= year_len;
    }
    let table_end = UMMALQURA_EPOCH_DAYS + table_total_days();
    let shift = tabular_year_start_days(UMM_AL_QURA_END_YEAR + 1) - table_end;
    tabular_from_days(days + shift)
}

fn umm_al_qura_to_days(h: HijriDate) -> i64 {
    if h.year < UMM_AL_QURA_START_YEAR {
        let shift = tabular_year_start_days(UMM_AL_QURA_START_YEAR) - UMMALQURA_EPOCH_DAYS;
        return tabular_to_days(h) - shift;
    }
    if h.year > UMM_AL_QURA_END_YEAR {
        let table_end = UMMALQURA_EPOCH_DAYS + table_total_days();
        let shift = tabular_year_start_days(UMM_AL_QURA_END_YEAR + 1) - table_end;
        return tabular_to_days(h) - shift;
    }
    let target_idx = (h.year - UMM_AL_QURA_START_YEAR) as usize;
    let mut days = UMMALQURA_EPOCH_DAYS;
    for &mask in UMMALQURA_MONTH_MASKS.iter().take(target_idx) {
        days += BASE_LUNAR_YEAR_DAYS + i64::from(mask.count_ones());
    }
    if let Some(&mask) = UMMALQURA_MONTH_MASKS.get(target_idx) {
        for month in 1..h.month {
            days += if (mask & (1_u16 << (month - 1))) != 0 {
                30
            } else {
                29
            };
        }
    }
    days + i64::from(h.day) - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_umm_al_qura_pairs() {
        let pairs = [
            ((1937, 3, 14), (1356, 1, 1)),
            ((1979, 11, 21), (1400, 1, 1)),
            ((2024, 3, 11), (1445, 9, 1)),
            ((2024, 4, 10), (1445, 10, 1)),
            ((2025, 3, 1), (1446, 9, 1)),
            ((2025, 3, 30), (1446, 10, 1)),
            ((2026, 2, 18), (1447, 9, 1)),
            ((2026, 3, 20), (1447, 10, 1)),
            ((2026, 5, 27), (1447, 12, 10)),
            ((2026, 6, 16), (1448, 1, 1)),
            ((2026, 12, 18), (1448, 7, 9)),
            ((2027, 2, 8), (1448, 9, 1)),
            ((2077, 11, 16), (1500, 12, 30)),
        ];
        for ((gy, gm, gd), (hy, hm, hd)) in pairs {
            let g = GregorianDate::try_new(gy, gm, gd).unwrap();
            let h = HijriDate::from_gregorian(g, CalcMethod::UmmAlQura, 0);
            assert_eq!(
                (h.year, h.month, h.day),
                (hy, hm, hd),
                "G->H {gy}-{gm}-{gd}"
            );
            assert_eq!(
                h.to_gregorian(CalcMethod::UmmAlQura, 0),
                Some(g),
                "H->G {hy}-{hm}-{hd}"
            );
        }
    }

    #[test]
    fn tabular_leap_cycle_and_round_trip() {
        let expected_leaps = [2, 5, 7, 10, 13, 16, 18, 21, 24, 26, 29];
        let actual: Vec<i64> = (1..=30)
            .filter(|&y| HijriDate::is_tabular_leap_year(y))
            .collect();
        assert_eq!(actual, expected_leaps);
        assert_eq!(
            HijriDate::days_in_month(1445, 12, CalcMethod::TabularCivil),
            30
        );
        assert_eq!(
            HijriDate::days_in_month(1446, 12, CalcMethod::TabularCivil),
            29
        );
        let epoch = GregorianDate::try_new(622, 7, 19).unwrap();
        assert_eq!(
            HijriDate::from_gregorian(epoch, CalcMethod::TabularCivil, 0),
            HijriDate {
                year: 1,
                month: 1,
                day: 1
            }
        );
        assert_eq!(
            HijriDate {
                year: 1,
                month: 1,
                day: 1
            }
            .to_gregorian(CalcMethod::TabularCivil, 0),
            Some(epoch)
        );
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
                    assert_eq!(
                        h.to_gregorian(method, offset),
                        Some(g),
                        "{method:?} off={offset} {g:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn umm_al_qura_boundaries_are_continuous_and_bijective() {
        let before_start = GregorianDate::try_new(1937, 3, 13).unwrap();
        let at_start = GregorianDate::try_new(1937, 3, 14).unwrap();
        let h_before = HijriDate::from_gregorian(before_start, CalcMethod::UmmAlQura, 0);
        let h_start = HijriDate::from_gregorian(at_start, CalcMethod::UmmAlQura, 0);
        assert_eq!(h_before.year, 1355);
        assert_eq!(h_before.month, 12);
        assert_eq!(
            h_before.day,
            HijriDate::days_in_month(1355, 12, CalcMethod::UmmAlQura)
        );
        assert_eq!(
            h_start,
            HijriDate {
                year: 1356,
                month: 1,
                day: 1
            }
        );
        assert_eq!(
            h_before.to_gregorian(CalcMethod::UmmAlQura, 0),
            Some(before_start)
        );

        let at_end = GregorianDate::try_new(2077, 11, 16).unwrap();
        let after_end = GregorianDate::try_new(2077, 11, 17).unwrap();
        let h_end = HijriDate::from_gregorian(at_end, CalcMethod::UmmAlQura, 0);
        let h_after = HijriDate::from_gregorian(after_end, CalcMethod::UmmAlQura, 0);
        assert_eq!(h_end.year, 1500);
        assert_eq!(h_end.month, 12);
        assert_eq!(
            h_end.day,
            HijriDate::days_in_month(1500, 12, CalcMethod::UmmAlQura)
        );
        assert_eq!(
            h_after,
            HijriDate {
                year: 1501,
                month: 1,
                day: 1
            }
        );
        assert_eq!(
            h_after.to_gregorian(CalcMethod::UmmAlQura, 0),
            Some(after_end)
        );
        assert!(HijriDate::used_fallback(
            h_before.year,
            CalcMethod::UmmAlQura
        ));
        assert!(HijriDate::used_fallback(
            h_after.year,
            CalcMethod::UmmAlQura
        ));
        assert!(!HijriDate::used_fallback(
            h_start.year,
            CalcMethod::UmmAlQura
        ));
    }

    #[test]
    fn offset_shifts_date_and_clamps() {
        let g = GregorianDate::try_new(2026, 2, 18).unwrap(); // 1 Ramadan 1447
        assert_eq!(
            HijriDate::from_gregorian(g, CalcMethod::UmmAlQura, 1),
            HijriDate {
                year: 1447,
                month: 9,
                day: 2
            }
        );
        assert_eq!(
            HijriDate::from_gregorian(g, CalcMethod::UmmAlQura, -1),
            HijriDate {
                year: 1447,
                month: 8,
                day: 29
            }
        );
        assert_eq!(
            HijriDate::from_gregorian(g, CalcMethod::UmmAlQura, 99),
            HijriDate::from_gregorian(g, CalcMethod::UmmAlQura, 2)
        );
        assert_eq!(
            HijriDate::from_gregorian(g, CalcMethod::UmmAlQura, -99),
            HijriDate::from_gregorian(g, CalcMethod::UmmAlQura, -2)
        );
    }

    #[test]
    fn gregorian_leap_years_parsing_and_utc_offset() {
        assert!(GregorianDate::is_leap_year(2024));
        assert!(!GregorianDate::is_leap_year(1900));
        assert!(GregorianDate::is_leap_year(2000));
        assert!(GregorianDate::parse_iso("2024-02-29").is_some());
        assert!(GregorianDate::parse_iso("2026-02-29").is_none());
        assert_eq!(
            GregorianDate::parse_iso(" ٢٠٢٦-١٢-١٨ ")
                .map(|d| d.iso())
                .as_deref(),
            Some("2026-12-18")
        );
        assert!(GregorianDate::parse_iso("1800-01-01").is_some());
        assert!(GregorianDate::parse_iso("2026-13-01").is_none());
        assert!(GregorianDate::parse_iso("2026-01-01x").is_none());
        assert!(GregorianDate::parse_iso("").is_none());
        assert!(HijriDate::try_new(0, 1, 1, CalcMethod::UmmAlQura).is_none());
        assert!(HijriDate::try_new(-5, 1, 1, CalcMethod::UmmAlQura).is_none());
        assert!(HijriDate::try_new(1448, 13, 1, CalcMethod::UmmAlQura).is_none());
        assert!(HijriDate::try_new(1448, 1, 31, CalcMethod::UmmAlQura).is_none());
        let far = GregorianDate::try_new(2099, 1, 1).unwrap();
        let h_far = HijriDate::from_gregorian(far, CalcMethod::UmmAlQura, 0);
        assert!(HijriDate::used_fallback(h_far.year, CalcMethod::UmmAlQura));
        assert_eq!(h_far.to_gregorian(CalcMethod::UmmAlQura, 0), Some(far));
        let base_days = GregorianDate::try_new(2026, 12, 18).unwrap().days;
        let late_utc = (base_days * DAY_MS + 23 * 3_600_000) as u64;
        assert_eq!(GregorianDate::from_unix_ms(late_utc, 0).iso(), "2026-12-18");
        assert_eq!(GregorianDate::from_unix_ms(late_utc, 3).iso(), "2026-12-19");
        assert_eq!(
            GregorianDate::from_unix_ms(late_utc, -12).iso(),
            "2026-12-18"
        );
        assert_eq!(
            GregorianDate::try_new(2026, 12, 18).unwrap().weekday_mon0(),
            4
        );
        assert_eq!(
            GregorianDate::try_new(2026, 12, 18)
                .unwrap()
                .weekday_name(true),
            "الجمعة"
        );
    }

    #[test]
    fn digit_conversion_and_formatting() {
        assert_eq!(parse_digits("٢٠٢٦-١٢-١٨"), "2026-12-18");
        assert_eq!(format_digits("1448", true), "١٤٤٨");
        assert_eq!(format_digits("1448", false), "1448");
        let h = HijriDate {
            year: 1448,
            month: 7,
            day: 9,
        };
        assert_eq!(h.format_short(false, false), "9 Rajab");
        assert_eq!(h.format_short(true, true), "٩ رجب");
        assert_eq!(h.format_full(false, false), "9 Rajab 1448 AH");
        assert_eq!(h.format_full(true, false), "9 رجب 1448 هـ");
    }

    #[test]
    fn every_day_in_supported_range_round_trips() {
        let first = GregorianDate::try_new(623, 1, 1).unwrap().days;
        let last = GregorianDate::try_new(2200, 12, 31).unwrap().days;
        for method in [CalcMethod::UmmAlQura, CalcMethod::TabularCivil] {
            for offset in [-2, 0, 2] {
                let mut prev: Option<HijriDate> = None;
                for d in first..=last {
                    let g = GregorianDate::from_days(d);
                    let h = HijriDate::try_from_gregorian(g, method, offset)
                        .unwrap_or_else(|| panic!("{method:?} off={offset} {g:?} out of range"));
                    assert_eq!(
                        h.to_gregorian(method, offset),
                        Some(g),
                        "{method:?} off={offset} {g:?}"
                    );
                    if let Some(p) = prev {
                        let next_day = (h.year, h.month, h.day) == (p.year, p.month, p.day + 1);
                        let next_month = h.day == 1
                            && ((h.year, h.month) == (p.year, p.month + 1)
                                || (h.year == p.year + 1 && h.month == 1 && p.month == 12));
                        assert!(
                            next_day || next_month,
                            "{method:?} off={offset} gap {p:?} -> {h:?}"
                        );
                    }
                    prev = Some(h);
                }
            }
        }
    }

    #[test]
    fn pre_hijri_and_far_future_bounds_stay_consistent() {
        for method in [CalcMethod::UmmAlQura, CalcMethod::TabularCivil] {
            let pre = GregorianDate::try_new(622, 1, 1).unwrap();
            assert_eq!(HijriDate::try_from_gregorian(pre, method, 0), None);
            let epoch = GregorianDate::try_new(622, 7, 19).unwrap();
            assert_eq!(HijriDate::try_from_gregorian(epoch, method, -2), None);
            let y2174 = GregorianDate::try_new(2174, 11, 25).unwrap();
            let h2174 = HijriDate::try_from_gregorian(y2174, method, 0).unwrap();
            assert_eq!(h2174.to_gregorian(method, 0), Some(y2174));
            let y2200 = GregorianDate::try_new(2200, 12, 31).unwrap();
            let h2200 = HijriDate::try_from_gregorian(y2200, method, 2).unwrap();
            assert_eq!(h2200.to_gregorian(method, 2), Some(y2200));
        }
    }
}
