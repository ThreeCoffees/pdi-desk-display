use std::{io, thread};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use framebuffer::DoubleBuffer;
use futures::executor::block_on;
use gui::{AppState, GuiController, GuiEvent, PageNavigationEvent};
use rss_parser::types::RssItem;

#[path = "utils/mod.rs"]
mod utils;

use utils::{display_server, raw_mode::RawMode, sample_item::sample_item};

static FRAME_BUFFERS: DoubleBuffer = DoubleBuffer::new(0xFF);

struct ExampleAppState<'a> {
    rss_items: &'a [RssItem],
}

impl AppState for ExampleAppState<'_> {
    fn with_rss_items(&self, callback: &mut dyn FnMut(&[RssItem])) {
        callback(self.rss_items);
    }
}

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
            "The weather screen is currently a simple placeholder.",
            "Display Notes",
            (2026, 11, 24),
        ),
    ];
    let app_state = ExampleAppState { rss_items: &items };
    let mut controller = GuiController::new(&app_state);

    redraw(&mut controller);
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

        controller.handle_event(gui_event);
        redraw(&mut controller);
    }

    Ok(())
}

fn redraw(controller: &mut GuiController<'_>) {
    block_on(controller.draw(&FRAME_BUFFERS))
        .expect("drawing the active GUI view to the framebuffer cannot fail");
}
