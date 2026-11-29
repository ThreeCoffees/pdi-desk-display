use heapless::Vec;
use rss_parser::types::{MAX_ITEMS, RssItem};
use weather_parser::WeatherSnapshot;

/// A bounded collection of RSS items delivered as one completed update.
pub type RssSnapshot = Vec<RssItem, MAX_ITEMS>;

#[allow(
    clippy::large_enum_variant,
    reason = "Snapshots are bounded and stay inline to avoid heap allocation"
)]
/// An event received by the application core.
pub enum AppEvent {
    RssUpdated(RssSnapshot),
    WeatherUpdated(WeatherSnapshot),
    ButtonPressed(ButtonId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// An input button identified by its physical position.
pub enum ButtonId {
    First,
    Second,
    Third,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// An instruction for the runtime adapter after an application event is applied.
pub enum AppEffect {
    Redraw,
    ButtonPressed(ButtonId),
}
