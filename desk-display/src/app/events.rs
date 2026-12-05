use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};

pub use desk_display_core::app::events::{AppEffect, AppEvent, ButtonId, RssSnapshot};

pub static APP_EVENTS: Channel<CriticalSectionRawMutex, AppEvent, 1> = Channel::new();
