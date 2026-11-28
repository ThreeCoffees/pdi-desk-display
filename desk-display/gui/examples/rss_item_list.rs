use std::{io, thread};

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal,
};
use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
    text::{
        Baseline, Text,
        renderer::{CharacterStyle, TextRenderer},
    },
};
use framebuffer::{DoubleBuffer, PORTRAIT_HEIGHT, PORTRAIT_WIDTH};
use futures::executor::block_on;
use gui::{PageNavigationEvent, RssItemList, RssItemListConfig};
use rss_parser::types::{PubDate, RssItem};

#[path = "utils/display_server.rs"]
mod display_server;

static FRAME_BUFFERS: DoubleBuffer = DoubleBuffer::new(0xFF);

fn main() -> io::Result<()> {
    let items = [
        sample_item(
            "Pagination with embedded graphics",
            "https://example.com/articles/embedded-graphics",
            "This example displays RSS cards through the gui crate and lets you navigate between pages using the keyboard.",
            "Example Author",
            (2026, 11, 28),
        ),
        sample_item(
            "Building readable portrait layouts",
            "https://example.com/articles/portrait-layouts",
            "Cards remain in their original order and are drawn from the top of the display downward.",
            "Display Notes",
            (2026, 11, 27),
        ),
        sample_item(
            "Configurable spacing between cards",
            "https://example.com/articles/card-spacing",
            "The list applies its configured outer margin and vertical spacing when drawing each card.",
            "Layout Team",
            (2026, 11, 26),
        ),
        sample_item(
            "An incomplete final page",
            "https://example.com/articles/incomplete-page",
            "There are five sample items and the screen fits three cards per page, so the final page is incomplete.",
            "Example Author",
            (2026, 11, 25),
        ),
        sample_item(
            "Try the previous-page key",
            "https://example.com/articles/previous-page",
            "Use the left arrow to go back and the right arrow to advance through the pages.",
            "Display Notes",
            (2026, 11, 24),
        ),
    ];
    let mut list = RssItemList::new(
        &items,
        Size::new(PORTRAIT_WIDTH as u32, PORTRAIT_HEIGHT as u32),
        RssItemListConfig {
            margin: 5,
            item_spacing: 10,
        },
    );

    redraw(&list);
    thread::spawn(|| {
        if let Err(error) = display_server::serve(&FRAME_BUFFERS) {
            eprintln!("Display server stopped: {error}");
        }
    });

    println!("Display available at http://127.0.0.1:8081/display");
    println!("Use the left/right arrow keys to change pages; press q or Esc to quit.");

    let _raw_mode = RawMode::enable()?;
    loop {
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }

        let navigation_event = match key.code {
            KeyCode::Left => PageNavigationEvent::Previous,
            KeyCode::Right => PageNavigationEvent::Next,
            KeyCode::Char('q') | KeyCode::Esc => break,
            _ => continue,
        };

        let previous_page = list.current_page();
        list.handle_navigation_event(navigation_event);
        if list.current_page() != previous_page {
            redraw(&list);
            println!("Page {} of {}", list.current_page() + 1, list.page_count());
        }
    }

    Ok(())
}

fn sample_item(
    title: &str,
    link: &str,
    description: &str,
    author: &str,
    date: (u16, u8, u8),
) -> RssItem {
    RssItem {
        title: title.try_into().unwrap(),
        link: link.try_into().unwrap(),
        description: description.try_into().unwrap(),
        author: author.try_into().unwrap(),
        pub_date: Some(PubDate::new(date.0, date.1, date.2).unwrap()),
    }
}

fn redraw(list: &RssItemList<'_>) {
    block_on(async {
        {
            let mut back_buffer = FRAME_BUFFERS.write_back().await;
            back_buffer.clear(0xFF);
            list.draw_to(&mut *back_buffer, Point::zero())
                .expect("drawing RSS items to the framebuffer cannot fail");
            let page_count = list.page_count();
            let current_page = if page_count == 0 {
                0
            } else {
                list.current_page() + 1
            };
            let pagination = format!("{current_page}/{page_count}");
            let mut text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
            text_style.set_background_color(Some(BinaryColor::Off));
            let text_size = text_style
                .measure_string(&pagination, Point::zero(), Baseline::Bottom)
                .bounding_box
                .size;
            let text_position = Point::new(
                PORTRAIT_WIDTH as i32 - 10 - text_size.width as i32,
                PORTRAIT_HEIGHT as i32 - 10,
            );
            let text_bounds = text_style
                .measure_string(&pagination, text_position, Baseline::Bottom)
                .bounding_box;
            Rectangle::new(
                Point::new(text_bounds.top_left.x - 5, text_bounds.top_left.y - 5),
                Size::new(text_size.width + 10, text_size.height + 10),
            )
            .into_styled(PrimitiveStyle::with_fill(BinaryColor::Off))
            .draw(&mut *back_buffer)
            .expect("drawing pagination background to the framebuffer cannot fail");
            Text::with_baseline(&pagination, text_position, text_style, Baseline::Bottom)
                .draw(&mut *back_buffer)
                .expect("drawing pagination status to the framebuffer cannot fail");
        }

        FRAME_BUFFERS.commit().await;
    });
}

struct RawMode;

impl RawMode {
    fn enable() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
    }
}
