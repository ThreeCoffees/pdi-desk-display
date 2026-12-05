use core::fmt::Write as _;

use heapless::String;
use weather_parser::MAX_FORECAST_HOURS;

const CURRENT_FORECAST_HOUR_OFFSET_SECONDS: i64 = 3 * 3600;

pub(crate) struct ForecastTime {
    date: String<16>,
    start_hour: u8,
}

impl ForecastTime {
    pub(crate) fn new(start_timestamp_unix: i64, utc_offset_seconds: i32) -> Self {
        Self {
            date: format_forecast_date(start_timestamp_unix, utc_offset_seconds),
            start_hour: forecast_start_hour(start_timestamp_unix, utc_offset_seconds),
        }
    }

    pub(crate) fn date(&self) -> &str {
        self.date.as_str()
    }

    pub(crate) fn hour_label(&self, index: usize) -> String<2> {
        hour_label(self.start_hour, index)
    }
}

pub(crate) fn forecast_start_hour(timestamp_unix: i64, utc_offset_seconds: i32) -> u8 {
    timestamp_unix
        .saturating_add(i64::from(utc_offset_seconds))
        .div_euclid(3600)
        .rem_euclid(24) as u8
}

pub(crate) fn format_forecast_date(
    start_timestamp_unix: i64,
    utc_offset_seconds: i32,
) -> String<16> {
    // The first hourly record may fall on the previous local day, so the header follows forecast hour three.
    let current_hour_timestamp =
        start_timestamp_unix.saturating_add(CURRENT_FORECAST_HOUR_OFFSET_SECONDS);
    let local_timestamp = current_hour_timestamp.saturating_add(i64::from(utc_offset_seconds));
    format_utc_date(local_timestamp)
}

pub(crate) fn hour_label(start_hour: u8, index: usize) -> String<2> {
    let hour = (usize::from(start_hour) + index % MAX_FORECAST_HOURS) % MAX_FORECAST_HOURS;
    let mut label = String::new();
    let _ = label.write_fmt(core::format_args!("{hour}"));
    label
}

pub(crate) fn format_utc_date(timestamp_unix: i64) -> String<16> {
    let days_since_epoch = timestamp_unix.div_euclid(86_400);
    let (year, month, day) = civil_date_from_days(days_since_epoch);
    let mut label = String::new();
    if (0..=9999).contains(&year) {
        let _ = label.write_fmt(core::format_args!("{year:04}-{month:02}-{day:02}"));
    } else {
        let _ = label.push_str("DATE UNAVAILABLE");
    }
    label
}

fn civil_date_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let shifted_days = days_since_epoch + 719_468;
    let era = shifted_days.div_euclid(146_097);
    let day_of_era = shifted_days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    let year = year_of_era + era * 400 + if month <= 2 { 1 } else { 0 };
    (year, month as u32, day as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_utc_offsets_and_wraps_hours_at_midnight() {
        assert_eq!(forecast_start_hour(0, 3 * 3600), 3);
        assert_eq!(forecast_start_hour(21 * 3600, 3 * 3600), 0);
        assert_eq!(forecast_start_hour(0, -3600), 23);
        assert_eq!(forecast_start_hour(-1, 0), 23);
        assert_eq!(hour_label(23, 1).as_str(), "0");
    }

    #[test]
    fn formats_leap_days_midnight_transitions_and_negative_timestamps() {
        assert_eq!(format_utc_date(1_709_164_800).as_str(), "2024-02-29");
        assert_eq!(format_utc_date(1_709_164_799).as_str(), "2024-02-28");
        assert_eq!(format_utc_date(-1).as_str(), "1969-12-31");
        assert_eq!(format_utc_date(i64::MAX).as_str(), "DATE UNAVAILABLE");
    }

    #[test]
    fn forecast_date_uses_local_date_at_the_third_forecast_hour() {
        let start_timestamp = 1_709_164_800 - 4 * 3600;

        assert_eq!(
            format_forecast_date(start_timestamp, 3600).as_str(),
            "2024-02-29"
        );
        assert_eq!(
            format_forecast_date(start_timestamp, 0).as_str(),
            "2024-02-28"
        );
    }
}
