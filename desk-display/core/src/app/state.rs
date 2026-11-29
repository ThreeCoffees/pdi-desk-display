use core::cell::{Ref, RefCell};

use heapless::Vec;
use rss_parser::types::RssItem;

use super::events::{AppEffect, AppEvent, RssSnapshot};

/// Application-owned state, independent of the runtime and GUI.
pub struct AppState {
    rss_items: RefCell<RssSnapshot>,
}

impl AppState {
    /// Creates an empty application state.
    pub const fn new() -> Self {
        Self {
            rss_items: RefCell::new(Vec::new()),
        }
    }

    /// Applies an application event and returns the work needed from the runtime.
    pub fn apply_event(&self, event: AppEvent) -> AppEffect {
        match event {
            AppEvent::RssUpdated(snapshot) => {
                *self.rss_items.borrow_mut() = snapshot;
                AppEffect::Redraw
            }
            AppEvent::ButtonPressed(button) => AppEffect::ButtonPressed(button),
        }
    }

    /// Borrows the current RSS items for read-only presentation.
    pub fn rss_items(&self) -> Ref<'_, [RssItem]> {
        Ref::map(self.rss_items.borrow(), |items| items.as_slice())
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
        let state = AppState::new();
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
    fn empty_snapshot_clears_previous_items() {
        let state = AppState::new();
        state.apply_event(AppEvent::RssUpdated(snapshot(&["old"])));

        assert_eq!(
            state.apply_event(AppEvent::RssUpdated(RssSnapshot::new())),
            AppEffect::Redraw
        );
        assert!(state.rss_items().is_empty());
    }

    #[test]
    fn button_events_are_forwarded_to_the_runtime_adapter() {
        let state = AppState::new();

        assert_eq!(
            state.apply_event(AppEvent::ButtonPressed(ButtonId::Second)),
            AppEffect::ButtonPressed(ButtonId::Second)
        );
    }
}
