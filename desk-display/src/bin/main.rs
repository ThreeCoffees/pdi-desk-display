#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use defmt::info;
use desk_display::{
    app::{self, events::ButtonId, state::AppState},
    input::buttons,
    network::start_network,
};
use embassy_executor::Spawner;
use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Input, InputConfig, Pull};
use esp_hal::timer::timg::TimerGroup;
use panic_rtt_target as _;

extern crate alloc;

// Required by the esp-idf bootloader for the app image.
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    // generator version: 2.0.0
    // generator parameters: -o esp32c3 -o unstable-hal -o alloc -o embassy -o wifi -o nightly-x86_64-unknown-linux-gnu -o stack-smashing-protection -o probe-rs -o defmt -o panic-rtt-target -o embedded-test -o cargo-embed -o ci -o agents -o neovim-classic -o vscode

    rtt_target::rtt_init_defmt!();

    defmt::timestamp!(
        "{=u64:us}",
        esp_hal::time::Instant::now()
            .duration_since_epoch()
            .as_micros()
    );

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 66320);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    info!("Embassy initialized!");

    let mut app_state = AppState::new();
    let button_config = InputConfig::default().with_pull(Pull::Up);
    buttons::start(
        spawner,
        [
            (
                Input::new(peripherals.GPIO20, button_config),
                ButtonId::First,
            ),
            (
                Input::new(peripherals.GPIO21, button_config),
                ButtonId::Second,
            ),
            (
                Input::new(peripherals.GPIO10, button_config),
                ButtonId::Third,
            ),
        ],
    );

    spawner.spawn(start_network(spawner, peripherals.WIFI).unwrap());

    app::run(&mut app_state).await
}
