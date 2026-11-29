mod fetch;
mod poller;

use embassy_executor::Spawner;
use embassy_net::Stack;

pub(super) fn start_polling(spawner: Spawner, sta_stack: Stack<'static>, interval_secs: u64) {
    spawner.spawn(poller::poll_rss_task(sta_stack, interval_secs).unwrap());
}
