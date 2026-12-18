//! Annual Islamic events, next-occurrence resolution, countdown, and sorting.

use crate::calendar::{CalcMethod, GregorianDate, HijriDate};

/// The 9 major annual Islamic observances supported by the plugin.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum IslamicEvent {
    IslamicNewYear,
    Ashura,
    Mawlid,
    IsraMiraj,
    Ramadan,
    LaylatAlQadr,
    EidAlFitr,
    DayOfArafah,
    EidAlAdha,
}

impl IslamicEvent {
    /// All 9 events in Hijri calendar order.
    pub const ALL: [IslamicEvent; 9] = [
        Self::IslamicNewYear,
        Self::Ashura,
        Self::Mawlid,
        Self::IsraMiraj,
        Self::Ramadan,
        Self::LaylatAlQadr,
        Self::EidAlFitr,
        Self::DayOfArafah,
        Self::EidAlAdha,
    ];

    /// `(month, day)` in the Hijri calendar (1-based).
    pub const fn hijri_month_day(self) -> (u32, u32) {
        match self {
            Self::IslamicNewYear => (1, 1),
            Self::Ashura => (1, 10),
            Self::Mawlid => (3, 12),
            Self::IsraMiraj => (7, 27),
            Self::Ramadan => (9, 1),
            Self::LaylatAlQadr => (9, 27),
            Self::EidAlFitr => (10, 1),
            Self::DayOfArafah => (12, 9),
            Self::EidAlAdha => (12, 10),
        }
    }

    /// Non-core observances controlled by `show_optional_events`.
    pub const fn is_optional(self) -> bool {
        matches!(self, Self::Ashura | Self::Mawlid | Self::IsraMiraj)
    }

    /// Localized display name (`ar` / `en`).
    pub const fn name(self, arabic: bool) -> &'static str {
        match (self, arabic) {
            (Self::IslamicNewYear, false) => "Islamic New Year",
            (Self::IslamicNewYear, true) => "رأس السنة الهجرية",
            (Self::Ashura, false) => "Ashura",
            (Self::Ashura, true) => "يوم عاشوراء",
            (Self::Mawlid, false) => "Mawlid al-Nabi",
            (Self::Mawlid, true) => "المولد النبوي",
            (Self::IsraMiraj, false) => "Isra' and Mi'raj",
            (Self::IsraMiraj, true) => "الإسراء والمعراج",
            (Self::Ramadan, false) => "Ramadan",
            (Self::Ramadan, true) => "رمضان",
            (Self::LaylatAlQadr, false) => "Laylat al-Qadr",
            (Self::LaylatAlQadr, true) => "ليلة القدر",
            (Self::EidAlFitr, false) => "Eid al-Fitr",
            (Self::EidAlFitr, true) => "عيد الفطر",
            (Self::DayOfArafah, false) => "Day of Arafah",
            (Self::DayOfArafah, true) => "يوم عرفة",
            (Self::EidAlAdha, false) => "Eid al-Adha",
            (Self::EidAlAdha, true) => "عيد الأضحى",
        }
    }

    /// Verified Mandara bundled icon name for this event.
    pub const fn icon(self) -> &'static str {
        match self {
            Self::IslamicNewYear => "calendar",
            Self::Ashura => "bookmark",
            Self::Mawlid => "sun",
            Self::IsraMiraj => "moon",
            Self::Ramadan => "moon",
            Self::LaylatAlQadr => "sunset",
            Self::EidAlFitr => "sun",
            Self::DayOfArafah => "sun",
            Self::EidAlAdha => "calendar",
        }
    }
}

/// The resolved next occurrence of an annual Islamic event relative to today.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EventOccurrence {
    pub event: IslamicEvent,
    pub hijri: HijriDate,
    pub gregorian: GregorianDate,
    pub days_until: i64,
}

fn event_on_year(
    event: IslamicEvent,
    year: i64,
    method: CalcMethod,
    offset_days: i32,
) -> Option<(HijriDate, GregorianDate)> {
    let (month, raw_day) = event.hijri_month_day();
    let max_day = HijriDate::days_in_month(year, month, method);
    if max_day == 0 {
        return None;
    }
    let hijri = HijriDate {
        year,
        month,
        day: raw_day.min(max_day),
    };
    let gregorian = hijri.to_gregorian(method, offset_days)?;
    Some((hijri, gregorian))
}

/// Computes and sorts upcoming Islamic events from nearest to farthest.
pub fn upcoming_events(
    today: GregorianDate,
    method: CalcMethod,
    offset_days: i32,
    include_optional: bool,
) -> Vec<EventOccurrence> {
    let today_h = HijriDate::from_gregorian(today, method, offset_days);
    let mut out = Vec::with_capacity(IslamicEvent::ALL.len());
    for event in IslamicEvent::ALL {
        if !include_optional && event.is_optional() {
            continue;
        }
        let candidate = match event_on_year(event, today_h.year, method, offset_days) {
            Some((h, g)) if g.days >= today.days => Some((h, g)),
            _ => event_on_year(event, today_h.year + 1, method, offset_days),
        };
        if let Some((hijri, gregorian)) = candidate {
            out.push(EventOccurrence {
                event,
                hijri,
                gregorian,
                days_until: gregorian.days - today.days,
            });
        }
    }
    out.sort_by_key(|o| (o.days_until, o.event.hijri_month_day()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_9_events_present_and_optional_filter_works() {
        let today = GregorianDate::try_new(2026, 12, 18).unwrap();
        let all = upcoming_events(today, CalcMethod::UmmAlQura, 0, true);
        assert_eq!(all.len(), 9);

        let core = upcoming_events(today, CalcMethod::UmmAlQura, 0, false);
        assert_eq!(core.len(), 6);
        for opt in [
            IslamicEvent::Ashura,
            IslamicEvent::Mawlid,
            IslamicEvent::IsraMiraj,
        ] {
            assert!(all.iter().any(|o| o.event == opt), "missing {opt:?} in all");
            assert!(
                !core.iter().any(|o| o.event == opt),
                "unexpected {opt:?} in core"
            );
        }
    }

    #[test]
    fn events_sorted_chronologically_and_next_is_isra_on_2026_12_18() {
        let today = GregorianDate::try_new(2026, 12, 18).unwrap();
        let list = upcoming_events(today, CalcMethod::UmmAlQura, 0, true);
        assert_eq!(list[0].event, IslamicEvent::IsraMiraj);
        assert_eq!(
            (list[0].hijri.year, list[0].hijri.month, list[0].hijri.day),
            (1448, 7, 27)
        );
        assert_eq!(list[0].gregorian.iso(), "2027-01-05");
        assert_eq!(list[0].days_until, 18);

        assert_eq!(list[1].event, IslamicEvent::Ramadan);
        assert_eq!(
            (list[1].hijri.year, list[1].hijri.month, list[1].hijri.day),
            (1448, 9, 1)
        );
        assert_eq!(list[1].gregorian.iso(), "2027-02-08");
        assert_eq!(list[1].days_until, 52);

        let order: Vec<IslamicEvent> = list.iter().map(|o| o.event).collect();
        assert_eq!(
            order,
            vec![
                IslamicEvent::IsraMiraj,
                IslamicEvent::Ramadan,
                IslamicEvent::LaylatAlQadr,
                IslamicEvent::EidAlFitr,
                IslamicEvent::DayOfArafah,
                IslamicEvent::EidAlAdha,
                IslamicEvent::IslamicNewYear,
                IslamicEvent::Ashura,
                IslamicEvent::Mawlid,
            ]
        );
        for pair in list.windows(2) {
            assert!(pair[0].days_until >= 0);
            assert!(pair[0].days_until <= pair[1].days_until);
        }
    }

    #[test]
    fn event_on_today_reports_zero_days_until() {
        let today = GregorianDate::try_new(2026, 2, 18).unwrap();
        let list = upcoming_events(today, CalcMethod::UmmAlQura, 0, true);
        assert_eq!(list[0].event, IslamicEvent::Ramadan);
        assert_eq!(list[0].days_until, 0);
        assert_eq!(list[0].gregorian, today);
    }

    #[test]
    fn offset_shifts_event_boundary_to_today() {
        let feb_17 = GregorianDate::try_new(2026, 2, 17).unwrap();
        let plus_one = upcoming_events(feb_17, CalcMethod::UmmAlQura, 1, true);
        assert_eq!(plus_one[0].event, IslamicEvent::Ramadan);
        assert_eq!(plus_one[0].days_until, 0);

        let feb_18 = GregorianDate::try_new(2026, 2, 18).unwrap();
        let minus_one = upcoming_events(feb_18, CalcMethod::UmmAlQura, -1, true);
        assert_eq!(minus_one[0].event, IslamicEvent::Ramadan);
        assert_eq!(minus_one[0].days_until, 1);
    }

    #[test]
    fn wraps_across_hijri_year_boundary() {
        let last_day = GregorianDate::try_new(2026, 6, 15).unwrap();
        let list = upcoming_events(last_day, CalcMethod::UmmAlQura, 0, true);
        assert_eq!(list[0].event, IslamicEvent::IslamicNewYear);
        assert_eq!(list[0].hijri.year, 1448);
        assert_eq!(list[0].gregorian.iso(), "2026-06-16");
        assert_eq!(list[0].days_until, 1);

        let adha = list
            .iter()
            .find(|o| o.event == IslamicEvent::EidAlAdha)
            .unwrap();
        assert_eq!(adha.hijri.year, 1448);
        assert_eq!(adha.gregorian.iso(), "2027-05-16");
    }
}
