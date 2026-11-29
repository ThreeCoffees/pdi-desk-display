#![cfg_attr(not(test), no_std)]

pub mod parser;
pub mod types;

pub use parser::{MAX_RESPONSE_BYTES, WeatherParseError, parse_response};
pub use types::{MAX_FORECAST_HOURS, WeatherSnapshot};

#[cfg(test)]
mod tests;

#[cfg(test)]
extern crate std;
