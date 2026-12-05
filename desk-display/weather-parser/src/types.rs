pub const MAX_FORECAST_HOURS: usize = 24;

/// Fixed-capacity hourly forecast data needed by the application.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeatherSnapshot {
    pub start_timestamp_unix: i64,
    pub utc_offset_seconds: i32,
    pub temperature_celsius: [f32; MAX_FORECAST_HOURS],
    pub precipitation_probability_percent: [u8; MAX_FORECAST_HOURS],
    pub precipitation_mm: [f32; MAX_FORECAST_HOURS],
    pub wind_speed_kmh: [f32; MAX_FORECAST_HOURS],
    pub weather_code: [u8; MAX_FORECAST_HOURS],
}

impl WeatherSnapshot {
    pub const fn new(
        start_timestamp_unix: i64,
        temperature_celsius: [f32; MAX_FORECAST_HOURS],
        precipitation_probability_percent: [u8; MAX_FORECAST_HOURS],
        precipitation_mm: [f32; MAX_FORECAST_HOURS],
        wind_speed_kmh: [f32; MAX_FORECAST_HOURS],
        weather_code: [u8; MAX_FORECAST_HOURS],
    ) -> Self {
        Self::new_with_utc_offset(
            start_timestamp_unix,
            0,
            temperature_celsius,
            precipitation_probability_percent,
            precipitation_mm,
            wind_speed_kmh,
            weather_code,
        )
    }

    pub const fn new_with_utc_offset(
        start_timestamp_unix: i64,
        utc_offset_seconds: i32,
        temperature_celsius: [f32; MAX_FORECAST_HOURS],
        precipitation_probability_percent: [u8; MAX_FORECAST_HOURS],
        precipitation_mm: [f32; MAX_FORECAST_HOURS],
        wind_speed_kmh: [f32; MAX_FORECAST_HOURS],
        weather_code: [u8; MAX_FORECAST_HOURS],
    ) -> Self {
        Self {
            start_timestamp_unix,
            utc_offset_seconds,
            temperature_celsius,
            precipitation_probability_percent,
            precipitation_mm,
            wind_speed_kmh,
            weather_code,
        }
    }
}
