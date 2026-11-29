use core::cell::RefCell;

use embassy_sync::blocking_mutex::{Mutex, raw::CriticalSectionRawMutex};
use embassy_sync::channel::Channel;
use heapless::String;

#[derive(Clone)]
pub struct WifiCredentials {
    pub ssid: String<32>,
    pub password: String<64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WifiSettingsError {
    SsidTooLong,
    PasswordTooLong,
}

static WIFI_CONFIG_CHANNEL: Channel<CriticalSectionRawMutex, WifiCredentials, 1> = Channel::new();

static WIFI_CONFIG: Mutex<CriticalSectionRawMutex, RefCell<Option<WifiCredentials>>> =
    Mutex::new(RefCell::new(None));

#[derive(Clone, Copy, Default)]
pub struct WifiSettings;

pub static WIFI_SETTINGS: WifiSettings = WifiSettings;

impl WifiSettings {
    pub async fn set_credentials(
        &self,
        ssid: &str,
        password: &str,
    ) -> Result<(), WifiSettingsError> {
        let mut ssid_string = String::<32>::new();
        let mut password_string = String::<64>::new();

        ssid_string
            .push_str(ssid)
            .map_err(|_| WifiSettingsError::SsidTooLong)?;
        password_string
            .push_str(password)
            .map_err(|_| WifiSettingsError::PasswordTooLong)?;

        let credentials = WifiCredentials {
            ssid: ssid_string,
            password: password_string,
        };

        WIFI_CONFIG.lock(|config| {
            config.borrow_mut().replace(credentials.clone());
        });
        WIFI_CONFIG_CHANNEL.send(credentials).await;

        Ok(())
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
