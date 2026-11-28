use embedded_graphics::{
    mono_font::{
        MonoTextStyle,
        ascii::{FONT_6X10, FONT_6X13_BOLD},
    },
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
    text::{Baseline, Text, renderer::TextRenderer},
};
use embedded_text::{
    TextBox,
    style::{TextBoxStyle, TextBoxStyleBuilder},
};
use rss_parser::types::RssItem;

use crate::qr_code::{self, QrCodeLayout};

/// Dimensions of an RSS item card in portrait pixels.
pub const RSS_ITEM_CARD_SIZE: Size = Size::new(470, 190);

const MARGIN: u32 = 12;
const TITLE_TOP: u32 = 12;
const AUTHOR_TOP: u32 = 31;
const SEPARATOR_Y: u32 = 48;
const BODY_TOP: u32 = 58;
const WRAPPED_TEXT_BOX_STYLE: TextBoxStyle =
    TextBoxStyleBuilder::new().leading_spaces(false).build();

#[derive(Clone, Copy)]
struct CardLayout {
    area: Rectangle,
    margin: u32,
}

impl CardLayout {
    fn new(area: Rectangle) -> Option<Self> {
        if area.size.width == 0 || area.size.height == 0 {
            return None;
        }

        Some(Self {
            area,
            margin: MARGIN.min(
                area.size
                    .width
                    .saturating_sub(1)
                    .min(area.size.height.saturating_sub(1))
                    / 2,
            ),
        })
    }

    fn width(&self) -> u32 {
        self.area.size.width
    }

    fn height(&self) -> u32 {
        self.area.size.height
    }
}

/// Draws one fixed-size RSS item card at the specified origin.
pub fn draw_rss_item_to<T>(target: &mut T, item: &RssItem, origin: Point) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    draw_rss_item_in_area_to(target, item, Rectangle::new(origin, RSS_ITEM_CARD_SIZE))
}

/// Draws RSS item cards at their specified origins on a target.
pub fn draw_rss_items_to<T>(target: &mut T, items: &[(&RssItem, Point)]) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    for &(item, origin) in items {
        draw_rss_item_to(target, item, origin)?;
    }

    Ok(())
}

fn draw_rss_item_in_area_to<T>(
    target: &mut T,
    item: &RssItem,
    area: Rectangle,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    let Some(layout) = CardLayout::new(area) else {
        return Ok(());
    };
    let local_area = Rectangle::new(Point::zero(), area.size);
    let mut translated_target = target.translated(area.top_left);
    let mut target = translated_target.clipped(&local_area);

    draw_card_background(&mut target, &layout)?;
    let qr = qr_code::draw_qr_code(&mut target, item.link.as_str(), qr_area(&layout))?;
    let title_offset = draw_header(&mut target, item, &layout, qr)?;
    let body_top = BODY_TOP.saturating_add(title_offset);
    let content_bottom = layout.height().saturating_sub(layout.margin);
    let description_bounds = Rectangle::new(
        Point::new(layout.margin as i32, body_top as i32),
        Size::new(
            layout.width().saturating_sub(2 * layout.margin),
            content_bottom.saturating_sub(body_top),
        ),
    );
    draw_description(
        &mut target,
        item.description.as_str(),
        qr,
        description_bounds,
    )?;
    Ok(())
}

fn draw_card_background<T>(target: &mut T, layout: &CardLayout) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    Rectangle::new(Point::zero(), layout.area.size)
        .into_styled(PrimitiveStyle::with_fill(BinaryColor::Off))
        .draw(target)?;

    Rectangle::new(Point::zero(), layout.area.size)
        .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
        .draw(target)
}

fn qr_area(layout: &CardLayout) -> Rectangle {
    Rectangle::new(
        Point::new(layout.margin as i32, TITLE_TOP as i32),
        Size::new(
            layout.width().saturating_sub(2 * layout.margin),
            layout
                .height()
                .saturating_sub(TITLE_TOP.saturating_add(layout.margin)),
        ),
    )
}

fn draw_header<T>(
    target: &mut T,
    item: &RssItem,
    layout: &CardLayout,
    qr: Option<QrCodeLayout>,
) -> Result<u32, T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    let title_style = MonoTextStyle::new(&FONT_6X13_BOLD, BinaryColor::On);
    let text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let date_text = item.pub_date.map(|date| date.as_text());
    let date = date_text.as_ref().map_or("", |date| date.as_str());
    let date_width = text_style
        .measure_string(date, Point::zero(), Baseline::Top)
        .bounding_box
        .size
        .width;
    let separator_end = qr.map_or((layout.width() - layout.margin) as i32, |qr| {
        qr.left.saturating_sub(8)
    });
    let date_right = qr.map_or((layout.width() - layout.margin) as i32, |qr| qr.left);
    let date_x = date_right.saturating_sub(date_width as i32);
    let title_bounds = Rectangle::new(
        Point::new(layout.margin as i32, TITLE_TOP as i32),
        Size::new(
            date_x.saturating_sub(layout.margin as i32).max(0) as u32,
            layout
                .height()
                .saturating_sub(TITLE_TOP.saturating_add(layout.margin)),
        ),
    );
    let title_height = draw_title(target, item.title.as_str(), title_bounds, title_style)?;
    let title_offset = if title_height == 0 {
        0
    } else {
        title_height.saturating_sub(title_style.line_height())
    };

    Text::with_baseline(
        date,
        Point::new(date_x, TITLE_TOP as i32),
        text_style,
        Baseline::Top,
    )
    .draw(target)?;

    let author_limit = (separator_end.saturating_sub(layout.margin as i32).max(0) as u32)
        / FONT_6X10.character_size.width;
    let author = take_chars(item.author.as_str(), author_limit);
    Text::with_baseline(
        author,
        Point::new(layout.margin as i32, (AUTHOR_TOP + title_offset) as i32),
        text_style,
        Baseline::Top,
    )
    .draw(target)?;

    let separator_y = SEPARATOR_Y + title_offset;
    target.draw_iter(
        (layout.margin as i32..separator_end)
            .map(|x| Pixel(Point::new(x, separator_y as i32), BinaryColor::On)),
    )?;

    Ok(title_offset)
}

fn draw_title<T>(
    target: &mut T,
    title: &str,
    bounds: Rectangle,
    style: MonoTextStyle<'_, BinaryColor>,
) -> Result<u32, T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    let remaining = draw_text_box(target, title, bounds, style)?;
    let consumed = title.len() - remaining.len();
    let rendered_text = title[..consumed].trim_end_matches('\n');

    Ok(WRAPPED_TEXT_BOX_STYLE.measure_text_height(&style, rendered_text, bounds.size.width))
}

fn draw_text_box<'a, T>(
    target: &mut T,
    text: &'a str,
    bounds: Rectangle,
    style: MonoTextStyle<'_, BinaryColor>,
) -> Result<&'a str, T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    TextBox::with_textbox_style(text, bounds, style, WRAPPED_TEXT_BOX_STYLE).draw(target)
}

fn draw_description<T>(
    target: &mut T,
    text: &str,
    qr: Option<QrCodeLayout>,
    bounds: Rectangle,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let mut remaining = text;
    let mut top = bounds.top_left.y;
    let content_bottom = top.saturating_add(bounds.size.height as i32);

    if let Some(qr) = qr {
        let side_width = qr.left.saturating_sub(bounds.top_left.x.saturating_add(8));
        let side_height = qr
            .bottom
            .saturating_sub(top)
            .min(content_bottom.saturating_sub(top))
            .max(0) as u32;
        if side_width > 0 && side_height > 0 {
            let side_bounds =
                Rectangle::new(bounds.top_left, Size::new(side_width as u32, side_height));
            remaining = draw_text_box(target, remaining, side_bounds, style)?;
        }
        top = qr
            .bottom
            .saturating_add(style.line_height() as i32)
            .max(bounds.top_left.y);
    }

    if remaining.is_empty() || top >= content_bottom {
        return Ok(());
    }

    let bounds = Rectangle::new(
        Point::new(bounds.top_left.x, top),
        Size::new(bounds.size.width, content_bottom.saturating_sub(top) as u32),
    );
    draw_text_box(target, remaining, bounds, style)?;
    Ok(())
}

fn take_chars(text: &str, count: u32) -> &str {
    text.char_indices()
        .nth(count as usize)
        .map_or(text, |(index, _)| &text[..index])
}

#[cfg(test)]
mod tests {
    use super::*;
    use heapless::String;
    use rss_parser::types::PubDate;

    fn sample_item() -> RssItem {
        RssItem {
            title: String::try_from("A useful RSS article").unwrap(),
            link: String::try_from("https://example.com/articles/rss").unwrap(),
            description: String::try_from(
                "A description that wraps cleanly around the QR code and remains inside the card.",
            )
            .unwrap(),
            author: String::try_from("Example Author").unwrap(),
            pub_date: Some(PubDate::new(2026, 11, 28).unwrap()),
        }
    }

    fn small_title_bounds() -> Rectangle {
        Rectangle::new(Point::new(2, 10), Size::new(30, 60))
    }

    #[test]
    fn rss_item_draws_a_bordered_card_with_wrapped_text() {
        let mut framebuffer = framebuffer::FrameBuffer::new(0xFF);
        let item = sample_item();
        let origin = Point::new(5, 5);
        let origin_x = origin.x as usize;
        let origin_y = origin.y as usize;
        let layout = CardLayout::new(Rectangle::new(Point::zero(), RSS_ITEM_CARD_SIZE)).unwrap();
        let mut qr_framebuffer = framebuffer::FrameBuffer::new(0xFF);
        let qr_layout =
            qr_code::draw_qr_code(&mut qr_framebuffer, item.link.as_str(), qr_area(&layout))
                .unwrap()
                .unwrap();

        draw_rss_item_to(&mut framebuffer, &item, origin).unwrap();

        assert_eq!(framebuffer.size(), Size::new(480, 800));
        assert_eq!(framebuffer.as_bytes().len(), 48_000);
        assert_eq!(RSS_ITEM_CARD_SIZE, Size::new(470, 190));

        for (x, y) in [
            (origin_x, origin_y),
            (origin_x + 469, origin_y),
            (origin_x, origin_y + 189),
            (origin_x + 469, origin_y + 189),
        ] {
            assert_eq!(portrait_pixel(&framebuffer, x, y), BinaryColor::On);
        }

        let qr_left = qr_layout.left as usize;
        let body_line_height =
            MonoTextStyle::new(&FONT_6X10, BinaryColor::On).line_height() as usize;
        assert_eq!(
            portrait_pixel(
                &framebuffer,
                origin_x + qr_left - 9,
                origin_y + SEPARATOR_Y as usize,
            ),
            BinaryColor::On
        );
        assert_eq!(
            portrait_pixel(
                &framebuffer,
                origin_x + qr_left - 8,
                origin_y + SEPARATOR_Y as usize,
            ),
            BinaryColor::Off
        );
        assert!(!has_black_pixel(
            &framebuffer,
            origin_x + qr_left,
            origin_x + RSS_ITEM_CARD_SIZE.width as usize - MARGIN as usize,
            origin_y + TITLE_TOP as usize,
            origin_y + TITLE_TOP as usize + body_line_height,
        ));
        assert!(has_black_pixel(
            &framebuffer,
            origin_x + MARGIN as usize,
            origin_x + qr_left - 8,
            origin_y + BODY_TOP as usize + body_line_height,
            origin_y + BODY_TOP as usize + body_line_height * 2,
        ));
    }

    #[test]
    fn title_text_box_wraps_and_reports_its_consumed_height() {
        let mut framebuffer = framebuffer::FrameBuffer::new(0xFF);
        let mut expected_framebuffer = framebuffer::FrameBuffer::new(0xFF);
        let title = "This longer title has several words that should wrap correctly onto later lines and preserve its final marker Z";
        let title_style = MonoTextStyle::new(&FONT_6X13_BOLD, BinaryColor::On);
        let bounds = Rectangle::new(Point::new(12, 12), Size::new(240, 130));
        let remaining = draw_text_box(&mut framebuffer, title, bounds, title_style).unwrap();
        let consumed = title.len() - remaining.len();
        let expected_height = WRAPPED_TEXT_BOX_STYLE.measure_text_height(
            &title_style,
            &title[..consumed],
            bounds.size.width,
        );
        let title_height =
            draw_title(&mut expected_framebuffer, title, bounds, title_style).unwrap();

        assert!(title_height > title_style.line_height());
        assert_eq!(title_height, expected_height);
        assert!(remaining.is_empty());
        let mut z_glyph = framebuffer::FrameBuffer::new(0xFF);
        Text::with_baseline("Z", Point::zero(), title_style, Baseline::Top)
            .draw(&mut z_glyph)
            .unwrap();
        assert!(has_glyph_in_area(
            &framebuffer,
            &z_glyph,
            12,
            252,
            12,
            12 + title_height as usize,
        ));
    }

    #[test]
    fn title_height_does_not_count_a_clipped_line_after_a_newline() {
        let mut framebuffer = framebuffer::FrameBuffer::new(0xFF);
        let title_style = MonoTextStyle::new(&FONT_6X13_BOLD, BinaryColor::On);
        let line_height = title_style.line_height();
        let bounds = Rectangle::new(Point::new(12, 12), Size::new(120, line_height));

        let title_height = draw_title(
            &mut framebuffer,
            "First line\nSecond line",
            bounds,
            title_style,
        )
        .unwrap();

        assert_eq!(title_height, line_height);
    }

    #[test]
    fn title_text_box_stops_at_the_date_area() {
        let mut framebuffer = framebuffer::FrameBuffer::new(0xFF);
        let bounds = small_title_bounds();
        let title_left = bounds.top_left.x as usize;
        let date_area_left = (bounds.top_left.x + bounds.size.width as i32) as usize;
        let title_style = MonoTextStyle::new(&FONT_6X13_BOLD, BinaryColor::On);

        draw_text_box(&mut framebuffer, "MMMM MMMM MMMM", bounds, title_style).unwrap();

        let title_line_height = title_style.line_height() as usize;
        assert!(has_black_pixel(
            &framebuffer,
            title_left,
            date_area_left,
            bounds.top_left.y as usize,
            bounds.top_left.y as usize + title_line_height,
        ));
        assert!(!has_black_pixel(
            &framebuffer,
            date_area_left,
            date_area_left + 10,
            bounds.top_left.y as usize,
            bounds.top_left.y as usize + title_line_height * 3,
        ));
    }

    #[test]
    fn wrapped_title_lines_do_not_start_with_a_space_indent() {
        let mut framebuffer = framebuffer::FrameBuffer::new(0xFF);
        let bounds = small_title_bounds();
        let title_style = MonoTextStyle::new(&FONT_6X13_BOLD, BinaryColor::On);
        let character_width = FONT_6X13_BOLD.character_size.width as usize;
        let line_height = title_style.line_height() as usize;

        draw_text_box(
            &mut framebuffer,
            "MMMM\n MMMM",
            Rectangle::new(
                bounds.top_left,
                Size::new((character_width * 4) as u32, bounds.size.height),
            ),
            title_style,
        )
        .unwrap();

        assert!(has_black_pixel(
            &framebuffer,
            bounds.top_left.x as usize,
            bounds.top_left.x as usize + character_width,
            bounds.top_left.y as usize + line_height,
            bounds.top_left.y as usize + line_height * 2,
        ));
    }

    #[test]
    fn draw_target_adapters_translate_and_clip_to_the_area() {
        let mut framebuffer = framebuffer::FrameBuffer::new(0xFF);
        let area = Rectangle::new(Point::new(10, 20), Size::new(2, 2));
        let local_area = Rectangle::new(Point::zero(), area.size);

        {
            let mut translated_target = framebuffer.translated(area.top_left);
            let mut target = translated_target.clipped(&local_area);
            target
                .draw_iter([
                    Pixel(Point::new(-1, 0), BinaryColor::On),
                    Pixel(Point::new(0, 0), BinaryColor::On),
                    Pixel(Point::new(1, 1), BinaryColor::On),
                    Pixel(Point::new(2, 1), BinaryColor::On),
                ])
                .unwrap();
        }

        assert_eq!(portrait_pixel(&framebuffer, 10, 20), BinaryColor::On);
        assert_eq!(portrait_pixel(&framebuffer, 11, 21), BinaryColor::On);
        assert_eq!(portrait_pixel(&framebuffer, 9, 20), BinaryColor::Off);
        assert_eq!(portrait_pixel(&framebuffer, 12, 21), BinaryColor::Off);
    }

    #[test]
    fn rss_items_draw_at_origins_without_affecting_pixels_outside_cards() {
        let mut framebuffer = framebuffer::FrameBuffer::new(0xFF);
        let item = sample_item();
        let top = Point::new(5, 40);
        let bottom = Point::new(5, 240);

        framebuffer
            .draw_iter([
                Pixel(Point::new(4, 40), BinaryColor::On),
                Pixel(Point::new(475, 40), BinaryColor::On),
                Pixel(Point::new(5, 235), BinaryColor::On),
            ])
            .unwrap();

        draw_rss_items_to(&mut framebuffer, &[(&item, top), (&item, bottom)]).unwrap();

        for (x, y) in [
            (5, 40),
            (474, 40),
            (5, 229),
            (474, 229),
            (5, 240),
            (474, 240),
            (5, 429),
            (474, 429),
        ] {
            assert_eq!(portrait_pixel(&framebuffer, x, y), BinaryColor::On);
        }
        for (x, y) in [(4, 40), (475, 40), (5, 235)] {
            assert_eq!(portrait_pixel(&framebuffer, x, y), BinaryColor::On);
        }
        for (x, y) in [(4, 41), (475, 41), (6, 235)] {
            assert_eq!(portrait_pixel(&framebuffer, x, y), BinaryColor::Off);
        }
    }

    fn portrait_pixel(framebuffer: &framebuffer::FrameBuffer, x: usize, y: usize) -> BinaryColor {
        framebuffer
            .get_pixel(y, framebuffer::HEIGHT - 1 - x)
            .unwrap()
    }

    fn has_black_pixel(
        framebuffer: &framebuffer::FrameBuffer,
        x_start: usize,
        x_end: usize,
        y_start: usize,
        y_end: usize,
    ) -> bool {
        (y_start..y_end)
            .any(|y| (x_start..x_end).any(|x| portrait_pixel(framebuffer, x, y) == BinaryColor::On))
    }

    fn has_glyph_in_area(
        framebuffer: &framebuffer::FrameBuffer,
        glyph: &framebuffer::FrameBuffer,
        x_start: usize,
        x_end: usize,
        y_start: usize,
        y_end: usize,
    ) -> bool {
        let glyph_width = FONT_6X13_BOLD.character_size.width as usize;
        let glyph_height = FONT_6X13_BOLD.character_size.height as usize;
        let Some(last_x) = x_end.checked_sub(glyph_width) else {
            return false;
        };
        let Some(last_y) = y_end.checked_sub(glyph_height) else {
            return false;
        };
        if x_start > last_x || y_start > last_y {
            return false;
        }

        (y_start..=last_y).any(|y| {
            (x_start..=last_x).any(|x| {
                (0..glyph_height).all(|dy| {
                    (0..glyph_width).all(|dx| {
                        portrait_pixel(framebuffer, x + dx, y + dy) == portrait_pixel(glyph, dx, dy)
                    })
                })
            })
        })
    }
}
