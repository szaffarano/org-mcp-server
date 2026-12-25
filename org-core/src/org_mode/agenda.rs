use jiff::civil::{Date, DateTime};
use jiff::tz::TimeZone;
use jiff::{Span, ToSpan, ZonedDateTime};
use orgize::ast::TimeUnit;

use crate::OrgModeError;
use crate::org_mode::{AgendaViewType, OrgMode};

impl OrgMode {
    pub(super) fn next_repetition(
        origin: DateTime,
        value: u32,
        unit: TimeUnit,
        start: Date,
    ) -> Option<Date> {
        if value == 0 {
            return None;
        }
        let span = match unit {
            TimeUnit::Hour => return hourly_repetition(origin, value, start, TimeZone::system()),
            TimeUnit::Day | TimeUnit::Week => {
                let interval =
                    i64::from(value) * if matches!(unit, TimeUnit::Week) { 7 } else { 1 };
                let days = i64::from(origin.date().until(start).ok()?.get_days());
                let count = ((days + interval - 1) / interval).max(1);
                return origin
                    .date()
                    .checked_add(Span::new().try_days(count * interval).ok()?)
                    .ok();
            }
            TimeUnit::Month => Span::new().try_months(value),
            TimeUnit::Year => Span::new().try_years(value),
        }
        .ok()?;
        // Advance one interval at a time to preserve month-end clamping.
        let mut current = origin.date();
        loop {
            let next = current.checked_add(span).ok()?;
            if next <= current {
                return None;
            }
            if next >= start {
                return Some(next);
            }
            current = next;
        }
    }

    pub(crate) fn parse_date_string(date_str: &str, context: &str) -> Result<Date, OrgModeError> {
        Date::strptime("%Y-%m-%d", date_str).map_err(|_| {
            OrgModeError::InvalidAgendaViewType(format!(
                "Invalid {context} '{date_str}', expected YYYY-MM-DD"
            ))
        })
    }
}

// Hourly intervals measure elapsed time, including through clock changes.
fn hourly_repetition(origin: DateTime, hours: u32, start: Date, zone: TimeZone) -> Option<Date> {
    let origin = origin.to_zoned_datetime(zone.clone()).ok()?;
    let boundary = start.at(0, 0, 0, 0).to_zoned_datetime(zone).ok()?;
    let seconds = boundary.timestamp().as_second() - origin.timestamp().as_second();
    let interval = i64::from(hours) * 3600;
    let count = ((seconds + interval - 1) / interval).max(1);
    let span = Span::new().try_hours(count * i64::from(hours)).ok()?;
    let mut occurrence = origin.checked_add(span).ok()?;
    // A rollback just after midnight can put the first candidate back on yesterday.
    while occurrence.date() < start {
        occurrence = occurrence
            .checked_add(Span::new().try_hours(hours).ok()?)
            .ok()?;
    }
    Some(occurrence.date())
}

impl AgendaViewType {
    /// Parse an inclusive range of civil dates without shifting local time gaps.
    pub fn range(start: &str, end: &str) -> Result<Self, OrgModeError> {
        let from = OrgMode::parse_date_string(start, "from date")?;
        let to = OrgMode::parse_date_string(end, "to date")?;
        if from > to {
            return Err(OrgModeError::InvalidAgendaViewType(
                "From date must be before to date".into(),
            ));
        }
        Ok(Self::Custom { from, to })
    }

    pub(super) fn bounds(&self, today: Date) -> (Date, Date) {
        let start = match *self {
            Self::Today => today,
            Self::Day(date) => date,
            Self::CurrentWeek => today - today.weekday().to_monday_zero_offset().days(),
            Self::Week(week) => today.first_of_year() + i64::from(week).weeks(),
            Self::CurrentMonth => today.first_of_month(),
            Self::Month(month) => i8::try_from(month)
                .ok()
                .and_then(|month| Date::new(today.year(), month, 1).ok())
                .unwrap_or_else(|| today.first_of_month()),
            Self::Custom { from, to } => return (from, to),
        };
        let end = match self {
            Self::CurrentWeek | Self::Week(_) => start + 6.days(),
            Self::CurrentMonth | Self::Month(_) => start.last_of_month(),
            _ => start,
        };
        (start, end)
    }

    pub fn start_date(&self) -> Date {
        self.bounds(ZonedDateTime::now().date()).0
    }

    pub fn end_date(&self) -> Date {
        self.bounds(ZonedDateTime::now().date()).1
    }
}

impl TryFrom<&str> for AgendaViewType {
    type Error = OrgModeError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl std::str::FromStr for AgendaViewType {
    type Err = OrgModeError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.is_empty() {
            return Ok(AgendaViewType::default());
        }

        match value {
            "today" => Ok(AgendaViewType::Today),
            "week" => Ok(AgendaViewType::CurrentWeek),
            "month" => Ok(AgendaViewType::CurrentMonth),
            _ => {
                let parts: Vec<&str> = value.split('/').collect();

                match parts.as_slice() {
                    ["day", date_str] => {
                        let parsed_date = OrgMode::parse_date_string(date_str, "date format")?;
                        Ok(AgendaViewType::Day(parsed_date))
                    }
                    ["week", week_str] => {
                        let week_num = week_str.parse::<u8>().map_err(|_| {
                            OrgModeError::InvalidAgendaViewType(format!(
                                "Invalid week number '{}', expected 0-53",
                                week_str
                            ))
                        })?;
                        if week_num > 53 {
                            return Err(OrgModeError::InvalidAgendaViewType(format!(
                                "Week number {} out of range, expected 0-53",
                                week_num
                            )));
                        }
                        Ok(AgendaViewType::Week(week_num))
                    }
                    ["month", month_str] => {
                        let month_num = month_str.parse::<u32>().map_err(|_| {
                            OrgModeError::InvalidAgendaViewType(format!(
                                "Invalid month number '{}', expected 1-12",
                                month_str
                            ))
                        })?;
                        if !(1..=12).contains(&month_num) {
                            return Err(OrgModeError::InvalidAgendaViewType(format!(
                                "Month number {} out of range, expected 1-12",
                                month_num
                            )));
                        }
                        Ok(AgendaViewType::Month(month_num))
                    }
                    ["query", "from", from, "to", to] => Self::range(from, to),
                    _ => Err(OrgModeError::InvalidAgendaViewType(format!(
                        "Unknown agenda view type format: '{}'",
                        value
                    ))),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn calendar_bounds() {
        for (year, last) in [(2024, 29), (2025, 28)] {
            let today = date(year, 1, 31);
            assert_eq!(
                AgendaViewType::Month(2).bounds(today),
                (date(year, 2, 1), date(year, 2, last))
            );
            assert_eq!(
                AgendaViewType::CurrentMonth.bounds(today),
                (date(year, 1, 1), today)
            );
        }
        assert_eq!(
            AgendaViewType::CurrentWeek.bounds(date(2025, 1, 1)),
            (date(2024, 12, 30), date(2025, 1, 5))
        );
    }

    #[test]
    fn invalid_months_fall_back_to_the_current_month() {
        let today = date(2025, 5, 17);
        for month in [0, 13, 258, u32::MAX] {
            assert_eq!(
                AgendaViewType::Month(month).bounds(today),
                (date(2025, 5, 1), date(2025, 5, 31))
            );
        }
    }

    #[test]
    fn hourly_repetition_crosses_midnight_twice_during_rollback() {
        let zone = TimeZone::get("America/Goose_Bay").unwrap();
        let origin = date(2009, 10, 31).at(22, 30, 0, 0);
        let start = date(2009, 11, 1);
        assert_eq!(hourly_repetition(origin, 1, start, zone), Some(start));
    }

    #[test]
    fn calendar_repetitions() {
        let origin = date(2024, 1, 31).at(12, 0, 0, 0);
        for (unit, value, start, expected) in [
            (TimeUnit::Day, 5, origin.date(), date(2024, 2, 5)),
            (TimeUnit::Week, 2, origin.date(), date(2024, 2, 14)),
            (TimeUnit::Week, 2, date(2024, 2, 15), date(2024, 2, 28)),
            (TimeUnit::Month, 1, origin.date(), date(2024, 2, 29)),
            (TimeUnit::Month, 1, date(2024, 3, 1), date(2024, 3, 29)),
            (TimeUnit::Month, 3, date(2025, 1, 1), date(2025, 1, 30)),
            (TimeUnit::Year, 2, origin.date(), date(2026, 1, 31)),
        ] {
            assert_eq!(
                OrgMode::next_repetition(origin, value, unit, start),
                Some(expected)
            );
        }
        let leap = date(2024, 2, 29).at(0, 0, 0, 0);
        assert_eq!(
            OrgMode::next_repetition(leap, 1, TimeUnit::Year, leap.date()),
            Some(date(2025, 2, 28))
        );
    }

    #[test]
    fn hourly_intervals_follow_elapsed_time_across_dst() {
        let zone = TimeZone::get("America/New_York").unwrap();
        let spring = date(2025, 3, 9);
        let fall = date(2025, 11, 2);
        for (day, hours, expected) in [
            (spring, 23, date(2025, 3, 10)),
            (fall, 24, fall),
            (fall, 25, date(2025, 11, 3)),
        ] {
            assert_eq!(
                hourly_repetition(day.at(0, 0, 0, 0), hours, day, zone.clone()),
                Some(expected)
            );
        }
    }

    #[test]
    fn invalid_or_unrepresentable_intervals_have_no_next_occurrence() {
        let origin = date(2020, 1, 1).at(0, 0, 0, 0);
        let start = date(2026, 1, 1);
        for unit in [
            TimeUnit::Hour,
            TimeUnit::Day,
            TimeUnit::Week,
            TimeUnit::Month,
            TimeUnit::Year,
        ] {
            for value in [0, u32::MAX] {
                assert_eq!(OrgMode::next_repetition(origin, value, unit, start), None);
            }
        }
        for years in [9000, 20000] {
            assert_eq!(
                OrgMode::next_repetition(origin, years, TimeUnit::Year, start),
                None
            );
        }
    }
}
