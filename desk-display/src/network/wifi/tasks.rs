use embassy_net::Runner;
use esp_radio::wifi::{Interface, WifiController};

use super::connection_logic;

#[embassy_executor::task]
pub async fn connection(mut controller: WifiController<'static>) {
    connection_logic::run(&mut controller).await;
}

#[embassy_executor::task(pool_size = 2)]
pub async fn net_task(mut runner: Runner<'static, Interface>) {
    runner.run().await;
}
