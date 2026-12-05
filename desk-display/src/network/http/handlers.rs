use defmt::{error, info};
use desk_display_core::settings::{
    rss::{RssFeedError, RssFeedList},
    wifi::WifiCredentials,
};
use embedded_io_async::Write as AsyncWrite;
use framebuffer::DoubleBuffer;
use heapless::Vec;
use http_protocol::form::{get_form_value, is_urlencoded_form};

use crate::settings::{rss::RssSettings, wifi::WifiSettings};
use http_protocol::response::{send_redirect, send_response};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FormParseError {
    UnsupportedMediaType,
    InvalidFields,
    InvalidRssFeeds(RssFeedError),
}

fn get_required_form_value<'a>(
    headers: &str,
    body: &[u8],
    field: &str,
    output: &'a mut Vec<u8, 128>,
) -> Result<&'a str, FormParseError> {
    if !is_urlencoded_form(headers) {
        return Err(FormParseError::UnsupportedMediaType);
    }

    get_form_value(body, field, output).ok_or(FormParseError::InvalidFields)
}

fn parse_wifi_form(headers: &str, body: &[u8]) -> Result<WifiCredentials, FormParseError> {
    let mut ssid_buffer = Vec::<u8, 128>::new();
    let mut password_buffer = Vec::<u8, 128>::new();
    let ssid = get_required_form_value(headers, body, "ssid", &mut ssid_buffer)?;
    let password = get_required_form_value(headers, body, "password", &mut password_buffer)?;

    WifiCredentials::new(ssid, password).map_err(|_| FormParseError::InvalidFields)
}

fn parse_rss_form(headers: &str, body: &[u8]) -> Result<RssFeedList, FormParseError> {
    let mut rss_feeds_buffer = Vec::<u8, 128>::new();
    let rss_feeds = get_required_form_value(headers, body, "rss-feeds", &mut rss_feeds_buffer)?;
    let mut feeds = RssFeedList::new();
    feeds
        .replace(rss_feeds)
        .map_err(FormParseError::InvalidRssFeeds)?;

    Ok(feeds)
}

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
    let rss_feeds = match parse_rss_form(headers, body) {
        Ok(feeds) => feeds,
        Err(FormParseError::UnsupportedMediaType) => {
            return send_response(
                socket,
                "415 Unsupported Media Type",
                "text/plain",
                "Expected URL-encoded form",
            )
            .await;
        }
        Err(FormParseError::InvalidFields) => {
            return send_response(
                socket,
                "400 Bad Request",
                "text/plain",
                "Missing or invalid RSS feeds",
            )
            .await;
        }
        Err(FormParseError::InvalidRssFeeds(error_kind)) => {
            error!("Failed to save RSS feeds: {:?}", error_kind);
            return send_response(
                socket,
                "500 Internal Server Error",
                "text/plain",
                "Could not save RSS feeds",
            )
            .await;
        }
    };

    settings.save_rss_feeds(rss_feeds);
    send_redirect(socket).await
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
    let credentials = match parse_wifi_form(headers, body) {
        Ok(credentials) => credentials,
        Err(FormParseError::UnsupportedMediaType) => {
            return send_response(
                socket,
                "415 Unsupported Media Type",
                "text/plain",
                "Expected URL-encoded form",
            )
            .await;
        }
        Err(_) => {
            return send_response(
                socket,
                "400 Bad Request",
                "text/plain",
                "Missing or invalid Wi-Fi fields",
            )
            .await;
        }
    };

    info!(
        "New wifi credentials set. SSID: {}",
        credentials.ssid.as_str()
    );
    settings.set_credentials(credentials).await;
    send_redirect(socket).await?;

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
