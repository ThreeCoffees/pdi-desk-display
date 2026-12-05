use core::mem::size_of;

use crate::{
    MAX_FORECAST_HOURS, MAX_RESPONSE_BYTES, WeatherParseError, WeatherSnapshot, parse_response,
};

const SUCCESS_RESPONSE: &str = r#"{"latitude":52.512604,"longitude":13.419517,"generationtime_ms":0.1527,"utc_offset_seconds":3600,"timezone":"Europe/Berlin","timezone_abbreviation":"GMT+1","elevation":37.0,"hourly_units":{"time":"unixtime","temperature_2m":"°C","precipitation_probability":"%","precipitation":"mm","wind_speed_10m":"km/h","weather_code":"wmo code"},"hourly":{"time":[1795978800,1795982400,1795986000,1795989600,1795993200,1795996800,1796000400,1796004000,1796007600,1796011200,1796014800,1796018400,1796022000,1796025600,1796029200,1796032800,1796036400,1796040000,1796043600,1796047200,1796050800,1796054400,1796058000,1796061600],"temperature_2m":[-1.1,-1.1,-1.1,-1.2,-1.2,-1.1,-1.0,-0.9,-0.9,-1.0,-1.2,-1.4,-1.5,-1.5,-1.2,-0.6,0.2,0.9,1.3,1.5,1.4,1.3,1.2,1.1],"precipitation_probability":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"precipitation":[0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00,0.00],"wind_speed_10m":[14.0,14.7,12.7,11.6,12.7,10.1,10.5,9.2,8.9,8.8,7.6,8.0,7.5,7.3,6.2,6.9,6.5,5.8,6.3,5.7,5.4,5.6,5.2,5.6],"weather_code":[3,3,3,3,3,3,3,3,2,3,3,3,3,3,2,1,2,2,3,3,3,3,3,61]}}"#;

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

#[test]
fn parses_a_complete_24_hour_open_meteo_response() {
    assert!(SUCCESS_RESPONSE.len() <= MAX_RESPONSE_BYTES);

    let snapshot = parse_response(SUCCESS_RESPONSE.as_bytes()).unwrap();

    assert_eq!(snapshot.start_timestamp_unix, 1_795_978_800);
    assert_eq!(snapshot.utc_offset_seconds, 3600);
    assert_eq!(snapshot.temperature_celsius[0], -1.1);
    assert_eq!(snapshot.temperature_celsius[23], 1.1);
    assert_eq!(
        snapshot.precipitation_probability_percent,
        [0; MAX_FORECAST_HOURS]
    );
    assert_eq!(snapshot.precipitation_mm[0], 0.0);
    assert_eq!(snapshot.wind_speed_kmh[0], 14.0);
    assert_eq!(snapshot.weather_code[23], 61);
}

#[test]
fn rejects_api_error_malformed_and_truncated_json() {
    assert_eq!(
        parse_response(br#"{"error":true,"reason":"invalid parameter"}"#),
        Err(WeatherParseError::InvalidJson)
    );
    assert_eq!(
        parse_response(b"{not json}"),
        Err(WeatherParseError::InvalidJson)
    );
    assert_eq!(
        parse_response(&SUCCESS_RESPONSE.as_bytes()[..SUCCESS_RESPONSE.len() - 1]),
        Err(WeatherParseError::InvalidJson)
    );
}

#[test]
fn rejects_missing_fields_and_mismatched_array_lengths() {
    let missing_field = SUCCESS_RESPONSE.replace("\"elevation\":37.0,", "");
    assert_eq!(
        parse_response(missing_field.as_bytes()),
        Err(WeatherParseError::InvalidJson)
    );

    let mismatched_times = SUCCESS_RESPONSE.replacen("1795982400,", "", 1);
    assert_eq!(
        parse_response(mismatched_times.as_bytes()),
        Err(WeatherParseError::InvalidJson)
    );
}

#[test]
fn rejects_unexpected_units_and_non_hourly_timestamps() {
    let wrong_units =
        SUCCESS_RESPONSE.replace("\"wind_speed_10m\":\"km/h\"", "\"wind_speed_10m\":\"m/s\"");
    assert_eq!(
        parse_response(wrong_units.as_bytes()),
        Err(WeatherParseError::InvalidUnits)
    );

    let invalid_timestamps = SUCCESS_RESPONSE.replacen("1795982400", "1795982401", 1);
    assert_eq!(
        parse_response(invalid_timestamps.as_bytes()),
        Err(WeatherParseError::InvalidTimestamps)
    );
}

#[test]
fn rejects_out_of_range_values() {
    let invalid_probability = SUCCESS_RESPONSE.replace(
        "\"precipitation_probability\":[0,",
        "\"precipitation_probability\":[101,",
    );
    assert_eq!(
        parse_response(invalid_probability.as_bytes()),
        Err(WeatherParseError::InvalidValues)
    );

    let negative_precipitation =
        SUCCESS_RESPONSE.replace("\"precipitation\":[0.00", "\"precipitation\":[-0.01");
    assert_eq!(
        parse_response(negative_precipitation.as_bytes()),
        Err(WeatherParseError::InvalidValues)
    );

    let unsupported_code = SUCCESS_RESPONSE.replace("\"weather_code\":[3,", "\"weather_code\":[4,");
    assert_eq!(
        parse_response(unsupported_code.as_bytes()),
        Err(WeatherParseError::InvalidValues)
    );
}

#[test]
fn rejects_trailing_data_and_oversized_input() {
    let trailing_data = [SUCCESS_RESPONSE.as_bytes(), b" {}"].concat();
    assert_eq!(
        parse_response(&trailing_data),
        Err(WeatherParseError::InvalidJson)
    );

    let oversized = [b' '; MAX_RESPONSE_BYTES + 1];
    assert_eq!(
        parse_response(&oversized),
        Err(WeatherParseError::ResponseTooLarge)
    );
}
