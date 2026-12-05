use embedded_graphics::{pixelcolor::BinaryColor, prelude::*};
use rss_parser::types::RssItem;

use crate::{RSS_ITEM_CARD_SIZE, rss_item};

pub struct RssItemListConfig {
    pub margin: u32,
    pub item_spacing: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageNavigationEvent {
    Previous,
    Next,
}

pub struct RssItemList<'a> {
    items: &'a [RssItem],
    config: RssItemListConfig,
    items_per_page: usize,
    current_page: usize,
}

impl<'a> RssItemList<'a> {
    pub fn new(items: &'a [RssItem], screen_size: Size, config: RssItemListConfig) -> Self {
        let available_height = screen_size
            .height
            .saturating_sub(config.margin.saturating_mul(2));

        let card_height = RSS_ITEM_CARD_SIZE.height;
        let card_step = card_height.saturating_add(config.item_spacing);

        let items_per_page = if available_height < card_height {
            1
        } else {
            1 + (available_height - card_height) / card_step
        } as usize;

        Self {
            items,
            config,
            items_per_page,
            current_page: 0,
        }
    }

    pub const fn items_per_page(&self) -> usize {
        self.items_per_page
    }

    pub const fn current_page(&self) -> usize {
        self.current_page
    }

    pub fn page_count(&self) -> usize {
        self.items.len().div_ceil(self.items_per_page)
    }

    /// Replaces the displayed items and clamps the current page to the new page count.
    pub fn set_items(&mut self, items: &'a [RssItem]) {
        self.items = items;
        self.set_current_page(self.current_page);
    }

    /// Selects a page, clamping it to the current item count.
    pub fn set_current_page(&mut self, page: usize) {
        self.current_page = page.min(self.page_count().saturating_sub(1));
    }

    pub fn visible_items(&self) -> &[RssItem] {
        let start = self.current_page * self.items_per_page;
        let end = (start + self.items_per_page).min(self.items.len());

        &self.items[start..end]
    }

    /// Handles page navigation and returns whether the current page changed.
    pub fn handle_navigation_event(&mut self, event: PageNavigationEvent) -> bool {
        let current_page = self.current_page;
        let last_page = self.page_count().saturating_sub(1);

        match event {
            PageNavigationEvent::Previous => {
                self.current_page = self.current_page.saturating_sub(1);
            }
            PageNavigationEvent::Next => {
                self.current_page = self.current_page.saturating_add(1).min(last_page);
            }
        }

        self.current_page != current_page
    }

    pub fn draw_to<T>(&self, target: &mut T, origin: Point) -> Result<(), T::Error>
    where
        T: DrawTarget<Color = BinaryColor>,
    {
        let margin = i32::try_from(self.config.margin).unwrap_or(i32::MAX);
        let spacing = RSS_ITEM_CARD_SIZE
            .height
            .saturating_add(self.config.item_spacing);
        let x = origin.x.saturating_add(margin);

        for (index, item) in self.visible_items().iter().enumerate() {
            let item_offset = spacing.saturating_mul(index as u32);
            let y_offset = self.config.margin.saturating_add(item_offset);
            let y = origin
                .y
                .saturating_add(i32::try_from(y_offset).unwrap_or(i32::MAX));

            rss_item::draw_rss_item_to(target, item, Point::new(x, y))?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use heapless::String;
    use rss_parser::types::PubDate;

    fn sample_item(title: &str) -> RssItem {
        RssItem {
            title: String::try_from(title).unwrap(),
            link: String::try_from("https://example.com/article").unwrap(),
            description: String::try_from("An RSS item for pagination tests.").unwrap(),
            author: String::try_from("Example Author").unwrap(),
            pub_date: Some(PubDate::new(2026, 11, 28).unwrap()),
        }
    }

    fn config(margin: u32, item_spacing: u32) -> RssItemListConfig {
        RssItemListConfig {
            margin,
            item_spacing,
        }
    }

    #[test]
    fn navigation_paginates_in_order_and_keeps_the_last_page_incomplete() {
        let items = [
            sample_item("first"),
            sample_item("second"),
            sample_item("third"),
            sample_item("fourth"),
            sample_item("fifth"),
        ];
        let mut list = RssItemList::new(&items, Size::new(480, 400), config(0, 10));

        assert_eq!(list.page_count(), 3);
        assert_eq!(list.visible_items().len(), 2);
        assert_eq!(list.visible_items()[0].title.as_str(), "first");
        assert_eq!(list.visible_items()[1].title.as_str(), "second");

        assert!(list.handle_navigation_event(PageNavigationEvent::Next));
        assert_eq!(list.current_page(), 1);
        assert_eq!(list.visible_items()[0].title.as_str(), "third");

        assert!(list.handle_navigation_event(PageNavigationEvent::Next));
        assert_eq!(list.current_page(), 2);
        assert_eq!(list.visible_items().len(), 1);
        assert_eq!(list.visible_items()[0].title.as_str(), "fifth");

        assert!(!list.handle_navigation_event(PageNavigationEvent::Next));
        assert_eq!(list.current_page(), 2);
        assert!(list.handle_navigation_event(PageNavigationEvent::Previous));
        assert_eq!(list.current_page(), 1);
    }

    #[test]
    fn empty_list_has_no_pages_and_navigation_is_safe() {
        let mut list = RssItemList::new(&[], Size::new(480, 400), config(0, 10));
        let mut framebuffer = framebuffer::FrameBuffer::new(0xFF);

        assert_eq!(list.page_count(), 0);
        assert!(list.visible_items().is_empty());
        list.draw_to(&mut framebuffer, Point::zero()).unwrap();
        assert!(!list.handle_navigation_event(PageNavigationEvent::Next));
        assert_eq!(list.current_page(), 0);
        assert!(!list.handle_navigation_event(PageNavigationEvent::Previous));
        assert_eq!(list.current_page(), 0);
    }

    #[test]
    fn draw_to_applies_outer_margin_and_spacing_between_cards() {
        let items = [sample_item("first"), sample_item("second")];
        let list = RssItemList::new(&items, Size::new(480, 800), config(7, 11));
        let mut framebuffer = framebuffer::FrameBuffer::new(0xFF);

        list.draw_to(&mut framebuffer, Point::new(3, 5)).unwrap();

        assert_eq!(portrait_pixel(&framebuffer, 10, 12), BinaryColor::On);
        assert_eq!(portrait_pixel(&framebuffer, 10, 207), BinaryColor::Off);
        assert_eq!(portrait_pixel(&framebuffer, 10, 213), BinaryColor::On);
    }

    #[test]
    fn items_per_page_is_calculated_from_screen_size_and_layout() {
        let list = RssItemList::new(&[], Size::new(480, 800), config(8, 10));

        assert_eq!(list.items_per_page(), 3);
    }

    #[test]
    fn items_per_page_respects_bottom_margin_and_spacing() {
        let fits_two = RssItemList::new(&[], Size::new(480, 406), config(8, 10));
        let fits_one = RssItemList::new(&[], Size::new(480, 405), config(8, 10));

        assert_eq!(fits_two.items_per_page(), 2);
        assert_eq!(fits_one.items_per_page(), 1);
    }

    #[test]
    fn at_least_one_item_remains_navigable_when_card_exceeds_screen_height() {
        let items = [sample_item("first"), sample_item("second")];
        let mut list = RssItemList::new(&items, Size::new(100, 10), config(20, 10));

        assert_eq!(list.items_per_page(), 1);
        assert_eq!(list.page_count(), 2);
        assert!(list.handle_navigation_event(PageNavigationEvent::Next));
        assert_eq!(list.visible_items()[0].title.as_str(), "second");
    }

    fn portrait_pixel(framebuffer: &framebuffer::FrameBuffer, x: usize, y: usize) -> BinaryColor {
        framebuffer
            .get_pixel(y, framebuffer::HEIGHT - 1 - x)
            .unwrap()
    }
}
