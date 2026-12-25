//! Date placeholder replacement utilities for test fixtures.
//!
//! This module provides functions to replace date placeholders in org-mode test fixtures
//! with actual dates, allowing tests to work with dynamic dates relative to the test execution time.

use jiff::ToSpan;
use jiff::civil::Date;
use once_cell::sync::Lazy;
use regex::Regex;

static DATE_PLACEHOLDER_REGEX: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"<(@[A-Z_+\-0-9]+@)\s+[A-Za-z]{3}(\s+\d{1,2}:\d{2})?>").unwrap());

/// Format a date in org-mode format: <YYYY-MM-DD DayOfWeek>
pub fn format_org_date(date: Date, include_time: Option<&str>) -> String {
    let day_name = date.strftime("%a");

    if let Some(time) = include_time {
        format!("<{} {} {}>", date.strftime("%Y-%m-%d"), day_name, time)
    } else {
        format!("<{} {}>", date.strftime("%Y-%m-%d"), day_name)
    }
}

/// Get the start of the current week (Monday)
pub fn week_start(base_date: Date) -> Date {
    let weekday = base_date.weekday().to_monday_zero_offset();
    base_date
        .checked_sub((weekday as i64).days())
        .unwrap_or(base_date)
}

/// Get the end of the current week (Sunday)
pub fn week_end(base_date: Date) -> Date {
    let weekday = base_date.weekday().to_monday_zero_offset();
    let days_until_sunday = 6 - weekday;
    base_date
        .checked_add((days_until_sunday as i64).days())
        .unwrap_or(base_date)
}

/// Replace date placeholders in content with actual dates relative to base_date
///
/// Supported placeholders:
/// - `@TODAY@` - Current date
/// - `@TODAY+N@` - N days from today (e.g., `@TODAY+7@`)
/// - `@TODAY-N@` - N days before today (e.g., `@TODAY-1@`)
/// - `@WEEK_START@` - Start of current week (Monday)
/// - `@WEEK_END@` - End of current week (Sunday)
///
/// The placeholder should be in an org-mode timestamp, optionally with time:
/// - `<@TODAY@ Mon>` → `<2025-11-02 Sat>`
/// - `<@TODAY+1@ Tue 10:00>` → `<2025-11-03 Sun 10:00>`
pub fn replace_dates_in_content(content: &str, base_date: Date) -> String {
    // Regex to match org-mode timestamps with placeholders
    // Matches: <@PLACEHOLDER@ [DayOfWeek] [Time]>
    // let re = Regex::new(r"<(@[A-Z_+\-0-9]+@)\s+[A-Za-z]{3}(\s+\d{1,2}:\d{2})?>").unwrap();
    DATE_PLACEHOLDER_REGEX
        .replace_all(content, |caps: &regex::Captures| {
            let placeholder = &caps[1];
            let time = caps.get(2).map(|m| m.as_str().trim());

            let date = parse_placeholder(placeholder, base_date);
            format_org_date(date, time)
        })
        .to_string()
}

/// Parse a placeholder string to get the corresponding date
fn parse_placeholder(placeholder: &str, base_date: Date) -> Date {
    match placeholder {
        "@TODAY@" => base_date,
        "@WEEK_START@" => week_start(base_date),
        "@WEEK_END@" => week_end(base_date),
        _ if placeholder.starts_with("@TODAY+") && placeholder.ends_with('@') => {
            // Extract the number from @TODAY+N@
            let num_str = &placeholder[7..placeholder.len() - 1];
            if let Ok(days) = num_str.parse::<u64>() {
                base_date
                    .checked_add((days as i64).days())
                    .unwrap_or(base_date)
            } else {
                base_date
            }
        }
        _ if placeholder.starts_with("@TODAY-") && placeholder.ends_with('@') => {
            // Extract the number from @TODAY-N@
            let num_str = &placeholder[7..placeholder.len() - 1];
            if let Ok(days) = num_str.parse::<u64>() {
                base_date
                    .checked_sub((days as i64).days())
                    .unwrap_or(base_date)
            } else {
                base_date
            }
        }
        _ => base_date, // Unknown placeholder, return base_date
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn week_placeholders_cross_the_year_boundary() {
        let base = Date::new(2025, 1, 1).unwrap();
        assert_eq!(
            replace_dates_in_content("<@WEEK_START@ Mon>--<@WEEK_END@ Sun>", base),
            "<2024-12-30 Mon>--<2025-01-05 Sun>"
        );
    }

    #[test]
    fn test_format_org_date_without_time() {
        let date = Date::new(2025, 11, 2).unwrap();
        let formatted = format_org_date(date, None);
        assert_eq!(formatted, "<2025-11-02 Sun>");
    }

    #[test]
    fn test_format_org_date_with_time() {
        let date = Date::new(2025, 11, 2).unwrap();
        let formatted = format_org_date(date, Some("10:00"));
        assert_eq!(formatted, "<2025-11-02 Sun 10:00>");
    }

    #[test]
    fn test_replace_dates_today() {
        let base = Date::new(2025, 11, 2).unwrap();
        let content = "* TODO Task\nSCHEDULED: <@TODAY@ Sun>";
        let result = replace_dates_in_content(content, base);
        assert!(result.contains("<2025-11-02 Sun>"));
    }

    #[test]
    fn test_replace_dates_today_plus() {
        let base = Date::new(2025, 11, 2).unwrap();
        let content = "* TODO Task\nDEADLINE: <@TODAY+7@ Sun>";
        let result = replace_dates_in_content(content, base);
        assert!(result.contains("<2025-11-09 Sun>"));
    }

    #[test]
    fn test_replace_dates_with_time() {
        let base = Date::new(2025, 11, 2).unwrap();
        let content = "* TODO Meeting\nSCHEDULED: <@TODAY@ Sun 10:00>";
        let result = replace_dates_in_content(content, base);
        assert!(result.contains("<2025-11-02 Sun 10:00>"));
    }
}
