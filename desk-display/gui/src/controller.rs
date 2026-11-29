use core::convert::Infallible;
use core::fmt::Write as _;

use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
    text::{Baseline, Text, renderer::TextRenderer},
};
use framebuffer::{DoubleBuffer, PORTRAIT_HEIGHT, PORTRAIT_WIDTH};
use heapless::String;
use rss_parser::types::RssItem;

use crate::{PageNavigationEvent, RssItemList, RssItemListConfig};

/// Provides the data the GUI needs from the application state.
pub trait AppState {
    /// Provides RSS items for the duration of the callback.
    fn with_rss_items(&self, callback: &mut dyn FnMut(&[RssItem]));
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
    app_state: &'a dyn AppState,
    active_view: GuiView,
    current_page: usize,
    dirty: bool,
}

impl<'a> GuiController<'a> {
    /// Creates a controller that reads RSS items from the application state when needed.
    pub fn new(app_state: &'a dyn AppState) -> Self {
        Self {
            app_state,
            active_view: GuiView::RssItems,
            current_page: 0,
            dirty: true,
        }
    }

    fn rss_item_list<'b>(items: &'b [RssItem], current_page: usize) -> RssItemList<'b> {
        let mut list = RssItemList::new(
            items,
            Size::new(PORTRAIT_WIDTH as u32, PORTRAIT_HEIGHT as u32),
            RssItemListConfig {
                margin: 5,
                item_spacing: 10,
            },
        );
        list.set_current_page(current_page);
        list
    }

    /// Returns the currently selected RSS page.
    pub const fn current_page(&self) -> usize {
        self.current_page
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
                let mut current_page = self.current_page;
                let mut page_changed = false;
                self.app_state.with_rss_items(&mut |items| {
                    let mut list = Self::rss_item_list(items, current_page);
                    page_changed = list.handle_navigation_event(event);
                    current_page = list.current_page();
                });
                self.current_page = current_page;
                if page_changed {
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
                GuiView::RssItems => {
                    let mut current_page = self.current_page;
                    let mut draw_result = Ok(());
                    self.app_state.with_rss_items(&mut |items| {
                        let list = Self::rss_item_list(items, current_page);
                        current_page = list.current_page();
                        draw_result = list.draw_to(&mut *back_buffer, Point::zero());
                        if draw_result.is_ok() {
                            draw_result = Self::draw_page_indicator(
                                &mut *back_buffer,
                                list.current_page(),
                                list.page_count(),
                            );
                        }
                    });
                    self.current_page = current_page;
                    draw_result?;
                }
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

    fn draw_page_indicator<T>(
        target: &mut T,
        current_page: usize,
        page_count: usize,
    ) -> Result<(), T::Error>
    where
        T: DrawTarget<Color = BinaryColor>,
    {
        let mut text = String::<48>::new();
        let current_page = if page_count == 0 { 0 } else { current_page + 1 };
        let _ = write!(text, "{current_page}/{page_count}");
        let text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
        let text_size = text_style
            .measure_string(text.as_str(), Point::zero(), Baseline::Bottom)
            .bounding_box
            .size;
        let text_position = Point::new(
            PORTRAIT_WIDTH as i32 - 10 - text_size.width as i32,
            PORTRAIT_HEIGHT as i32 - 10,
        );
        let text_bounds = text_style
            .measure_string(text.as_str(), text_position, Baseline::Bottom)
            .bounding_box;

        Rectangle::new(
            Point::new(text_bounds.top_left.x - 5, text_bounds.top_left.y - 5),
            Size::new(text_size.width + 10, text_size.height + 10),
        )
        .into_styled(PrimitiveStyle::with_fill(BinaryColor::Off))
        .draw(target)?;

        Text::with_baseline(text.as_str(), text_position, text_style, Baseline::Bottom)
            .draw(target)
            .map(|_| ())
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
    use core::cell::RefCell;
    use futures::executor::block_on;
    use heapless::{String, Vec};
    use rss_parser::types::PubDate;

    struct TestAppState {
        rss_items: RefCell<Vec<RssItem, 5>>,
    }

    impl TestAppState {
        fn new(items: [RssItem; 5]) -> Self {
            let mut rss_items = Vec::new();
            for item in items {
                rss_items.push(item).unwrap();
            }
            Self {
                rss_items: RefCell::new(rss_items),
            }
        }

        fn replace_rss_items(&self, items: &[RssItem]) {
            let mut replacement = Vec::new();
            for item in items {
                replacement.push(item.clone()).unwrap();
            }
            *self.rss_items.borrow_mut() = replacement;
        }
    }

    impl AppState for TestAppState {
        fn with_rss_items(&self, callback: &mut dyn FnMut(&[RssItem])) {
            callback(self.rss_items.borrow().as_slice());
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
            let app_state = TestAppState::new([
                sample_item("first"),
                sample_item("second"),
                sample_item("third"),
                sample_item("fourth"),
                sample_item("fifth"),
            ]);
            let mut gui = GuiController::new(&app_state);

            assert!(gui.is_dirty());
            assert_eq!(gui.active_view(), GuiView::RssItems);
            let page_count = {
                let mut page_count = 0;
                app_state.with_rss_items(&mut |items| {
                    page_count = GuiController::rss_item_list(items, 0).page_count();
                });
                page_count
            };
            assert!(page_count > 1);
            gui.handle_event(GuiEvent::RssPageNavigation(PageNavigationEvent::Next));
            assert_eq!(gui.current_page(), 1);
            assert!(gui.is_dirty());
            let mut version = gui.draw(&double_buffer).await.unwrap();
            assert!(!gui.is_dirty());
            let rss_frame = double_buffer.read_front().await.as_bytes().to_vec();
            while gui.current_page() + 1 < page_count {
                gui.handle_event(GuiEvent::RssPageNavigation(PageNavigationEvent::Next));
                version = gui.draw(&double_buffer).await.unwrap();
            }
            assert_eq!(gui.current_page() + 1, page_count);
            gui.handle_event(GuiEvent::RssPageNavigation(PageNavigationEvent::Next));
            assert!(!gui.is_dirty());
            assert_eq!(gui.draw(&double_buffer).await.unwrap(), version);
            assert_eq!(double_buffer.version().await, version);

            gui.invalidate();
            assert!(gui.is_dirty());
            gui.draw(&double_buffer).await.unwrap();
            assert!(!gui.is_dirty());

            gui.handle_event(GuiEvent::ToggleView);
            assert_eq!(gui.active_view(), GuiView::Weather);
            assert!(gui.is_dirty());
            gui.handle_event(GuiEvent::RssPageNavigation(PageNavigationEvent::Next));
            assert_eq!(gui.current_page() + 1, page_count);
            version = gui.draw(&double_buffer).await.unwrap();
            let weather_frame = double_buffer.read_front().await.as_bytes().to_vec();

            assert_eq!(double_buffer.version().await, version);
            assert_ne!(rss_frame, weather_frame);

            gui.handle_event(GuiEvent::ToggleView);
            assert_eq!(gui.active_view(), GuiView::RssItems);
            assert!(gui.is_dirty());
        });
    }

    #[test]
    fn rss_navigation_is_ignored_while_weather_is_active() {
        let app_state = TestAppState::new([
            sample_item("first"),
            sample_item("second"),
            sample_item("third"),
            sample_item("fourth"),
            sample_item("fifth"),
        ]);
        let mut gui = GuiController::new(&app_state);

        gui.handle_event(GuiEvent::ToggleView);
        gui.handle_event(GuiEvent::RssPageNavigation(PageNavigationEvent::Next));

        assert_eq!(gui.active_view(), GuiView::Weather);
        assert_eq!(gui.current_page(), 0);
    }

    #[test]
    fn replacing_rss_items_clamps_page_and_invalidates_the_view() {
        block_on(async {
            let double_buffer = DoubleBuffer::new(0);
            let app_state = TestAppState::new([
                sample_item("first"),
                sample_item("second"),
                sample_item("third"),
                sample_item("fourth"),
                sample_item("fifth"),
            ]);
            let replacement_items = [sample_item("replacement")];
            let mut gui = GuiController::new(&app_state);

            gui.handle_event(GuiEvent::RssPageNavigation(PageNavigationEvent::Next));
            gui.handle_event(GuiEvent::RssPageNavigation(PageNavigationEvent::Next));
            assert!(gui.current_page() > 0);

            app_state.replace_rss_items(&replacement_items);
            gui.invalidate();
            gui.draw(&double_buffer).await.unwrap();

            assert_eq!(gui.current_page(), 0);
            assert!(!gui.is_dirty());
        });
    }
}
