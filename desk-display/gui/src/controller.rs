use core::convert::Infallible;

use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
    text::{Baseline, Text},
};
use framebuffer::{DoubleBuffer, PORTRAIT_HEIGHT, PORTRAIT_WIDTH};
use rss_parser::types::RssItem;

use crate::{PageNavigationEvent, RssItemList, RssItemListConfig};

/// Provides the data the GUI needs from the application state.
pub trait AppState {
    /// Returns the RSS items to display.
    fn rss_items(&self) -> &[RssItem];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// The currently selected screen.
pub enum GuiView {
    RssItems,
    Weather,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// An event that can be handled by the GUI controller.
pub enum GuiEvent {
    /// Switches between the RSS and weather views.
    ToggleView,
    /// Changes pages in the RSS list when that view is active.
    RssPageNavigation(PageNavigationEvent),
}

pub struct GuiController<'a> {
    active_view: GuiView,
    rss_item_list: RssItemList<'a>,
    dirty: bool,
}

impl<'a> GuiController<'a> {
    /// Creates a controller borrowing RSS items from the application state.
    ///
    /// The application state and its RSS storage must outlive the controller.
    pub fn new<State: AppState>(app_state: &'a State) -> Self {
        let rss_item_list = RssItemList::new(
            app_state.rss_items(),
            Size::new(PORTRAIT_WIDTH as u32, PORTRAIT_HEIGHT as u32),
            RssItemListConfig {
                margin: 5,
                item_spacing: 10,
            },
        );

        Self {
            active_view: GuiView::RssItems,
            rss_item_list,
            dirty: true,
        }
    }

    /// Returns the currently selected view.
    pub const fn active_view(&self) -> GuiView {
        self.active_view
    }

    /// Returns whether the active view needs to be drawn and committed.
    pub const fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Marks the active view as needing redraw, for example after in-place data changes.
    pub fn invalidate(&mut self) {
        self.dirty = true;
    }

    /// Replaces the RSS items and clamps the current page to the new item count.
    pub fn set_rss_items(&mut self, items: &'a [RssItem]) {
        self.rss_item_list.set_items(items);
        self.invalidate();
    }

    /// Updates the controller state in response to a GUI event.
    pub fn handle_event(&mut self, event: GuiEvent) {
        match event {
            GuiEvent::ToggleView => {
                self.active_view = match self.active_view {
                    GuiView::RssItems => GuiView::Weather,
                    GuiView::Weather => GuiView::RssItems,
                };
                self.invalidate();
            }
            GuiEvent::RssPageNavigation(event) if self.active_view == GuiView::RssItems => {
                if self.rss_item_list.handle_navigation_event(event) {
                    self.invalidate();
                }
            }
            GuiEvent::RssPageNavigation(_) => {}
        }
    }

    /// Draws and commits the active view if dirty, returning the current frame version.
    ///
    /// When clean, returns the buffer's current version without committing a new frame.
    pub async fn draw(&mut self, double_buffer: &DoubleBuffer) -> Result<u32, Infallible> {
        if !self.dirty {
            return Ok(double_buffer.version().await);
        }

        {
            let mut back_buffer = double_buffer.write_back().await;
            self.clear_frame(&mut *back_buffer)?;
            match self.active_view {
                GuiView::RssItems => self
                    .rss_item_list
                    .draw_to(&mut *back_buffer, Point::zero())?,
                GuiView::Weather => self.draw_weather_view(&mut *back_buffer)?,
            }
        }

        let version = double_buffer.commit().await;
        self.dirty = false;
        Ok(version)
    }

    fn draw_weather_view<T>(&self, target: &mut T) -> Result<(), T::Error>
    where
        T: DrawTarget<Color = BinaryColor>,
    {
        let text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
        Text::with_baseline("Weather view", Point::new(5, 5), text_style, Baseline::Top)
            .draw(target)?;

        Ok(())
    }

    fn clear_frame<T>(&self, target: &mut T) -> Result<(), T::Error>
    where
        T: DrawTarget<Color = BinaryColor>,
    {
        Rectangle::new(
            Point::zero(),
            Size::new(PORTRAIT_WIDTH as u32, PORTRAIT_HEIGHT as u32),
        )
        .into_styled(PrimitiveStyle::with_fill(BinaryColor::Off))
        .draw(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;
    use heapless::String;
    use rss_parser::types::PubDate;

    struct TestAppState {
        rss_items: [RssItem; 5],
    }

    impl AppState for TestAppState {
        fn rss_items(&self) -> &[RssItem] {
            &self.rss_items
        }
    }

    fn sample_item(title: &str) -> RssItem {
        RssItem {
            title: String::try_from(title).unwrap(),
            link: String::try_from("https://example.com/article").unwrap(),
            description: String::try_from("A test RSS item.").unwrap(),
            author: String::try_from("Example Author").unwrap(),
            pub_date: Some(PubDate::new(2026, 11, 28).unwrap()),
        }
    }

    #[test]
    fn events_switch_views_and_navigate_rss_pages() {
        block_on(async {
            let double_buffer = DoubleBuffer::new(0);
            let app_state = TestAppState {
                rss_items: [
                    sample_item("first"),
                    sample_item("second"),
                    sample_item("third"),
                    sample_item("fourth"),
                    sample_item("fifth"),
                ],
            };
            let mut gui = GuiController::new(&app_state);

            assert!(gui.is_dirty());
            assert_eq!(gui.active_view(), GuiView::RssItems);
            assert!(gui.rss_item_list.page_count() > 1);
            gui.handle_event(GuiEvent::RssPageNavigation(PageNavigationEvent::Next));
            assert_eq!(gui.rss_item_list.current_page(), 1);
            assert!(gui.is_dirty());
            assert_eq!(gui.draw(&double_buffer).await.unwrap(), 1);
            assert!(!gui.is_dirty());
            let rss_frame = double_buffer.read_front().await.as_bytes().to_vec();
            assert_eq!(
                gui.rss_item_list.current_page() + 1,
                gui.rss_item_list.page_count()
            );
            gui.handle_event(GuiEvent::RssPageNavigation(PageNavigationEvent::Next));
            assert!(!gui.is_dirty());
            assert_eq!(gui.draw(&double_buffer).await.unwrap(), 1);
            assert_eq!(double_buffer.version().await, 1);

            gui.invalidate();
            assert!(gui.is_dirty());
            assert_eq!(gui.draw(&double_buffer).await.unwrap(), 2);
            assert!(!gui.is_dirty());

            gui.handle_event(GuiEvent::ToggleView);
            assert_eq!(gui.active_view(), GuiView::Weather);
            assert!(gui.is_dirty());
            gui.handle_event(GuiEvent::RssPageNavigation(PageNavigationEvent::Next));
            assert_eq!(gui.rss_item_list.current_page(), 1);
            assert_eq!(gui.draw(&double_buffer).await.unwrap(), 3);
            let weather_frame = double_buffer.read_front().await.as_bytes().to_vec();

            assert_eq!(double_buffer.version().await, 3);
            assert_ne!(rss_frame, weather_frame);

            gui.handle_event(GuiEvent::ToggleView);
            assert_eq!(gui.active_view(), GuiView::RssItems);
            assert!(gui.is_dirty());
        });
    }

    #[test]
    fn rss_navigation_is_ignored_while_weather_is_active() {
        let app_state = TestAppState {
            rss_items: [
                sample_item("first"),
                sample_item("second"),
                sample_item("third"),
                sample_item("fourth"),
                sample_item("fifth"),
            ],
        };
        let mut gui = GuiController::new(&app_state);

        gui.handle_event(GuiEvent::ToggleView);
        gui.handle_event(GuiEvent::RssPageNavigation(PageNavigationEvent::Next));

        assert_eq!(gui.active_view(), GuiView::Weather);
        assert_eq!(gui.rss_item_list.current_page(), 0);
    }

    #[test]
    fn replacing_rss_items_clamps_page_and_invalidates_the_view() {
        let app_state = TestAppState {
            rss_items: [
                sample_item("first"),
                sample_item("second"),
                sample_item("third"),
                sample_item("fourth"),
                sample_item("fifth"),
            ],
        };
        let replacement_items = [sample_item("replacement")];
        let mut gui = GuiController::new(&app_state);

        gui.handle_event(GuiEvent::RssPageNavigation(PageNavigationEvent::Next));
        gui.handle_event(GuiEvent::RssPageNavigation(PageNavigationEvent::Next));
        gui.handle_event(GuiEvent::RssPageNavigation(PageNavigationEvent::Next));
        assert!(gui.rss_item_list.current_page() > 0);

        gui.set_rss_items(&replacement_items);

        assert_eq!(gui.rss_item_list.current_page(), 0);
        assert!(gui.is_dirty());
    }
}
