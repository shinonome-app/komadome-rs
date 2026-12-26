//! Dates: the one place that reads and writes them as text.
//!
//! A date is a [`time::Date`] (a calendar day, no time zone), which is also what sqlx reads a
//! `DATE` column as. The exported data and the CSV files hold dates as `YYYY-MM-DD` text, and
//! the functions here are how that text is read and written, so that every caller agrees.

use time::macros::format_description;
use time::{Date, PrimitiveDateTime};

/// Reads `YYYY-MM-DD`. Space around the date is ignored, and a month or day of one digit
/// (`2026-6-5`) is read too.
pub fn parse(text: &str) -> Result<Date, time::error::Parse> {
    Date::parse(
        text.trim(),
        format_description!("[year]-[month padding:none]-[day padding:none]"),
    )
}

/// `YYYY-MM-DD`.
pub fn iso(date: Date) -> String {
    separated(date, '-')
}

/// `YYYY.MM.DD`, as the pages show a date.
pub fn dotted(date: Date) -> String {
    separated(date, '.')
}

/// `YYYY-MM-DD HH:MM:SS`.
pub fn iso_seconds(at: PrimitiveDateTime) -> String {
    format!(
        "{} {:02}:{:02}:{:02}",
        iso(at.date()),
        at.hour(),
        at.minute(),
        at.second()
    )
}

/// The month as a number, 1 to 12. (`Date::month` is a name: printed, it is `June`, not `6`.)
pub fn month_number(date: Date) -> u8 {
    u8::from(date.month())
}

/// Today in the time zone of the system.
pub fn today() -> Date {
    time::OffsetDateTime::now_local()
        .expect("the system's time zone offset can be read (or give the date with --date)")
        .date()
}

/// The day of a year, month and day known to be one, for tests.
#[cfg(test)]
pub fn ymd(year: i32, month: u8, day: u8) -> Date {
    let month = time::Month::try_from(month).expect("a month from 1 to 12");
    Date::from_calendar_date(year, month, day).expect("a day of that month")
}

fn separated(date: Date, separator: char) -> String {
    format!(
        "{:04}{separator}{:02}{separator}{:02}",
        date.year(),
        month_number(date),
        date.day()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_is_written_as_it_is_read() {
        let date = ymd(2026, 6, 5);
        assert_eq!(parse("2026-06-05").ok(), Some(date));
        assert_eq!(iso(date), "2026-06-05");
        assert_eq!(dotted(date), "2026.06.05");
        // `to_string` is what the export writes into the data files.
        assert_eq!(date.to_string(), "2026-06-05");
        assert_eq!(parse(&date.to_string()).ok(), Some(date));
    }

    #[test]
    fn a_date_is_read_with_space_around_it_and_without_leading_zeros() {
        let date = ymd(2026, 6, 5);
        assert_eq!(parse(" 2026-06-05\n").ok(), Some(date));
        assert_eq!(parse("2026-6-5").ok(), Some(date));
    }

    #[test]
    fn what_is_not_a_date_is_refused() {
        for text in [
            "",
            "2026-06",
            "2025-02-29",
            "2026-13-01",
            "2026/06/05",
            "20260605",
            "2026-06-05x",
        ] {
            assert!(parse(text).is_err(), "{text:?} was read as a date");
        }
    }

    #[test]
    fn a_time_of_day_is_written_with_two_digits_each() {
        let at = PrimitiveDateTime::new(ymd(2026, 1, 2), time::macros::time!(3:04:05));
        assert_eq!(iso_seconds(at), "2026-01-02 03:04:05");
    }

    /// The test harness runs tests on several threads, which is where reading the system's
    /// offset is refused on some systems.
    #[test]
    fn today_is_read_from_a_second_thread_too() {
        let here = today();
        let there = std::thread::spawn(today).join().expect("the thread ran");
        // The two calls may be on either side of midnight.
        assert!((there - here).whole_days().abs() <= 1);
    }
}
