use core::cell::RefCell;

use embassy_sync::blocking_mutex::{Mutex, raw::CriticalSectionRawMutex};

pub use desk_display_core::settings::weather::{WeatherLocation, WeatherLocationError};

static WEATHER_LOCATION: Mutex<CriticalSectionRawMutex, RefCell<WeatherLocation>> =
    Mutex::new(RefCell::new(WeatherLocation::BERLIN));

/// Runtime access to the configured weather location.
#[derive(Clone, Copy, Default)]
pub struct WeatherSettings;

/// Global settings handle used by runtime weather services.
pub static WEATHER_SETTINGS: WeatherSettings = WeatherSettings;

impl WeatherSettings {
    /// Replaces the in-memory location used by weather requests.
    pub fn save_location(&self, location: WeatherLocation) {
        WEATHER_LOCATION.lock(|current| {
            *current.borrow_mut() = location;
        });
    }

    /// Returns the currently configured location.
    pub fn get_location(&self) -> WeatherLocation {
        WEATHER_LOCATION.lock(|location| *location.borrow())
    }
}
