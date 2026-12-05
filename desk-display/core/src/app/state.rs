use heapless::Vec;
use rss_parser::types::RssItem;
use weather_parser::WeatherSnapshot;

use super::events::{AppEffect, AppEvent, RssSnapshot};

/// Application-owned state, independent of the runtime and GUI.
pub struct AppState {
    rss_items: RssSnapshot,
    weather_snapshot: Option<WeatherSnapshot>,
}

impl AppState {
    /// Creates an empty application state.
    pub const fn new() -> Self {
        Self {
            rss_items: Vec::new(),
            weather_snapshot: None,
        }
    }

    /// Applies an application event and returns the work needed from the runtime.
    pub fn apply_event(&mut self, event: AppEvent) -> AppEffect {
        match event {
            AppEvent::RssUpdated(snapshot) => {
                self.rss_items = snapshot;
                AppEffect::Redraw
            }
            AppEvent::WeatherUpdated(snapshot) => {
                self.weather_snapshot = Some(snapshot);
                AppEffect::Redraw
            }
            AppEvent::ButtonPressed(button) => AppEffect::ButtonPressed(button),
        }
    }

    /// Borrows the current RSS items for read-only presentation.
    pub fn rss_items(&self) -> &[RssItem] {
        self.rss_items.as_slice()
    }

    /// Returns the latest successfully applied weather snapshot, if available.
    pub fn weather_snapshot(&self) -> Option<WeatherSnapshot> {
        self.weather_snapshot
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use heapless::String;
    use rss_parser::types::RssItem;
    use weather_parser::{MAX_FORECAST_HOURS, WeatherSnapshot};

    use super::AppState;
    use crate::app::events::{AppEffect, AppEvent, ButtonId, RssSnapshot};

    fn item(title: &str) -> RssItem {
        RssItem {
            title: String::try_from(title).unwrap(),
            link: String::new(),
            description: String::new(),
            author: String::new(),
            pub_date: None,
        }
    }

    fn snapshot(titles: &[&str]) -> RssSnapshot {
        let mut items = RssSnapshot::new();
        for title in titles {
            items.push(item(title)).unwrap();
        }
        items
    }

    #[test]
    fn rss_snapshot_replaces_all_items_atomically_and_requests_redraw() {
        let mut state = AppState::new();
        assert_eq!(
            state.apply_event(AppEvent::RssUpdated(snapshot(&["old"]))),
            AppEffect::Redraw
        );
        assert_eq!(
            state.apply_event(AppEvent::RssUpdated(snapshot(&["first", "second"]))),
            AppEffect::Redraw
        );

        let items = state.rss_items();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].title.as_str(), "first");
        assert_eq!(items[1].title.as_str(), "second");
    }

    #[test]
    fn rss_items_borrows_the_stored_snapshot() {
        let mut state = AppState::new();
        state.apply_event(AppEvent::RssUpdated(snapshot(&["item"])));

        let first = state.rss_items();
        let second = state.rss_items();

        assert_eq!(first.as_ptr(), second.as_ptr());
    }

    #[test]
    fn empty_snapshot_clears_previous_items() {
        let mut state = AppState::new();
        state.apply_event(AppEvent::RssUpdated(snapshot(&["old"])));

        assert_eq!(
            state.apply_event(AppEvent::RssUpdated(RssSnapshot::new())),
            AppEffect::Redraw
        );
        assert!(state.rss_items().is_empty());
    }

    #[test]
    fn button_events_are_forwarded_to_the_runtime_adapter() {
        let mut state = AppState::new();

        assert_eq!(
            state.apply_event(AppEvent::ButtonPressed(ButtonId::Second)),
            AppEffect::ButtonPressed(ButtonId::Second)
        );
    }

    fn weather_snapshot(start_timestamp_unix: i64) -> WeatherSnapshot {
        WeatherSnapshot::new(
            start_timestamp_unix,
            [12.5; MAX_FORECAST_HOURS],
            [40; MAX_FORECAST_HOURS],
            [0.2; MAX_FORECAST_HOURS],
            [8.0; MAX_FORECAST_HOURS],
            [3; MAX_FORECAST_HOURS],
        )
    }

    #[test]
    fn weather_update_is_retained_and_unrelated_events_do_not_erase_it() {
        let mut state = AppState::new();
        let first = weather_snapshot(1_700_000_000);

        assert_eq!(state.weather_snapshot(), None);
        assert_eq!(
            state.apply_event(AppEvent::WeatherUpdated(first)),
            AppEffect::Redraw
        );
        assert_eq!(state.weather_snapshot(), Some(first));

        assert_eq!(
            state.apply_event(AppEvent::ButtonPressed(ButtonId::First)),
            AppEffect::ButtonPressed(ButtonId::First)
        );
        assert_eq!(state.weather_snapshot(), Some(first));
    }
}
