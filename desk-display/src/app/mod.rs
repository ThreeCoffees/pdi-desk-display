pub mod events;
pub mod state;

use gui::{GuiController, GuiEvent, PageNavigationEvent};

use crate::{
    app::{
        events::{AppEffect, ButtonId},
        state::AppState,
    },
    display::DISPLAY,
};

pub async fn run(app_state: &AppState) -> ! {
    let mut gui_controller = GuiController::new();
    {
        let rss_items = app_state.rss_items();
        let weather_snapshot = app_state.weather_snapshot();
        gui_controller
            .draw(&DISPLAY, &rss_items, weather_snapshot.as_ref())
            .await
            .unwrap();
    }

    loop {
        match app_state.apply_event(events::APP_EVENTS.receive().await) {
            AppEffect::Redraw => {
                gui_controller.invalidate();
                let rss_items = app_state.rss_items();
                let weather_snapshot = app_state.weather_snapshot();
                gui_controller
                    .draw(&DISPLAY, &rss_items, weather_snapshot.as_ref())
                    .await
                    .unwrap();
            }
            AppEffect::ButtonPressed(button) => {
                let rss_items = app_state.rss_items();
                let weather_snapshot = app_state.weather_snapshot();
                gui_controller.handle_event(gui_event_for_button(button), &rss_items);
                gui_controller
                    .draw(&DISPLAY, &rss_items, weather_snapshot.as_ref())
                    .await
                    .unwrap();
            }
        }
    }
}

fn gui_event_for_button(button: ButtonId) -> GuiEvent {
    match button {
        ButtonId::First => GuiEvent::RssPageNavigation(PageNavigationEvent::Previous),
        ButtonId::Second => GuiEvent::RssPageNavigation(PageNavigationEvent::Next),
        ButtonId::Third => GuiEvent::ToggleView,
    }
}
