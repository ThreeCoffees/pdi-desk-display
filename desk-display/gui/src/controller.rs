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
use weather_parser::WeatherSnapshot;

use crate::{PageNavigationEvent, RssItemList, RssItemListConfig, meteogram::Meteogram};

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

pub struct GuiController {
    active_view: GuiView,
    current_page: usize,
    dirty: bool,
}

impl GuiController {
    /// Creates a controller for managing the active GUI view.
    pub fn new() -> Self {
        Self {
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
    pub fn handle_event(&mut self, event: GuiEvent, rss_items: &[RssItem]) {
        match event {
            GuiEvent::ToggleView => {
                self.active_view = match self.active_view {
                    GuiView::RssItems => GuiView::Weather,
                    GuiView::Weather => GuiView::RssItems,
                };
                self.invalidate();
            }
            GuiEvent::RssPageNavigation(event) if self.active_view == GuiView::RssItems => {
                let mut list = Self::rss_item_list(rss_items, self.current_page);
                let page_changed = list.handle_navigation_event(event);
                self.current_page = list.current_page();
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
    pub async fn draw(
        &mut self,
        double_buffer: &DoubleBuffer,
        rss_items: &[RssItem],
        weather_snapshot: Option<&WeatherSnapshot>,
    ) -> Result<u32, Infallible> {
        if !self.dirty {
            return Ok(double_buffer.version().await);
        }

        {
            let mut back_buffer = double_buffer.write_back().await;
            self.clear_frame(&mut *back_buffer)?;
            match self.active_view {
                GuiView::RssItems => {
                    let list = Self::rss_item_list(rss_items, self.current_page);
                    self.current_page = list.current_page();
                    list.draw_to(&mut *back_buffer, Point::zero())?;
                    Self::draw_page_indicator(
                        &mut *back_buffer,
                        list.current_page(),
                        list.page_count(),
                    )?;
                }
                GuiView::Weather => self.draw_weather_view(&mut *back_buffer, weather_snapshot)?,
            }
        }

        let version = double_buffer.commit().await;
        self.dirty = false;
        Ok(version)
    }

    fn draw_weather_view<T>(
        &self,
        target: &mut T,
        weather_snapshot: Option<&WeatherSnapshot>,
    ) -> Result<(), T::Error>
    where
        T: DrawTarget<Color = BinaryColor>,
    {
        if let Some(snapshot) = weather_snapshot {
            return Meteogram::new(snapshot).draw_to(
                target,
                Rectangle::new(
                    Point::zero(),
                    Size::new(PORTRAIT_WIDTH as u32, PORTRAIT_HEIGHT as u32),
                ),
            );
        }

        let text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
        Text::with_baseline(
            "WEATHER FORECAST",
            Point::new(10, 12),
            text_style,
            Baseline::Top,
        )
        .draw(target)?;
        Text::with_baseline(
            "Forecast data is not available yet.",
            Point::new(10, 38),
            text_style,
            Baseline::Top,
        )
        .draw(target)?;
        Text::with_baseline(
            "The 24-hour chart will appear after the first update.",
            Point::new(10, 56),
            text_style,
            Baseline::Top,
        )
        .draw(target)
        .map(|_| ())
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

impl Default for GuiController {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;
    use heapless::String;
    use rss_parser::types::PubDate;
    use weather_parser::WeatherSnapshot;

    fn sample_item(title: &str) -> RssItem {
        RssItem {
            title: String::try_from(title).unwrap(),
            link: String::try_from("https://example.com/article").unwrap(),
            description: String::try_from("A test RSS item.").unwrap(),
            author: String::try_from("Example Author").unwrap(),
            pub_date: Some(PubDate::new(2026, 11, 28).unwrap()),
        }
    }

    fn sample_weather_snapshot() -> WeatherSnapshot {
        WeatherSnapshot::new(
            1_700_000_000,
            core::array::from_fn(|hour| 8.0 + hour as f32 * 0.4),
            core::array::from_fn(|hour| (hour * 4) as u8),
            core::array::from_fn(|hour| hour as f32 * 0.1),
            core::array::from_fn(|hour| 3.0 + hour as f32 * 0.5),
            core::array::from_fn(|hour| [0, 2, 3, 61, 71, 85, 95][hour % 7]),
        )
    }

    #[test]
    fn events_switch_views_and_navigate_rss_pages() {
        block_on(async {
            let double_buffer = DoubleBuffer::new(0);
            let rss_items = [
                sample_item("first"),
                sample_item("second"),
                sample_item("third"),
                sample_item("fourth"),
                sample_item("fifth"),
            ];
            let mut gui = GuiController::new();

            assert!(gui.is_dirty());
            assert_eq!(gui.active_view(), GuiView::RssItems);
            let page_count = GuiController::rss_item_list(&rss_items, 0).page_count();
            assert!(page_count > 1);
            gui.handle_event(
                GuiEvent::RssPageNavigation(PageNavigationEvent::Next),
                &rss_items,
            );
            assert_eq!(gui.current_page(), 1);
            assert!(gui.is_dirty());
            let mut version = gui.draw(&double_buffer, &rss_items, None).await.unwrap();
            assert!(!gui.is_dirty());
            let rss_frame = double_buffer.read_front().await.as_bytes().to_vec();
            while gui.current_page() + 1 < page_count {
                gui.handle_event(
                    GuiEvent::RssPageNavigation(PageNavigationEvent::Next),
                    &rss_items,
                );
                version = gui.draw(&double_buffer, &rss_items, None).await.unwrap();
            }
            assert_eq!(gui.current_page() + 1, page_count);
            gui.handle_event(
                GuiEvent::RssPageNavigation(PageNavigationEvent::Next),
                &rss_items,
            );
            assert!(!gui.is_dirty());
            assert_eq!(
                gui.draw(&double_buffer, &rss_items, None).await.unwrap(),
                version
            );
            assert_eq!(double_buffer.version().await, version);

            gui.invalidate();
            assert!(gui.is_dirty());
            gui.draw(&double_buffer, &rss_items, None).await.unwrap();
            assert!(!gui.is_dirty());

            gui.handle_event(GuiEvent::ToggleView, &rss_items);
            assert_eq!(gui.active_view(), GuiView::Weather);
            assert!(gui.is_dirty());
            gui.handle_event(
                GuiEvent::RssPageNavigation(PageNavigationEvent::Next),
                &rss_items,
            );
            assert_eq!(gui.current_page() + 1, page_count);
            version = gui.draw(&double_buffer, &rss_items, None).await.unwrap();
            let weather_frame = double_buffer.read_front().await.as_bytes().to_vec();

            assert_eq!(double_buffer.version().await, version);
            assert_ne!(rss_frame, weather_frame);

            gui.handle_event(GuiEvent::ToggleView, &rss_items);
            assert_eq!(gui.active_view(), GuiView::RssItems);
            assert!(gui.is_dirty());
        });
    }

    #[test]
    fn rss_navigation_is_ignored_while_weather_is_active() {
        let rss_items = [
            sample_item("first"),
            sample_item("second"),
            sample_item("third"),
            sample_item("fourth"),
            sample_item("fifth"),
        ];
        let mut gui = GuiController::new();

        gui.handle_event(GuiEvent::ToggleView, &rss_items);
        gui.handle_event(
            GuiEvent::RssPageNavigation(PageNavigationEvent::Next),
            &rss_items,
        );

        assert_eq!(gui.active_view(), GuiView::Weather);
        assert_eq!(gui.current_page(), 0);
    }

    #[test]
    fn replacing_rss_items_clamps_page_and_invalidates_the_view() {
        block_on(async {
            let double_buffer = DoubleBuffer::new(0);
            let rss_items = [
                sample_item("first"),
                sample_item("second"),
                sample_item("third"),
                sample_item("fourth"),
                sample_item("fifth"),
            ];
            let replacement_items = [sample_item("replacement")];
            let mut gui = GuiController::new();

            gui.handle_event(
                GuiEvent::RssPageNavigation(PageNavigationEvent::Next),
                &rss_items,
            );
            gui.handle_event(
                GuiEvent::RssPageNavigation(PageNavigationEvent::Next),
                &rss_items,
            );
            assert!(gui.current_page() > 0);

            gui.invalidate();
            gui.draw(&double_buffer, &replacement_items, None)
                .await
                .unwrap();

            assert_eq!(gui.current_page(), 0);
            assert!(!gui.is_dirty());
        });
    }

    #[test]
    fn weather_view_draws_empty_state_and_forecast_chart() {
        block_on(async {
            let double_buffer = DoubleBuffer::new(0);
            let rss_items = [];
            let mut gui = GuiController::new();
            gui.handle_event(GuiEvent::ToggleView, &rss_items);

            gui.draw(&double_buffer, &rss_items, None).await.unwrap();
            let empty_state = double_buffer.read_front().await.as_bytes().to_vec();
            let empty_state_pixels = count_on_pixels(&empty_state);
            assert!(empty_state_pixels > 0);

            let snapshot = sample_weather_snapshot();
            gui.invalidate();
            gui.draw(&double_buffer, &rss_items, Some(&snapshot))
                .await
                .unwrap();
            let chart = double_buffer.read_front().await.as_bytes().to_vec();

            assert_ne!(empty_state, chart);
            assert!(count_on_pixels(&chart) > empty_state_pixels);
        });
    }

    fn count_on_pixels(frame: &[u8]) -> u32 {
        frame.iter().map(|byte| (!byte).count_ones()).sum::<u32>()
    }
}
