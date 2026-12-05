use heapless::String;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WifiCredentials {
    pub ssid: String<32>,
    pub password: String<64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WifiSettingsError {
    SsidTooLong,
    PasswordTooLong,
}

impl WifiCredentials {
    pub fn new(ssid: &str, password: &str) -> Result<Self, WifiSettingsError> {
        let mut bounded_ssid = String::<32>::new();
        let mut bounded_password = String::<64>::new();

        bounded_ssid
            .push_str(ssid)
            .map_err(|_| WifiSettingsError::SsidTooLong)?;
        bounded_password
            .push_str(password)
            .map_err(|_| WifiSettingsError::PasswordTooLong)?;

        Ok(Self {
            ssid: bounded_ssid,
            password: bounded_password,
        })
    }
}

#[cfg(test)]
mod tests {
    use heapless::String;

    use super::{WifiCredentials, WifiSettingsError};

    fn repeated<const N: usize>(character: char) -> String<N> {
        let mut value = String::new();
        for _ in 0..N {
            value.push(character).unwrap();
        }
        value
    }

    #[test]
    fn accepts_exact_ssid_and_password_byte_capacities() {
        let credentials = WifiCredentials::new(&repeated::<32>('s'), &repeated::<64>('p')).unwrap();

        assert_eq!(credentials.ssid.len(), 32);
        assert_eq!(credentials.password.len(), 64);
    }

    #[test]
    fn rejects_values_that_exceed_their_byte_capacities() {
        assert_eq!(
            WifiCredentials::new(&repeated::<33>('s'), "password"),
            Err(WifiSettingsError::SsidTooLong)
        );
        assert_eq!(
            WifiCredentials::new("ssid", &repeated::<65>('p')),
            Err(WifiSettingsError::PasswordTooLong)
        );
    }
}
