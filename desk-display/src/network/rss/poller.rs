use crate::app::events::{APP_EVENTS, AppEvent};
use embassy_net::Stack;
use embassy_time::{Duration, Timer};

use super::fetch;

#[embassy_executor::task]
pub(super) async fn poll_rss_task(sta_stack: Stack<'static>, interval_secs: u64) {
    let buffers = fetch::init_buffers();

    loop {
        if let Some(snapshot) = fetch::fetch_rss_feeds(sta_stack, buffers).await {
            APP_EVENTS.send(AppEvent::RssUpdated(snapshot)).await;
        }

        Timer::after(Duration::from_secs(interval_secs)).await;
    }
}
