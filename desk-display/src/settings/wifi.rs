use core::cell::RefCell;

use embassy_sync::blocking_mutex::{Mutex, raw::CriticalSectionRawMutex};
use embassy_sync::channel::Channel;
use heapless::String;

pub use desk_display_core::settings::wifi::{WifiCredentials, WifiSettingsError};

static WIFI_CONFIG_CHANNEL: Channel<CriticalSectionRawMutex, WifiCredentials, 1> = Channel::new();

static WIFI_CONFIG: Mutex<CriticalSectionRawMutex, RefCell<Option<WifiCredentials>>> =
    Mutex::new(RefCell::new(None));

#[derive(Clone, Copy, Default)]
pub struct WifiSettings;

pub static WIFI_SETTINGS: WifiSettings = WifiSettings;

impl WifiSettings {
    pub async fn set_credentials(&self, credentials: WifiCredentials) {
        WIFI_CONFIG.lock(|config| {
            config.borrow_mut().replace(credentials.clone());
        });
        WIFI_CONFIG_CHANNEL.send(credentials).await;
    }

    pub fn get_ssid(&self) -> Option<String<32>> {
        WIFI_CONFIG.lock(|config| {
            config
                .borrow()
                .as_ref()
                .map(|credentials| credentials.ssid.clone())
        })
    }

    pub async fn receive_credentials(&self) -> WifiCredentials {
        WIFI_CONFIG_CHANNEL.receive().await
    }
}
