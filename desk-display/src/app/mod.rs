pub mod events;
pub mod state;

use gui::{GuiController, GuiEvent, PageNavigationEvent};

use crate::{
    app::{
        events::{AppEvent, ButtonId},
        state::AppState,
    },
    display::DISPLAY,
};

pub async fn run(app_state: &AppState) -> ! {
    let mut gui_controller = GuiController::new(app_state);
    gui_controller.draw(&DISPLAY).await.unwrap();

    loop {
        match events::APP_EVENTS.receive().await {
            AppEvent::RssUpdate(update) => {
                if app_state.apply_rss_update(update) {
                    gui_controller.invalidate();
                    gui_controller.draw(&DISPLAY).await.unwrap();
                }
            }
            AppEvent::ButtonPressed(button) => {
                gui_controller.handle_event(gui_event_for_button(button));
                gui_controller.draw(&DISPLAY).await.unwrap();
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
