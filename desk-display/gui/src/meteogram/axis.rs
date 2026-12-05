use core::fmt::Write as _;

use embedded_graphics::{
    mono_font::MonoTextStyle,
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{Line, PrimitiveStyle},
    text::{Baseline, Text},
};
use heapless::String;

use super::{
    chart::{ChartLayout, HourPosition, proportional_offset},
    time::ForecastTime,
    viewport::Viewport,
};

pub(crate) const SCALE_LABEL_GLYPH_WIDTH: u32 = 6;
pub(crate) const SCALE_LABEL_MAX_CHARS: u32 = 6;
pub(crate) const SCALE_LABEL_RIGHT_MARGIN: u32 = 5;
pub(crate) const SCALE_LABEL_GAP: u32 = 6;
pub(crate) const HOUR_LABEL_GLYPH_WIDTH: u32 = 6;
pub(crate) const HOUR_LABEL_MAX_CHARS: u32 = 2;

#[derive(Clone, Copy)]
pub(crate) struct HourAxisConfig {
    pub(crate) line_offset: u32,
    pub(crate) tick_half_height: u32,
    pub(crate) label_offset: u32,
}

pub(crate) fn draw_text<T>(
    target: &mut T,
    text: &str,
    position: Point,
    style: MonoTextStyle<'_, BinaryColor>,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    Text::with_baseline(text, position, style, Baseline::Top).draw(target)?;
    Ok(())
}

pub(crate) fn scale_label_x(width: u32, label: &str) -> u32 {
    width
        .saturating_sub(SCALE_LABEL_RIGHT_MARGIN)
        .saturating_sub((label.len() as u32).saturating_mul(SCALE_LABEL_GLYPH_WIDTH))
}

pub(crate) fn draw_scale_labels<T>(
    target: &mut T,
    viewport: &Viewport,
    layout: ChartLayout,
    values: impl ExactSizeIterator<Item = f32>,
    decimal_places: usize,
    style: MonoTextStyle<'_, BinaryColor>,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    let label_count = u32::try_from(values.len()).unwrap_or(u32::MAX);
    if label_count < 2 {
        return Ok(());
    }
    let divisions = label_count - 1;
    for (index, value) in values.enumerate() {
        let offset = proportional_offset(index as u32, divisions, layout.height());
        let y = layout
            .top()
            .saturating_add(i32::try_from(offset).unwrap_or(i32::MAX));
        let label = format_scale_label(value, decimal_places);
        let position = Point::new(
            viewport.screen_x(scale_label_x(viewport.width(), label.as_str())),
            y.saturating_sub(5),
        );
        draw_text(target, label.as_str(), position, style)?;
    }
    Ok(())
}

pub(crate) fn draw_hour_axis<T>(
    target: &mut T,
    layout: ChartLayout,
    time: &ForecastTime,
    config: HourAxisConfig,
    style: MonoTextStyle<'_, BinaryColor>,
    stroke_width: u32,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    let time_line_y = layout.bottom().saturating_add(to_i32(config.line_offset));
    let line_style = PrimitiveStyle::with_stroke(BinaryColor::On, stroke_width);
    Line::new(
        Point::new(layout.left(), time_line_y),
        Point::new(layout.right(), time_line_y),
    )
    .into_styled(line_style)
    .draw(target)?;

    for boundary in 0..=weather_parser::MAX_FORECAST_HOURS {
        let label = time.hour_label(boundary);
        let center = layout.hour_position(boundary, HourPosition::Boundary);
        Line::new(
            Point::new(
                center,
                time_line_y.saturating_sub(to_i32(config.tick_half_height)),
            ),
            Point::new(
                center,
                time_line_y.saturating_add(to_i32(config.tick_half_height)),
            ),
        )
        .into_styled(line_style)
        .draw(target)?;
        let label_width = label.len() as i32 * HOUR_LABEL_GLYPH_WIDTH as i32;
        draw_text(
            target,
            label.as_str(),
            Point::new(
                center.saturating_sub(label_width / 2),
                layout.bottom().saturating_add(to_i32(config.label_offset)),
            ),
            style,
        )?;
    }
    Ok(())
}

fn format_scale_label(value: f32, decimal_places: usize) -> String<48> {
    let mut label = String::new();
    let _ = label.write_fmt(core::format_args!("{:.*}", decimal_places, value));
    label
}

fn to_i32(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_labels_preserve_requested_decimal_precision() {
        assert_eq!(format_scale_label(12.345, 2).as_str(), "12.35");
        assert_eq!(format_scale_label(-8.0, 1).as_str(), "-8.0");
    }
}
