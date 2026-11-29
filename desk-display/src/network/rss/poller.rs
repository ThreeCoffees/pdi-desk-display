use crate::app::events::{APP_EVENTS, AppEvent, RssUpdate};
use embassy_net::Stack;
use embassy_time::{Duration, Timer};

use super::fetch::{self, RssBuffers};

#[embassy_executor::task]
pub(super) async fn poll_rss_task(sta_stack: Stack<'static>, interval_secs: u64) {
    let buffers = fetch::init_buffers();

    loop {
        if fetch::fetch_rss_feeds(sta_stack, buffers).await {
            publish_items(buffers).await;
        }

        Timer::after(Duration::from_secs(interval_secs)).await;
    }
}

async fn publish_items(buffers: &RssBuffers) {
    APP_EVENTS.send(AppEvent::RssUpdate(RssUpdate::Begin)).await;
    for item in buffers.items().iter().cloned() {
        APP_EVENTS
            .send(AppEvent::RssUpdate(RssUpdate::Item(item)))
            .await;
    }
    APP_EVENTS
        .send(AppEvent::RssUpdate(RssUpdate::Complete))
        .await;
}
