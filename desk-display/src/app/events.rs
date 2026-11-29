use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use rss_parser::types::RssItem;

#[allow(
    clippy::large_enum_variant,
    reason = "RSS items stay inline to avoid heap allocation on the embedded target"
)]
pub enum RssUpdate {
    Begin,
    Item(RssItem),
    Complete,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ButtonId {
    First,
    Second,
    Third,
}

#[allow(
    clippy::large_enum_variant,
    reason = "RSS items stay inline to avoid heap allocation on the embedded target"
)]
pub enum AppEvent {
    RssUpdate(RssUpdate),
    ButtonPressed(ButtonId),
}

pub static APP_EVENTS: Channel<CriticalSectionRawMutex, AppEvent, 1> = Channel::new();
