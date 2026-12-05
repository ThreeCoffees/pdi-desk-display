mod buffers;
mod http;
mod poller;
mod rss;
mod weather;
mod wifi;

use embassy_executor::Spawner;
use esp_hal::peripherals::WIFI;

use crate::display::DISPLAY;
use crate::settings::{rss::RSS_SETTINGS, wifi::WIFI_SETTINGS};

#[embassy_executor::task]
pub async fn start_network(spawner: Spawner, wifi: WIFI<'static>) {
    let (ap_stack, sta_stack) = wifi::start_wifi(spawner, wifi).await;
    let route_context = http::RouteContext::new(WIFI_SETTINGS, RSS_SETTINGS, &DISPLAY);
    spawner.spawn(http::serve(ap_stack, route_context).unwrap());
    poller::start_polling(spawner, sta_stack, 60);
}
