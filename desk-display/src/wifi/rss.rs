use core::str;

use crate::state::{RSS_UPDATES, RssUpdate};
use defmt::{debug, error, info};
use embassy_net::{Stack, dns::DnsSocket, tcp::client::TcpClient};
use heapless::Vec;
use reqwless::{
    client::{HttpClient, TlsConfig, TlsVerify},
    request::Method,
};
use rss_parser::parser::RssParser;
use rss_parser::types::{MAX_ITEMS, RssItem};
use static_cell::StaticCell;

use super::rss_config::get_rss_feeds;
use super::tcp_client_state;

const RX_BUFFER_SIZE: usize = 4096;
const TLS_BUFFER_SIZE: usize = 16640;

pub(super) struct RssBuffers {
    rx_buffer: [u8; RX_BUFFER_SIZE],
    tls_rx_buffer: [u8; TLS_BUFFER_SIZE],
    tls_tx_buffer: [u8; TLS_BUFFER_SIZE],
    staged_items: Vec<RssItem, MAX_ITEMS>,
}

impl RssBuffers {
    const fn new() -> Self {
        Self {
            rx_buffer: [0; RX_BUFFER_SIZE],
            tls_rx_buffer: [0; TLS_BUFFER_SIZE],
            tls_tx_buffer: [0; TLS_BUFFER_SIZE],
            staged_items: Vec::new(),
        }
    }
}

static RSS_BUFFERS: StaticCell<RssBuffers> = StaticCell::new();

pub(super) fn init_buffers() -> &'static mut RssBuffers {
    RSS_BUFFERS.init_with(RssBuffers::new)
}

pub async fn fetch_rss_feeds(sta_stack: Stack<'static>, buffers: &mut RssBuffers) {
    buffers.staged_items.clear();

    if !is_station_ready(&sta_stack) {
        debug!("Station is not connected; skipping RSS fetch");
        return;
    }

    let feeds = get_rss_feeds();

    if feeds.is_empty() {
        debug!("No RSS feeds configured");
        return;
    }

    let tcp_client = TcpClient::new(sta_stack, unsafe { tcp_client_state() });

    let dns_client = DnsSocket::new(sta_stack);
    let mut refresh_succeeded = true;

    for url in feeds.iter() {
        if !fetch_single_feed(url, &tcp_client, &dns_client, buffers).await {
            refresh_succeeded = false;
        }
    }

    if refresh_succeeded {
        RSS_UPDATES.send(RssUpdate::Begin).await;
        for item in buffers.staged_items.iter().cloned() {
            RSS_UPDATES.send(RssUpdate::Item(item)).await;
        }
        RSS_UPDATES.send(RssUpdate::Complete).await;
    }
}

fn is_station_ready(sta_stack: &Stack<'static>) -> bool {
    sta_stack.is_link_up() && sta_stack.config_v4().is_some()
}

async fn fetch_single_feed(
    url: &str,
    tcp_client: &TcpClient<'_, 1, 1500, 1500>,
    dns_client: &DnsSocket<'_>,
    buffers: &mut RssBuffers,
) -> bool {
    info!("Fetching RSS feed: {}", url);

    let tls_seed = generate_tls_seed();

    let tls = TlsConfig::new(
        tls_seed,
        &mut buffers.tls_rx_buffer,
        &mut buffers.tls_tx_buffer,
        TlsVerify::None,
    );

    let mut client = HttpClient::new_with_tls(tcp_client, dns_client, tls);

    let mut builder = match client.request(Method::GET, url).await {
        Ok(builder) => builder,
        Err(_) => {
            error!("RSS DNS/connect error for {}", url);
            return false;
        }
    };

    let response = match builder.send(&mut buffers.rx_buffer).await {
        Ok(response) => response,
        Err(_) => {
            error!("RSS request failed for {}", url);
            return false;
        }
    };

    info!("RSS request succeeded: {}", url);

    let mut parser = RssParser::new();
    let total_bytes = match read_feed_body(url, response.body().reader(), &mut parser).await {
        Ok(total_bytes) => total_bytes,
        Err(()) => return false,
    };

    info!("RSS feed {}: {} bytes received", url, total_bytes);

    match parser.finish() {
        Ok(feed) => {
            info!(
                "Feed \"{}\": {} items",
                feed.title.as_str(),
                feed.items.len()
            );
            for item in feed.items {
                info!("  - {}", item.title.as_str());
                let _ = buffers.staged_items.push(item);
            }
            true
        }
        Err(e) => {
            error!("RSS parse error: {}", e);
            false
        }
    }
}

fn generate_tls_seed() -> u64 {
    let rng = esp_hal::rng::Rng::new();

    (rng.random() as u64) << 32 | rng.random() as u64
}

async fn read_feed_body<R>(url: &str, mut body: R, parser: &mut RssParser) -> Result<usize, ()>
where
    R: embedded_io_async::Read,
{
    let mut chunk = [0u8; 256];
    let mut total_bytes = 0usize;

    loop {
        let n = match body.read(&mut chunk).await {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) => {
                error!("RSS read error for {}", url);
                return Err(());
            }
        };

        total_bytes += n;

        if let Ok(text) = str::from_utf8(&chunk[..n]) {
            parser.push(text);
        }
    }

    Ok(total_bytes)
}
