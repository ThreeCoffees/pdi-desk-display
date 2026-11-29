use core::mem::size_of;

use crate::{MAX_FORECAST_HOURS, WeatherSnapshot};

#[test]
fn snapshot_has_a_fixed_24_hour_shape_and_compact_size() {
    let snapshot = WeatherSnapshot::new(
        1_700_000_000,
        [12.5; MAX_FORECAST_HOURS],
        [40; MAX_FORECAST_HOURS],
        [0.2; MAX_FORECAST_HOURS],
        [8.0; MAX_FORECAST_HOURS],
        [3; MAX_FORECAST_HOURS],
    );

    assert_eq!(MAX_FORECAST_HOURS, 24);
    assert_eq!(snapshot.start_timestamp_unix, 1_700_000_000);
    assert_eq!(snapshot.temperature_celsius.len(), 24);
    assert_eq!(snapshot.temperature_celsius[0], 12.5);
    assert_eq!(snapshot.precipitation_probability_percent[23], 40);
    assert_eq!(snapshot.precipitation_mm[0], 0.2);
    assert_eq!(snapshot.wind_speed_kmh[23], 8.0);
    assert_eq!(snapshot.weather_code[0], 3);
    assert!(size_of::<WeatherSnapshot>() <= 400);
}
