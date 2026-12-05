use std::io;

use embedded_graphics::prelude::*;
use framebuffer::DoubleBuffer;
use futures::executor::block_on;
use gui::{RSS_ITEM_CARD_SIZE, rss_item};
use rss_parser::types::{PubDate, RssItem};

#[path = "utils/display_server.rs"]
mod display_server;

static FRAME_BUFFERS: DoubleBuffer = DoubleBuffer::new(0xFF);

fn main() -> io::Result<()> {
    let items = [
        RssItem {
            title: "This longer example title should wrap across multiple lines without losing any of its words".try_into().unwrap(),
            link: "https://example.com/articles/rss".try_into().unwrap(),
            description: "A longer description is wrapped beside the QR code so the full article summary can be read on the portrait display.".try_into().unwrap(),
            author: "Example Author".try_into().unwrap(),
            pub_date: Some(PubDate::new(2026, 11, 28).unwrap()),
        },
        RssItem {
            title: "Portrait layouts on small displays".try_into().unwrap(),
            link: "https://example.com/articles/portrait-layouts".try_into().unwrap(),
            description: "A second sample demonstrates how separate articles can be arranged as a readable list on the portrait display.".try_into().unwrap(),
            author: "Display Notes".try_into().unwrap(),
            pub_date: Some(PubDate::new(2026, 11, 29).unwrap()),
        },
    ];
    let card_step = RSS_ITEM_CARD_SIZE.height as i32 + 10;
    let items_to_draw = items
        .iter()
        .enumerate()
        .map(|(index, item)| (item, Point::new(5, 5 + index as i32 * card_step)))
        .collect::<Vec<_>>();

    block_on(async {
        let mut back_buffer = FRAME_BUFFERS.write_back().await;
        rss_item::draw_rss_items_to(&mut *back_buffer, &items_to_draw)
            .expect("drawing RSS items to the framebuffer cannot fail");
        drop(back_buffer);
        FRAME_BUFFERS.commit().await;
    });

    display_server::serve(&FRAME_BUFFERS)
}
