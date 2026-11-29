use core::cell::RefCell;

use embassy_sync::blocking_mutex::{Mutex, raw::CriticalSectionRawMutex};

pub use desk_display_core::settings::rss::{MAX_URL_LEN, MAX_URLS, RssFeedError, RssFeedList};

static RSS_FEEDS: Mutex<CriticalSectionRawMutex, RefCell<RssFeedList>> =
    Mutex::new(RefCell::new(RssFeedList::new()));

#[derive(Clone, Copy, Default)]
pub struct RssSettings;

pub static RSS_SETTINGS: RssSettings = RssSettings;

impl RssSettings {
    pub fn save_rss_feeds(&self, feeds: RssFeedList) {
        RSS_FEEDS.lock(|current_feeds| {
            *current_feeds.borrow_mut() = feeds;
        });
    }

    pub fn get_rss_feeds(&self) -> RssFeedList {
        RSS_FEEDS.lock(|feeds| feeds.borrow().clone())
    }
}
