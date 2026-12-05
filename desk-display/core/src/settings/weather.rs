/// A geographic forecast location represented by latitude and longitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeatherLocation {
    latitude: f32,
    longitude: f32,
}

/// Errors returned when a weather location is outside valid coordinate bounds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeatherLocationError {
    LatitudeOutOfRange,
    LongitudeOutOfRange,
}

impl WeatherLocation {
    /// Berlin coordinates used as the prototype's initial weather location.
    pub const BERLIN: Self = Self {
        latitude: 52.52,
        longitude: 13.405,
    };

    /// Creates a location after validating latitude and longitude ranges.
    pub fn new(latitude: f32, longitude: f32) -> Result<Self, WeatherLocationError> {
        if !latitude.is_finite() || !(-90.0..=90.0).contains(&latitude) {
            return Err(WeatherLocationError::LatitudeOutOfRange);
        }
        if !longitude.is_finite() || !(-180.0..=180.0).contains(&longitude) {
            return Err(WeatherLocationError::LongitudeOutOfRange);
        }

        Ok(Self {
            latitude,
            longitude,
        })
    }

    /// Returns the latitude in decimal degrees.
    pub const fn latitude(&self) -> f32 {
        self.latitude
    }

    /// Returns the longitude in decimal degrees.
    pub const fn longitude(&self) -> f32 {
        self.longitude
    }
}

#[cfg(test)]
mod tests {
    use super::{WeatherLocation, WeatherLocationError};

    #[test]
    fn accepts_coordinate_boundaries_and_berlin_placeholder() {
        assert!(WeatherLocation::new(-90.0, -180.0).is_ok());
        assert!(WeatherLocation::new(90.0, 180.0).is_ok());

        let berlin = WeatherLocation::BERLIN;
        assert_eq!(berlin.latitude(), 52.52);
        assert_eq!(berlin.longitude(), 13.405);
    }

    #[test]
    fn rejects_invalid_coordinate_values() {
        assert_eq!(
            WeatherLocation::new(-90.1, 0.0),
            Err(WeatherLocationError::LatitudeOutOfRange)
        );
        assert_eq!(
            WeatherLocation::new(0.0, 180.1),
            Err(WeatherLocationError::LongitudeOutOfRange)
        );
        assert_eq!(
            WeatherLocation::new(f32::NAN, 0.0),
            Err(WeatherLocationError::LatitudeOutOfRange)
        );
        assert_eq!(
            WeatherLocation::new(0.0, f32::INFINITY),
            Err(WeatherLocationError::LongitudeOutOfRange)
        );
    }
}
