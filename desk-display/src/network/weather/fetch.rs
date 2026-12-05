use core::fmt::Write as _;

use defmt::{debug, error, info};
use embassy_net::{Stack, dns::DnsSocket, tcp::client::TcpClient};
use embedded_io_async::Read;
use heapless::String;
use reqwless::{
    client::{HttpClient, TlsConfig, TlsVerify},
    request::Method,
};
use weather_parser::{WeatherSnapshot, parse_response};

use crate::{
    network::{
        buffers::{NetworkBuffers, generate_tls_seed},
        wifi::tcp_client_state,
    },
    settings::weather::WEATHER_SETTINGS,
};

const FORECAST_URL_CAPACITY: usize = 384;

pub async fn fetch_weather(
    sta_stack: Stack<'static>,
    buffers: &mut NetworkBuffers,
) -> Option<WeatherSnapshot> {
    if !is_station_ready(&sta_stack) {
        debug!("Station is not connected; skipping weather fetch");
        return None;
    }

    let url = match build_forecast_url() {
        Some(url) => url,
        None => {
            error!("Unable to build Open-Meteo request URL");
            return None;
        }
    };

    info!("Fetching Open-Meteo forecast");

    let tcp_client = TcpClient::new(sta_stack, unsafe { tcp_client_state() });
    let dns_client = DnsSocket::new(sta_stack);
    let tls = TlsConfig::new(
        generate_tls_seed(),
        &mut buffers.tls_rx_buffer,
        &mut buffers.tls_tx_buffer,
        TlsVerify::None,
    );
    let mut client = HttpClient::new_with_tls(&tcp_client, &dns_client, tls);

    let mut builder = match client.request(Method::GET, url.as_str()).await {
        Ok(builder) => builder,
        Err(_) => {
            error!("Open-Meteo DNS/connect error");
            return None;
        }
    };

    let response = match builder.send(&mut buffers.rx_buffer).await {
        Ok(response) => response,
        Err(_) => {
            error!("Open-Meteo request failed");
            return None;
        }
    };

    if !response.status.is_successful() {
        error!("Open-Meteo returned a non-success HTTP status");
        return None;
    }

    let body_len =
        match read_bounded_body(response.body().reader(), &mut buffers.weather_body_buffer).await {
            Ok(body_len) => body_len,
            Err(()) => {
                error!("Open-Meteo response body read failed or exceeded its limit");
                return None;
            }
        };

    match parse_response(&buffers.weather_body_buffer[..body_len]) {
        Ok(snapshot) => {
            info!("Open-Meteo forecast parsed successfully");
            Some(snapshot)
        }
        Err(_) => {
            error!("Open-Meteo response parse failed");
            None
        }
    }
}

fn is_station_ready(sta_stack: &Stack<'static>) -> bool {
    sta_stack.is_link_up() && sta_stack.config_v4().is_some()
}

fn build_forecast_url() -> Option<String<FORECAST_URL_CAPACITY>> {
    let location = WEATHER_SETTINGS.get_location();
    let mut url = String::new();

    write!(
        url,
        "https://api.open-meteo.com/v1/forecast?latitude={:.6}&longitude={:.6}&hourly=temperature_2m,precipitation_probability,precipitation,wind_speed_10m,weather_code&past_hours=3&forecast_hours=21&timeformat=unixtime&timezone=auto&temperature_unit=celsius&wind_speed_unit=kmh&precipitation_unit=mm",
        location.latitude(),
        location.longitude(),
    )
    .ok()?;

    Some(url)
}

async fn read_bounded_body<R: Read>(mut body: R, buffer: &mut [u8]) -> Result<usize, ()> {
    let mut total_bytes = 0;

    loop {
        if total_bytes == buffer.len() {
            let mut overflow = [0; 1];
            return match body.read(&mut overflow).await.map_err(|_| ())? {
                0 => Ok(total_bytes),
                _ => Err(()),
            };
        }

        let bytes_read = body
            .read(&mut buffer[total_bytes..])
            .await
            .map_err(|_| ())?;
        if bytes_read == 0 {
            return Ok(total_bytes);
        }

        total_bytes += bytes_read;
    }
}
