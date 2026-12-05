use std::{
    io,
    time::{SystemTime, UNIX_EPOCH},
};

use embedded_graphics::{prelude::*, primitives::Rectangle};
use framebuffer::{DoubleBuffer, PORTRAIT_HEIGHT, PORTRAIT_WIDTH};
use futures::executor::block_on;
use gui::meteogram::Meteogram;
use weather_parser::WeatherSnapshot;

#[path = "utils/display_server.rs"]
mod display_server;

static FRAME_BUFFERS: DoubleBuffer = DoubleBuffer::new(0xFF);

fn main() -> io::Result<()> {
    let forecast = sample_forecast();
    block_on(async {
        let mut back_buffer = FRAME_BUFFERS.write_back().await;
        back_buffer.clear(0xFF);
        Meteogram::new(&forecast)
            .draw_to(
                &mut *back_buffer,
                Rectangle::new(
                    Point::zero(),
                    Size::new(PORTRAIT_WIDTH as u32, PORTRAIT_HEIGHT as u32),
                ),
            )
            .expect("drawing the sample meteogram to the framebuffer cannot fail");
        drop(back_buffer);
        FRAME_BUFFERS.commit().await;
    });

    println!("Open http://127.0.0.1:8081/display to view the sample 24-hour meteogram.");
    println!("Press Ctrl-C to stop the display server.");
    display_server::serve(&FRAME_BUFFERS)
}

fn sample_forecast() -> WeatherSnapshot {
    WeatherSnapshot::new(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| {
                i64::try_from(duration.as_secs())
                    .unwrap_or(i64::MAX)
                    .saturating_sub(3 * 3600)
            })
            .unwrap_or(0),
        core::array::from_fn(|hour| 6.0 + ((hour * 7) % 19) as f32 * 0.5),
        core::array::from_fn(|hour| ((hour * 17) % 101) as u8),
        core::array::from_fn(|hour| {
            if hour % 5 == 0 {
                0.0
            } else {
                ((hour * 3) % 14) as f32 * 0.1
            }
        }),
        core::array::from_fn(|hour| 2.0 + ((hour * 5) % 17) as f32 * 0.5),
        core::array::from_fn(|hour| [0, 1, 2, 3, 45, 51, 61, 71, 80, 85, 95][hour % 11]),
    )
}
