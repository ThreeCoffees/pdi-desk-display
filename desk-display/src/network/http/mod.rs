use defmt::error;
use embassy_net::{Stack, tcp::TcpSocket};
use embassy_time::Duration;
use embedded_io_async::{Read as AsyncRead, Write as AsyncWrite};
use framebuffer::DoubleBuffer;

use crate::settings::{rss::RssSettings, wifi::WifiSettings};

mod form;
mod handlers;
mod request;
mod response;

use request::read_request;
use response::send_response;

const CONFIG_HTML: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/web/config.html"));

pub(super) struct RouteContext {
    wifi_settings: WifiSettings,
    rss_settings: RssSettings,
    display: &'static DoubleBuffer,
}

impl RouteContext {
    pub(super) const fn new(
        wifi_settings: WifiSettings,
        rss_settings: RssSettings,
        display: &'static DoubleBuffer,
    ) -> Self {
        Self {
            wifi_settings,
            rss_settings,
            display,
        }
    }
}

async fn handle_http_connection<S>(socket: &mut S, context: &RouteContext) -> Result<(), S::Error>
where
    S: AsyncRead + AsyncWrite,
{
    let Some(request) = read_request(socket).await? else {
        return send_response(
            socket,
            "400 Bad Request",
            "text/plain",
            "Invalid or incomplete request",
        )
        .await;
    };

    match (request.method(), request.path()) {
        ("GET", "/") => {
            send_response(socket, "200 OK", "text/html; charset=utf-8", CONFIG_HTML).await?;
        }

        ("GET", "/wifi") => {
            handlers::handle_wifi_get(socket, &context.wifi_settings).await?;
        }

        ("GET", "/rss") => {
            handlers::handle_rss_get(socket, &context.rss_settings).await?;
        }

        ("GET", "/display") => {
            handlers::handle_display_get(socket, &context.display).await?;
        }

        ("POST", "/save-wifi") => {
            handlers::handle_wifi_form(
                socket,
                request.headers(),
                request.body(),
                &context.wifi_settings,
            )
            .await?;
        }

        ("POST", "/save-rss") => {
            handlers::handle_rss_form(
                socket,
                request.headers(),
                request.body(),
                &context.rss_settings,
            )
            .await?;
        }

        _ => {
            send_response(socket, "404 Not Found", "text/plain", "Not found").await?;
        }
    }

    Ok(())
}

#[embassy_executor::task]
pub(super) async fn serve(ap_stack: Stack<'static>, context: RouteContext) {
    let mut rx_buffer = [0u8; 1536];
    let mut tx_buffer = [0u8; 1536];

    let mut socket = TcpSocket::new(ap_stack, &mut rx_buffer, &mut tx_buffer);

    socket.set_timeout(Some(Duration::from_secs(10)));

    loop {
        if socket
            .accept(embassy_net::IpListenEndpoint {
                addr: None,
                port: 8080,
            })
            .await
            .is_err()
        {
            error!("HTTP socket accept failed");
            continue;
        }

        if let Err(err) = handle_http_connection(&mut socket, &context).await {
            error!("{}", err);
        }

        socket.close();
        socket.abort();
    }
}
