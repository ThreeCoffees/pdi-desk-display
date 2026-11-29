use esp_hal::rng::Rng;
use static_cell::StaticCell;

const RX_BUFFER_SIZE: usize = 4096;
const TLS_BUFFER_SIZE: usize = 16640;

pub(super) struct NetworkBuffers {
    pub(super) rx_buffer: [u8; RX_BUFFER_SIZE],
    pub(super) tls_rx_buffer: [u8; TLS_BUFFER_SIZE],
    pub(super) tls_tx_buffer: [u8; TLS_BUFFER_SIZE],
    pub(super) weather_body_buffer: [u8; weather_parser::MAX_RESPONSE_BYTES],
}

impl NetworkBuffers {
    const fn new() -> Self {
        Self {
            rx_buffer: [0; RX_BUFFER_SIZE],
            tls_rx_buffer: [0; TLS_BUFFER_SIZE],
            tls_tx_buffer: [0; TLS_BUFFER_SIZE],
            weather_body_buffer: [0; weather_parser::MAX_RESPONSE_BYTES],
        }
    }
}

static NETWORK_BUFFERS: StaticCell<NetworkBuffers> = StaticCell::new();

pub(super) fn init_buffers() -> &'static mut NetworkBuffers {
    NETWORK_BUFFERS.init_with(NetworkBuffers::new)
}

pub(super) fn generate_tls_seed() -> u64 {
    let rng = Rng::new();

    (rng.random() as u64) << 32 | rng.random() as u64
}
