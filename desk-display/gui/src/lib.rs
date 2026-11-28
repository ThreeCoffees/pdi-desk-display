#![no_std]
#![forbid(unsafe_code)]

mod controller;
mod qr_code;
pub mod rss_item;
pub mod rss_item_list;

pub use controller::{AppState, GuiController, GuiEvent, GuiView};
pub use rss_item::RSS_ITEM_CARD_SIZE;
pub use rss_item_list::{PageNavigationEvent, RssItemList, RssItemListConfig};
