use serde::Deserialize;

use crate::{MAX_FORECAST_HOURS, WeatherSnapshot};

pub const MAX_RESPONSE_BYTES: usize = 2048;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeatherParseError {
    ResponseTooLarge,
    InvalidJson,
    InvalidUnits,
    InvalidTimestamps,
    InvalidValues,
}

#[derive(Deserialize)]
struct OpenMeteoResponse<'a> {
    latitude: f32,
    longitude: f32,
    generationtime_ms: f32,
    utc_offset_seconds: i32,
    #[serde(borrow)]
    timezone: &'a str,
    #[serde(borrow)]
    timezone_abbreviation: &'a str,
    elevation: f32,
    hourly_units: HourlyUnits<'a>,
    hourly: HourlyForecast,
}

#[derive(Deserialize)]
struct HourlyUnits<'a> {
    #[serde(borrow)]
    time: &'a str,
    #[serde(borrow)]
    temperature_2m: &'a str,
    #[serde(borrow)]
    precipitation_probability: &'a str,
    #[serde(borrow)]
    precipitation: &'a str,
    #[serde(borrow)]
    wind_speed_10m: &'a str,
    #[serde(borrow)]
    weather_code: &'a str,
}

#[derive(Deserialize)]
struct HourlyForecast {
    time: [i64; MAX_FORECAST_HOURS],
    temperature_2m: [f32; MAX_FORECAST_HOURS],
    precipitation_probability: [u8; MAX_FORECAST_HOURS],
    precipitation: [f32; MAX_FORECAST_HOURS],
    wind_speed_10m: [f32; MAX_FORECAST_HOURS],
    weather_code: [u8; MAX_FORECAST_HOURS],
}

/// Parses and validates a bounded 24-hour Open-Meteo forecast response.
pub fn parse_response(body: &[u8]) -> Result<WeatherSnapshot, WeatherParseError> {
    if body.len() > MAX_RESPONSE_BYTES {
        return Err(WeatherParseError::ResponseTooLarge);
    }

    let (response, _) = serde_json_core::from_slice::<OpenMeteoResponse<'_>>(body)
        .map_err(|_| WeatherParseError::InvalidJson)?;

    if !valid_units(&response.hourly_units) {
        return Err(WeatherParseError::InvalidUnits);
    }
    if !valid_metadata(&response) {
        return Err(WeatherParseError::InvalidValues);
    }

    let hourly = response.hourly;
    if !hourly
        .time
        .windows(2)
        .all(|pair| pair[0].checked_add(3600) == Some(pair[1]))
    {
        return Err(WeatherParseError::InvalidTimestamps);
    }

    if hourly.temperature_2m.iter().any(|value| !value.is_finite())
        || hourly
            .precipitation
            .iter()
            .any(|value| !value.is_finite() || *value < 0.0)
        || hourly
            .wind_speed_10m
            .iter()
            .any(|value| !value.is_finite() || *value < 0.0)
        || hourly
            .precipitation_probability
            .iter()
            .any(|value| *value > 100)
        || hourly
            .weather_code
            .iter()
            .any(|value| !valid_weather_code(*value))
    {
        return Err(WeatherParseError::InvalidValues);
    }

    let start_timestamp_unix = hourly.time[0];
    Ok(WeatherSnapshot::new_with_utc_offset(
        start_timestamp_unix,
        response.utc_offset_seconds,
        hourly.temperature_2m,
        hourly.precipitation_probability,
        hourly.precipitation,
        hourly.wind_speed_10m,
        hourly.weather_code,
    ))
}

fn valid_units(units: &HourlyUnits<'_>) -> bool {
    units.time == "unixtime"
        && units.temperature_2m == "°C"
        && units.precipitation_probability == "%"
        && units.precipitation == "mm"
        && units.wind_speed_10m == "km/h"
        && units.weather_code == "wmo code"
}

fn valid_metadata(response: &OpenMeteoResponse<'_>) -> bool {
    response.latitude.is_finite()
        && (-90.0..=90.0).contains(&response.latitude)
        && response.longitude.is_finite()
        && (-180.0..=180.0).contains(&response.longitude)
        && response.generationtime_ms.is_finite()
        && response.generationtime_ms >= 0.0
        && (-86_400..=86_400).contains(&response.utc_offset_seconds)
        && !response.timezone.is_empty()
        && !response.timezone_abbreviation.is_empty()
        && response.elevation.is_finite()
}

#[rustfmt::skip]
fn valid_weather_code(code: u8) -> bool {
    matches!(
        code,
        0 | 1 | 2 | 3 
        | 45 | 48 
        | 51 | 53 | 55 | 56 | 57 
        | 61 | 63 | 65 | 66 | 67 
        | 71 | 73 | 75 | 77 
        | 80 | 81 | 82 | 85 | 86 
        | 95 | 96 | 99
    )
}
