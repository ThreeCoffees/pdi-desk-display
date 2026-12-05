use std::{
    io, thread,
    time::{SystemTime, UNIX_EPOCH},
};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use framebuffer::DoubleBuffer;
use futures::executor::block_on;
use gui::{GuiController, GuiEvent, PageNavigationEvent};
use rss_parser::types::RssItem;
use weather_parser::WeatherSnapshot;

#[path = "utils/mod.rs"]
mod utils;

use utils::{display_server, raw_mode::RawMode, sample_item::sample_item};

static FRAME_BUFFERS: DoubleBuffer = DoubleBuffer::new(0xFF);

fn main() -> io::Result<()> {
    let items = [
        sample_item(
            "Pagination with embedded graphics",
            "https://example.com/articles/embedded-graphics",
            "The GUI controller renders the RSS list and handles view changes through events.",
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
            "Use the arrow keys to browse the RSS items provided by the application state.",
            "Example Author",
            (2026, 11, 25),
        ),
        sample_item(
            "Try the previous-page key",
            "https://example.com/articles/previous-page",
            "The weather view now displays the application's 24-hour forecast as a meteogram.",
            "Display Notes",
            (2026, 11, 24),
        ),
    ];
    let weather_snapshot = sample_weather_snapshot();
    let mut controller = GuiController::new();

    redraw(&mut controller, &items, &weather_snapshot);
    thread::spawn(|| {
        if let Err(error) = display_server::serve(&FRAME_BUFFERS) {
            eprintln!("Display server stopped: {error}");
        }
    });

    println!("Display available at http://127.0.0.1:8081/display");
    println!("Use left/right arrows to change RSS pages, t to toggle views, or q/Esc to quit.");

    let _raw_mode = RawMode::enable()?;
    loop {
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }

        let gui_event = match key.code {
            KeyCode::Left => GuiEvent::RssPageNavigation(PageNavigationEvent::Previous),
            KeyCode::Right => GuiEvent::RssPageNavigation(PageNavigationEvent::Next),
            KeyCode::Char('t') => GuiEvent::ToggleView,
            KeyCode::Char('q') | KeyCode::Esc => break,
            _ => continue,
        };

        controller.handle_event(gui_event, &items);
        redraw(&mut controller, &items, &weather_snapshot);
    }

    Ok(())
}

fn redraw(
    controller: &mut GuiController,
    rss_items: &[RssItem],
    weather_snapshot: &WeatherSnapshot,
) {
    block_on(controller.draw(&FRAME_BUFFERS, rss_items, Some(weather_snapshot)))
        .expect("drawing the active GUI view to the framebuffer cannot fail");
}

fn sample_weather_snapshot() -> WeatherSnapshot {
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
