use defmt::info;
use embassy_executor::Spawner;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use embassy_time::{Duration, Timer};
use esp_hal::gpio::Input;
use gui::{GuiEvent};

static GUI_EVENTS: Channel<CriticalSectionRawMutex, GuiEvent, 3> = Channel::new();

pub async fn receive() -> GuiEvent {
    GUI_EVENTS.receive().await
}

pub fn start(spawner: Spawner, buttons: [(Input<'static>, GuiEvent); 3]) {
    for (button, event) in buttons {
        spawner.spawn(button_task(button, event).unwrap());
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
async fn button_task(mut button: Input<'static>, event: GuiEvent) {
    info!("Button task started");

    loop {
        wait_for_press(&mut button).await;

        info!("Button pressed");

        GUI_EVENTS.send(event).await;

        wait_for_release(&mut button).await;
    }
}
