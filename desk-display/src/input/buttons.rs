use defmt::info;
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_hal::gpio::Input;

use crate::app::events::{APP_EVENTS, AppEvent, ButtonId};

pub fn start(spawner: Spawner, buttons: [(Input<'static>, ButtonId); 3]) {
    for (button, button_id) in buttons {
        spawner.spawn(button_task(button, button_id).unwrap());
    }
}

async fn wait_for_press(button: &mut Input<'static>) {
    loop {
        button.wait_for_falling_edge().await;
        Timer::after(Duration::from_millis(30)).await;

        if button.is_low() {
            return;
        }
    }
}

async fn wait_for_release(button: &mut Input<'static>) {
    loop {
        button.wait_for_rising_edge().await;
        Timer::after(Duration::from_millis(30)).await;

        if button.is_high() {
            return;
        }
    }
}

#[embassy_executor::task(pool_size = 3)]
async fn button_task(mut button: Input<'static>, button_id: ButtonId) {
    info!("Button task started");

    loop {
        wait_for_press(&mut button).await;

        info!("Button pressed");

        APP_EVENTS.send(AppEvent::ButtonPressed(button_id)).await;

        wait_for_release(&mut button).await;
    }
}
