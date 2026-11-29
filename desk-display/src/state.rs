use core::cell::RefCell;

use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use framebuffer::DoubleBuffer;
use gui::AppState as GuiAppState;
use heapless::Vec;
use rss_parser::types::{MAX_ITEMS, RssItem};

#[allow(
    clippy::large_enum_variant,
    reason = "RSS items stay inline to avoid heap allocation on the embedded target"
)]
pub enum RssUpdate {
    Begin,
    Item(RssItem),
    Complete,
}

pub static RSS_UPDATES: Channel<CriticalSectionRawMutex, RssUpdate, 1> = Channel::new();

pub struct AppState {
    rss_items: RefCell<Vec<RssItem, MAX_ITEMS>>,
}

impl AppState {
    pub const fn new() -> Self {
        Self {
            rss_items: RefCell::new(Vec::new()),
        }
    }

    pub fn apply_rss_update(&self, update: RssUpdate) -> bool {
        match update {
            RssUpdate::Begin => {
                self.rss_items.borrow_mut().clear();
                false
            }
            RssUpdate::Item(item) => {
                let _ = self.rss_items.borrow_mut().push(item);
                false
            }
            RssUpdate::Complete => true,
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl GuiAppState for AppState {
    fn with_rss_items(&self, callback: &mut dyn FnMut(&[RssItem])) {
        callback(self.rss_items.borrow().as_slice());
    }
}

pub static FRAME_BUFFERS: DoubleBuffer = DoubleBuffer::new(0xFF);
