use embassy_executor::Spawner;
use embassy_net::Stack;
use embassy_time::{Duration, Timer};

use crate::{
    app::events::{APP_EVENTS, AppEvent},
    network::{buffers, rss, weather},
};

pub(super) fn start_polling(spawner: Spawner, sta_stack: Stack<'static>, interval_secs: u64) {
    spawner.spawn(poll_network_task(sta_stack, interval_secs).unwrap());
}

#[embassy_executor::task]
async fn poll_network_task(sta_stack: Stack<'static>, interval_secs: u64) {
    let buffers = buffers::init_buffers();

    loop {
        if let Some(snapshot) = rss::fetch_rss_feeds(sta_stack, buffers).await {
            APP_EVENTS.send(AppEvent::RssUpdated(snapshot)).await;
        }

        if let Some(snapshot) = weather::fetch_weather(sta_stack, buffers).await {
            APP_EVENTS.send(AppEvent::WeatherUpdated(snapshot)).await;
        }

        Timer::after(Duration::from_secs(interval_secs)).await;
    }
}
