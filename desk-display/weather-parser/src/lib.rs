#![cfg_attr(not(test), no_std)]

pub mod types;

pub use types::{MAX_FORECAST_HOURS, WeatherSnapshot};

#[cfg(test)]
mod tests;

#[cfg(test)]
extern crate std;
