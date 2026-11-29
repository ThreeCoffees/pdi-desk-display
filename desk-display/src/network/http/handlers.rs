use defmt::info;
use embedded_io_async::Write as AsyncWrite;
use framebuffer::DoubleBuffer;
use heapless::Vec;

use http_protocol::form::{get_form_value, is_urlencoded_form};
use crate::settings::{rss::RssSettings, wifi::WifiSettings};
use http_protocol::response::{send_redirect, send_response};

pub async fn handle_rss_get<S>(socket: &mut S, settings: &RssSettings) -> Result<(), S::Error>
where
    S: AsyncWrite,
{
    let rss_feeds = settings.get_rss_feeds().to_string();

    send_response(
        socket,
        "200 OK",
        "text/plain; charset=utf-8",
        rss_feeds.as_str(),
    )
    .await
}

pub async fn handle_rss_form<S>(
    socket: &mut S,
    headers: &str,
    body: &[u8],
    settings: &RssSettings,
) -> Result<(), S::Error>
where
    S: AsyncWrite,
{
    if !is_urlencoded_form(headers) {
        return send_response(
            socket,
            "415 Unsupported Media Type",
            "text/plain",
            "Expected URL-encoded form",
        )
        .await;
    }

    let mut rss_feeds_buffer = Vec::<u8, 128>::new();

    let Some(rss_feeds) = get_form_value(body, "rss-feeds", &mut rss_feeds_buffer) else {
        return send_response(
            socket,
            "400 Bad Request",
            "text/plain",
            "Missing or invalid RSS feeds",
        )
        .await;
    };

    if settings.save_rss_feeds(rss_feeds) {
        send_redirect(socket).await
    } else {
        send_response(
            socket,
            "500 Internal Server Error",
            "text/plain",
            "Could not save RSS feeds",
        )
        .await
    }
}

pub async fn handle_wifi_get<S>(socket: &mut S, settings: &WifiSettings) -> Result<(), S::Error>
where
    S: AsyncWrite,
{
    let ssid = settings.get_ssid();

    match ssid {
        Some(ssid) => {
            send_response(socket, "200 OK", "text/plain; charset=utf-8", ssid.as_str()).await
        }
        None => send_response(socket, "200 OK", "text/plain; charset=utf-8", "").await,
    }
}

pub async fn handle_wifi_form<S>(
    socket: &mut S,
    headers: &str,
    body: &[u8],
    settings: &WifiSettings,
) -> Result<(), S::Error>
where
    S: AsyncWrite,
{
    if !is_urlencoded_form(headers) {
        return send_response(
            socket,
            "415 Unsupported Media Type",
            "text/plain",
            "Expected URL-encoded form",
        )
        .await;
    }

    let mut ssid_buf = Vec::<u8, 128>::new();
    let mut password_buf = Vec::<u8, 128>::new();

    let ssid = get_form_value(body, "ssid", &mut ssid_buf);
    let password = get_form_value(body, "password", &mut password_buf);

    match (ssid, password) {
        (Some(ssid), Some(password)) => {
            if settings.set_credentials(ssid, password).await.is_ok() {
                info!("New wifi credentials set. SSID: {}", ssid);
                send_redirect(socket).await?
            } else {
                send_response(
                    socket,
                    "400 Bad Request",
                    "text/plain",
                    "Invalid Wi-Fi credentials",
                )
                .await?
            }
        }
        _ => {
            send_response(
                socket,
                "400 Bad Request",
                "text/plain",
                "Missing or invalid Wi-Fi fields",
            )
            .await?;
        }
    }

    Ok(())
}

pub async fn handle_display_get<S>(socket: &mut S, display: &DoubleBuffer) -> Result<(), S::Error>
where
    S: AsyncWrite,
{
    let front_buf = display.read_front().await;

    send_response(
        socket,
        "200 OK",
        "application/octet-stream",
        front_buf.as_bytes(),
    )
    .await
}
