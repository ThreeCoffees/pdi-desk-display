use core::{convert::TryFrom, fmt::Write as _};

use embedded_graphics::{
    mono_font::{
        MonoTextStyle,
        ascii::{FONT_6X10, FONT_6X13_BOLD},
    },
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{Circle, Line, PrimitiveStyle, Rectangle},
    text::{Baseline, Text},
};
use heapless::String;
use weather_parser::{MAX_FORECAST_HOURS, WeatherSnapshot};

const SCREEN_WIDTH: f32 = 480.0;
const SCREEN_HEIGHT: f32 = 800.0;
const CURRENT_FORECAST_HOUR_OFFSET_SECONDS: i64 = 3 * 3600;
const SCALE_LABEL_GLYPH_WIDTH: u32 = 6;
const SCALE_LABEL_MAX_CHARS: u32 = 6;
const SCALE_LABEL_RIGHT_MARGIN: u32 = 5;
const SCALE_LABEL_GAP: u32 = 6;
const HOUR_LABEL_GLYPH_WIDTH: u32 = 6;
const HOUR_LABEL_MAX_CHARS: u32 = 2;
const HOUR_LABELS: [&str; MAX_FORECAST_HOURS] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
    "17", "18", "19", "20", "21", "22", "23",
];

/// Draws a 24-hour meteogram from a borrowed weather snapshot.
pub struct Meteogram<'a> {
    snapshot: &'a WeatherSnapshot,
}

impl<'a> Meteogram<'a> {
    /// Creates a renderer for the supplied hourly forecast.
    pub const fn new(snapshot: &'a WeatherSnapshot) -> Self {
        Self { snapshot }
    }

    /// Draws temperature, precipitation, wind, and forecast hours within `bounds`.
    pub fn draw_to<T>(&self, target: &mut T, bounds: Rectangle) -> Result<(), T::Error>
    where
        T: DrawTarget<Color = BinaryColor>,
    {
        let width = bounds.size.width;
        let height = bounds.size.height;
        if width < 240 || height < 500 {
            return Ok(());
        }

        let origin = bounds.top_left;
        let scale_x = |value: f32| round_to_u32(value * width as f32 / SCREEN_WIDTH);
        let scale_y = |value: f32| round_to_u32(value * height as f32 / SCREEN_HEIGHT);
        let point = |x: u32, y: u32| {
            Point::new(
                origin
                    .x
                    .saturating_add(i32::try_from(x).unwrap_or(i32::MAX)),
                origin
                    .y
                    .saturating_add(i32::try_from(y).unwrap_or(i32::MAX)),
            )
        };
        let text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
        let title_style = MonoTextStyle::new(&FONT_6X13_BOLD, BinaryColor::On);
        let current_date = format_forecast_date(
            self.snapshot.start_timestamp_unix,
            self.snapshot.utc_offset_seconds,
        );
        let start_hour = forecast_start_hour(
            self.snapshot.start_timestamp_unix,
            self.snapshot.utc_offset_seconds,
        );

        draw_text(
            target,
            current_date.as_str(),
            point(scale_x(12.0), scale_y(12.0)),
            title_style,
        )?;

        let chart_left = scale_x(5.0) + HOUR_LABEL_MAX_CHARS * HOUR_LABEL_GLYPH_WIDTH / 2;
        let label_column_width = SCALE_LABEL_MAX_CHARS * SCALE_LABEL_GLYPH_WIDTH;
        let chart_right =
            width.saturating_sub(label_column_width + SCALE_LABEL_GAP + SCALE_LABEL_RIGHT_MARGIN);
        let chart_width = chart_right.saturating_sub(chart_left);
        if chart_width == 0 {
            return Ok(());
        }

        draw_text(
            target,
            "TEMPERATURE (C)",
            point(scale_x(8.0), scale_y(43.0)),
            text_style,
        )?;
        let temperature_top = scale_y(68.0);
        let temperature_bottom = scale_y(218.0);
        draw_grid(
            target,
            point(chart_left, temperature_top),
            point(chart_right, temperature_bottom),
            5,
        )?;
        let (temperature_min, temperature_max) =
            display_range(&self.snapshot.temperature_celsius, false);
        draw_scale_labels(
            target,
            ScaleLabelLayout {
                width,
                top: temperature_top,
                bottom: temperature_bottom,
            },
            &five_scale_values(temperature_min, temperature_max),
            1,
            &point,
            text_style,
        )?;
        let temperature_points = core::array::from_fn(|hour| {
            point(
                hour_x(hour, chart_left, chart_width),
                value_y(
                    self.snapshot.temperature_celsius[hour],
                    temperature_min,
                    temperature_max,
                    temperature_top,
                    temperature_bottom,
                ),
            )
        });
        draw_trace(target, &temperature_points)?;
        draw_hour_axis(
            target,
            HourAxisLayout {
                chart_left,
                chart_right,
                chart_width,
                graph_bottom: temperature_bottom,
                line_offset: scale_y(1.0),
                tick_half_height: scale_y(3.0),
                label_offset: scale_y(6.0),
            },
            start_hour,
            &point,
            text_style,
        )?;

        draw_text(
            target,
            "PRECIPITATION",
            point(scale_x(8.0), scale_y(245.0)),
            text_style,
        )?;
        draw_text(
            target,
            "CHANCE (%)",
            point(scale_x(8.0), scale_y(270.0)),
            text_style,
        )?;
        let probability_top = scale_y(286.0);
        let probability_bottom = scale_y(331.0);
        draw_grid(
            target,
            point(chart_left, probability_top),
            point(chart_right, probability_bottom),
            3,
        )?;
        draw_scale_labels(
            target,
            ScaleLabelLayout {
                width,
                top: probability_top,
                bottom: probability_bottom,
            },
            &[100.0, 50.0, 0.0],
            0,
            &point,
            text_style,
        )?;
        draw_bars(
            target,
            &self.snapshot.precipitation_probability_percent,
            100.0,
            BarLayout {
                chart_left,
                chart_width,
                chart_top: probability_top,
                chart_bottom: probability_bottom,
            },
            &point,
        )?;
        draw_hour_axis(
            target,
            HourAxisLayout {
                chart_left,
                chart_right,
                chart_width,
                graph_bottom: probability_bottom,
                line_offset: scale_y(1.0),
                tick_half_height: scale_y(3.0),
                label_offset: scale_y(6.0),
            },
            start_hour,
            &point,
            text_style,
        )?;

        draw_text(
            target,
            "AMOUNT (MM)",
            point(scale_x(8.0), scale_y(348.0)),
            text_style,
        )?;
        let amount_top = scale_y(364.0);
        let amount_bottom = scale_y(409.0);
        draw_grid(
            target,
            point(chart_left, amount_top),
            point(chart_right, amount_bottom),
            3,
        )?;
        let amount_max = finite_range(&self.snapshot.precipitation_mm).1.max(1.0);
        draw_scale_labels(
            target,
            ScaleLabelLayout {
                width,
                top: amount_top,
                bottom: amount_bottom,
            },
            &[amount_max, amount_max / 2.0, 0.0],
            1,
            &point,
            text_style,
        )?;
        draw_bars(
            target,
            &self.snapshot.precipitation_mm,
            amount_max,
            BarLayout {
                chart_left,
                chart_width,
                chart_top: amount_top,
                chart_bottom: amount_bottom,
            },
            &point,
        )?;
        draw_hour_axis(
            target,
            HourAxisLayout {
                chart_left,
                chart_right,
                chart_width,
                graph_bottom: amount_bottom,
                line_offset: scale_y(1.0),
                tick_half_height: scale_y(3.0),
                label_offset: scale_y(6.0),
            },
            start_hour,
            &point,
            text_style,
        )?;

        draw_text(
            target,
            "WIND SPEED (KM/H)",
            point(scale_x(8.0), scale_y(438.0)),
            text_style,
        )?;
        let wind_top = scale_y(464.0);
        let wind_bottom = scale_y(610.0);
        draw_grid(
            target,
            point(chart_left, wind_top),
            point(chart_right, wind_bottom),
            5,
        )?;
        let (wind_min, wind_max) = display_range(&self.snapshot.wind_speed_kmh, true);
        draw_scale_labels(
            target,
            ScaleLabelLayout {
                width,
                top: wind_top,
                bottom: wind_bottom,
            },
            &five_scale_values(wind_min, wind_max),
            0,
            &point,
            text_style,
        )?;
        let wind_points = core::array::from_fn(|hour| {
            point(
                hour_x(hour, chart_left, chart_width),
                value_y(
                    self.snapshot.wind_speed_kmh[hour],
                    wind_min,
                    wind_max,
                    wind_top,
                    wind_bottom,
                ),
            )
        });
        draw_trace(target, &wind_points)?;
        draw_hour_axis(
            target,
            HourAxisLayout {
                chart_left,
                chart_right,
                chart_width,
                graph_bottom: wind_bottom,
                line_offset: scale_y(1.0),
                tick_half_height: scale_y(3.0),
                label_offset: scale_y(6.0),
            },
            start_hour,
            &point,
            text_style,
        )?;

        Ok(())
    }
}

fn draw_text<T>(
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

struct ScaleLabelLayout {
    width: u32,
    top: u32,
    bottom: u32,
}

struct HourAxisLayout {
    chart_left: u32,
    chart_right: u32,
    chart_width: u32,
    graph_bottom: u32,
    line_offset: u32,
    tick_half_height: u32,
    label_offset: u32,
}

struct BarLayout {
    chart_left: u32,
    chart_width: u32,
    chart_top: u32,
    chart_bottom: u32,
}

fn draw_scale_labels<T, F>(
    target: &mut T,
    layout: ScaleLabelLayout,
    values: &[f32],
    decimal_places: usize,
    point: &F,
    style: MonoTextStyle<'_, BinaryColor>,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
    F: Fn(u32, u32) -> Point,
{
    let intervals = values.len().saturating_sub(1) as u32;
    for (index, value) in values.iter().copied().enumerate() {
        let y = if intervals == 0 {
            layout.top
        } else {
            let offset = (layout.bottom - layout.top) * index as u32 + intervals / 2;
            layout.top + offset / intervals
        };
        let label = ScaleLabel::new(value, decimal_places);
        draw_text(
            target,
            label.as_str(),
            point(
                scale_label_x(layout.width, label.as_str()),
                y.saturating_sub(5),
            ),
            style,
        )?;
    }
    Ok(())
}

fn draw_hour_axis<T, F>(
    target: &mut T,
    layout: HourAxisLayout,
    start_hour: u8,
    point: &F,
    style: MonoTextStyle<'_, BinaryColor>,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
    F: Fn(u32, u32) -> Point,
{
    let time_line_y = layout.graph_bottom.saturating_add(layout.line_offset);
    Line::new(
        point(layout.chart_left, time_line_y),
        point(layout.chart_right, time_line_y),
    )
    .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
    .draw(target)?;
    for boundary in 0..=MAX_FORECAST_HOURS {
        let label = hour_label(start_hour, boundary);
        let center = hour_boundary_x(boundary, layout.chart_left, layout.chart_width);
        Line::new(
            point(center, time_line_y.saturating_sub(layout.tick_half_height)),
            point(center, time_line_y.saturating_add(layout.tick_half_height)),
        )
        .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
        .draw(target)?;
        let label_width = label.len() as u32 * HOUR_LABEL_GLYPH_WIDTH;
        let label_x = center.saturating_sub(label_width / 2);
        draw_text(
            target,
            label,
            point(
                label_x,
                layout.graph_bottom.saturating_add(layout.label_offset),
            ),
            style,
        )?;
    }
    Ok(())
}

fn forecast_start_hour(timestamp_unix: i64, utc_offset_seconds: i32) -> u8 {
    timestamp_unix
        .saturating_add(i64::from(utc_offset_seconds))
        .div_euclid(3600)
        .rem_euclid(24) as u8
}

fn format_forecast_date(start_timestamp_unix: i64, utc_offset_seconds: i32) -> String<16> {
    let current_hour_timestamp =
        start_timestamp_unix.saturating_add(CURRENT_FORECAST_HOUR_OFFSET_SECONDS);
    let local_timestamp = current_hour_timestamp.saturating_add(i64::from(utc_offset_seconds));
    format_utc_date(local_timestamp)
}

fn hour_label(start_hour: u8, index: usize) -> &'static str {
    HOUR_LABELS[(usize::from(start_hour) + index) % MAX_FORECAST_HOURS]
}

fn hour_boundary_x(boundary: usize, left: u32, width: u32) -> u32 {
    let offset = (u64::from(width) * boundary as u64 + MAX_FORECAST_HOURS as u64 / 2)
        / MAX_FORECAST_HOURS as u64;
    left.saturating_add(offset as u32)
}

fn format_utc_date(timestamp_unix: i64) -> String<16> {
    let days_since_epoch = timestamp_unix.div_euclid(86_400);
    let (year, month, day) = civil_date_from_days(days_since_epoch);
    let mut label = String::new();
    if (0..=9999).contains(&year) {
        let _ = label.write_fmt(core::format_args!("{year:04}-{month:02}-{day:02}"));
    } else {
        let _ = label.push_str("DATE UNAVAILABLE");
    }
    label
}

fn civil_date_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let shifted_days = days_since_epoch + 719_468;
    let era = shifted_days.div_euclid(146_097);
    let day_of_era = shifted_days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    let year = year_of_era + era * 400 + if month <= 2 { 1 } else { 0 };
    (year, month as u32, day as u32)
}

fn scale_label_x(width: u32, label: &str) -> u32 {
    width
        .saturating_sub(SCALE_LABEL_RIGHT_MARGIN)
        .saturating_sub((label.len() as u32).saturating_mul(SCALE_LABEL_GLYPH_WIDTH))
}

fn draw_grid<T>(
    target: &mut T,
    top_left: Point,
    bottom_right: Point,
    horizontal_line_count: u32,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    if horizontal_line_count < 2 {
        return Ok(());
    }
    let style = PrimitiveStyle::with_stroke(BinaryColor::On, 1);
    let vertical_range = bottom_right.y - top_left.y;
    let intervals = (horizontal_line_count - 1) as i32;
    for index in 0..horizontal_line_count {
        let offset = (vertical_range * index as i32 + intervals / 2) / intervals;
        let y = top_left.y + offset;
        Line::new(Point::new(top_left.x, y), Point::new(bottom_right.x, y))
            .into_styled(style)
            .draw(target)?;
    }
    Ok(())
}

fn draw_trace<T>(target: &mut T, points: &[Point; MAX_FORECAST_HOURS]) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    let line_style = PrimitiveStyle::with_stroke(BinaryColor::On, 1);
    let marker_style = PrimitiveStyle::with_fill(BinaryColor::On);
    for pair in points.windows(2) {
        Line::new(pair[0], pair[1])
            .into_styled(line_style)
            .draw(target)?;
    }
    for point in points {
        Circle::new(Point::new(point.x - 2, point.y - 2), 4)
            .into_styled(marker_style)
            .draw(target)?;
    }
    Ok(())
}

fn draw_bars<T, F>(
    target: &mut T,
    values: &[impl Into<f32> + Copy; MAX_FORECAST_HOURS],
    maximum: f32,
    layout: BarLayout,
    point: &F,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
    F: Fn(u32, u32) -> Point,
{
    let spacing = layout.chart_width as f32 / MAX_FORECAST_HOURS as f32;
    let bar_width = round_to_u32(spacing * 0.55).max(1);
    for (hour, value) in values.iter().copied().enumerate() {
        let value = value.into();
        let fraction = if value.is_finite() && maximum.is_finite() && maximum > 0.0 {
            (value / maximum).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let bar_height = round_to_u32((layout.chart_bottom - layout.chart_top) as f32 * fraction);
        if bar_height == 0 {
            continue;
        }
        let center = hour_x(hour, layout.chart_left, layout.chart_width);
        Rectangle::new(
            point(
                center.saturating_sub(bar_width / 2),
                layout.chart_bottom.saturating_sub(bar_height),
            ),
            Size::new(bar_width, bar_height),
        )
        .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
        .draw(target)?;
    }
    Ok(())
}

fn finite_range(values: &[f32; MAX_FORECAST_HOURS]) -> (f32, f32) {
    let mut minimum = f32::INFINITY;
    let mut maximum = f32::NEG_INFINITY;
    for value in values.iter().copied().filter(|value| value.is_finite()) {
        minimum = minimum.min(value);
        maximum = maximum.max(value);
    }
    if minimum.is_finite() && maximum.is_finite() {
        (minimum, maximum)
    } else {
        (0.0, 1.0)
    }
}

fn display_range(values: &[f32; MAX_FORECAST_HOURS], zero_floor: bool) -> (f32, f32) {
    let (minimum, maximum) = finite_range(values);
    if minimum == maximum {
        if zero_floor && minimum >= 0.0 {
            return (0.0, (maximum + 1.0).max(1.0));
        }
        return (minimum - 1.0, maximum + 1.0);
    }
    (minimum, maximum)
}

fn midpoint(minimum: f32, maximum: f32) -> f32 {
    minimum + (maximum - minimum) / 2.0
}

fn five_scale_values(minimum: f32, maximum: f32) -> [f32; 5] {
    let quarter_range = (maximum - minimum) / 4.0;
    [
        maximum,
        maximum - quarter_range,
        midpoint(minimum, maximum),
        minimum + quarter_range,
        minimum,
    ]
}

struct ScaleLabel {
    bytes: [u8; 48],
    len: usize,
}

impl ScaleLabel {
    fn new(value: f32, decimal_places: usize) -> Self {
        let mut label = Self {
            bytes: [0; 48],
            len: 0,
        };
        let _ = core::fmt::Write::write_fmt(
            &mut label,
            core::format_args!("{:.*}", decimal_places, value),
        );
        label
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("--")
    }
}

impl core::fmt::Write for ScaleLabel {
    fn write_str(&mut self, value: &str) -> core::fmt::Result {
        let end = self.len + value.len();
        if end > self.bytes.len() {
            return Err(core::fmt::Error);
        }
        self.bytes[self.len..end].copy_from_slice(value.as_bytes());
        self.len = end;
        Ok(())
    }
}

fn value_y(value: f32, minimum: f32, maximum: f32, top: u32, bottom: u32) -> u32 {
    if maximum <= minimum || !value.is_finite() {
        return top + (bottom - top) / 2;
    }
    let fraction = ((value - minimum) / (maximum - minimum)).clamp(0.0, 1.0);
    bottom - round_to_u32((bottom - top) as f32 * fraction)
}

fn hour_x(hour: usize, left: u32, width: u32) -> u32 {
    let step = width as f32 / MAX_FORECAST_HOURS as f32;
    round_to_u32(left as f32 + step * (hour as f32 + 0.5))
}

fn round_to_u32(value: f32) -> u32 {
    if value.is_finite() && value > 0.0 {
        (value + 0.5) as u32
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use framebuffer::{FrameBuffer, HEIGHT, PORTRAIT_HEIGHT, PORTRAIT_WIDTH, WIDTH};

    #[test]
    fn draws_forecast_with_varied_values_inside_requested_bounds() {
        let snapshot = WeatherSnapshot::new(
            0,
            core::array::from_fn(|hour| 4.0 + hour as f32 * 0.5),
            core::array::from_fn(|hour| (hour * 4) as u8),
            core::array::from_fn(|hour| hour as f32 * 0.15),
            core::array::from_fn(|hour| 2.0 + hour as f32),
            core::array::from_fn(|hour| [0, 2, 3, 61, 71, 85, 95][hour % 7]),
        );
        let bounds = Rectangle::new(Point::new(100, 100), Size::new(300, 600));
        let mut framebuffer = FrameBuffer::new(0xFF);

        Meteogram::new(&snapshot)
            .draw_to(&mut framebuffer, bounds)
            .unwrap();

        let drawn_pixels = framebuffer
            .as_bytes()
            .iter()
            .map(|byte| (!byte).count_ones())
            .sum::<u32>();
        assert!(drawn_pixels > 0);
        assert_only_drawn_inside(&framebuffer, bounds);
    }

    #[test]
    fn constant_values_render_without_invalid_scaling() {
        let snapshot = WeatherSnapshot::new(0, [7.0; 24], [0; 24], [0.0; 24], [0.0; 24], [0; 24]);
        let bounds = Rectangle::new(
            Point::zero(),
            Size::new(PORTRAIT_WIDTH as u32, PORTRAIT_HEIGHT as u32),
        );
        let mut framebuffer = FrameBuffer::new(0xFF);

        Meteogram::new(&snapshot)
            .draw_to(&mut framebuffer, bounds)
            .unwrap();

        assert!(framebuffer.as_bytes().iter().any(|byte| *byte != 0xFF));
    }

    #[test]
    fn conditions_section_is_not_rendered_below_the_wind_graph() {
        let snapshot = WeatherSnapshot::new(
            0,
            [7.0; MAX_FORECAST_HOURS],
            [0; MAX_FORECAST_HOURS],
            [0.0; MAX_FORECAST_HOURS],
            [0.0; MAX_FORECAST_HOURS],
            [61; MAX_FORECAST_HOURS],
        );
        let mut framebuffer = FrameBuffer::new(0xFF);
        Meteogram::new(&snapshot)
            .draw_to(
                &mut framebuffer,
                Rectangle::new(
                    Point::zero(),
                    Size::new(PORTRAIT_WIDTH as u32, PORTRAIT_HEIGHT as u32),
                ),
            )
            .unwrap();

        for y in 640..PORTRAIT_HEIGHT as u32 {
            for x in 0..PORTRAIT_WIDTH as u32 {
                assert!(
                    !logical_pixel_is_on(&framebuffer, x, y),
                    "unexpected conditions content at ({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn date_header_uses_current_local_forecast_date_and_rss_title_styling() {
        let current_local_midnight = 1_709_164_800;
        let current_hour_timestamp = current_local_midnight - 3600;
        let start_timestamp = current_hour_timestamp - 3 * 3600;
        assert_eq!(format_utc_date(start_timestamp).as_str(), "2024-02-28");
        assert_eq!(
            format_utc_date(current_hour_timestamp).as_str(),
            "2024-02-28"
        );
        assert_eq!(format_utc_date(-1).as_str(), "1969-12-31");
        assert_eq!(format_utc_date(i64::MAX).as_str(), "DATE UNAVAILABLE");

        let snapshot = WeatherSnapshot::new_with_utc_offset(
            start_timestamp,
            3600,
            [7.0; MAX_FORECAST_HOURS],
            [0; MAX_FORECAST_HOURS],
            [0.0; MAX_FORECAST_HOURS],
            [0.0; MAX_FORECAST_HOURS],
            [0; MAX_FORECAST_HOURS],
        );
        let mut actual = FrameBuffer::new(0xFF);
        Meteogram::new(&snapshot)
            .draw_to(
                &mut actual,
                Rectangle::new(
                    Point::zero(),
                    Size::new(PORTRAIT_WIDTH as u32, PORTRAIT_HEIGHT as u32),
                ),
            )
            .unwrap();

        let mut expected = FrameBuffer::new(0xFF);
        let title_style = MonoTextStyle::new(&FONT_6X13_BOLD, BinaryColor::On);
        Text::with_baseline("2024-02-29", Point::new(12, 12), title_style, Baseline::Top)
            .draw(&mut expected)
            .unwrap();

        for x in 0..80 {
            for y in 0..40 {
                assert_eq!(
                    logical_pixel_is_on(&actual, x, y),
                    logical_pixel_is_on(&expected, x, y),
                    "header pixel differs at ({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn scale_labels_are_right_aligned_with_five_pixel_margin() {
        for label in ["0", "100", "-20.0", "-100.0"] {
            let label_x = scale_label_x(480, label);
            let label_right = label_x + label.len() as u32 * SCALE_LABEL_GLYPH_WIDTH;
            assert_eq!(480 - label_right, SCALE_LABEL_RIGHT_MARGIN);
        }
    }

    #[test]
    fn hour_axis_labels_follow_forecast_time_and_wrap_at_midnight() {
        assert_eq!(HOUR_LABELS.len(), MAX_FORECAST_HOURS);
        assert_eq!(forecast_start_hour(0, 3 * 3600), 3);
        assert_eq!(hour_label(3, 0), "3");
        assert_eq!(hour_label(3, 23), "2");
        assert_eq!(hour_label(3, MAX_FORECAST_HOURS), "3");
        assert_eq!(forecast_start_hour(21 * 3600, 3 * 3600), 0);
        assert_eq!(hour_label(21, 3), "0");
        assert_eq!(forecast_start_hour(0, -3600), 23);
        assert_eq!(hour_label(23, 1), "0");
    }

    #[test]
    fn five_scale_values_match_grid_line_order() {
        assert_eq!(five_scale_values(0.0, 40.0), [40.0, 30.0, 20.0, 10.0, 0.0]);
    }

    #[test]
    fn each_graph_has_its_own_hour_axis_and_labels() {
        let snapshot = WeatherSnapshot::new_with_utc_offset(
            0,
            10 * 3600,
            core::array::from_fn(|hour| 4.0 + hour as f32 * 0.5),
            core::array::from_fn(|hour| (hour * 4) as u8),
            core::array::from_fn(|hour| hour as f32 * 0.15),
            core::array::from_fn(|hour| 2.0 + hour as f32),
            [0; MAX_FORECAST_HOURS],
        );
        let mut framebuffer = FrameBuffer::new(0xFF);
        Meteogram::new(&snapshot)
            .draw_to(
                &mut framebuffer,
                Rectangle::new(
                    Point::zero(),
                    Size::new(PORTRAIT_WIDTH as u32, PORTRAIT_HEIGHT as u32),
                ),
            )
            .unwrap();

        let chart_left = 5 + HOUR_LABEL_MAX_CHARS * HOUR_LABEL_GLYPH_WIDTH / 2;
        let chart_width = 480
            - chart_left
            - SCALE_LABEL_MAX_CHARS * SCALE_LABEL_GLYPH_WIDTH
            - SCALE_LABEL_GAP
            - SCALE_LABEL_RIGHT_MARGIN;
        let first_hour_label = hour_label(
            forecast_start_hour(snapshot.start_timestamp_unix, snapshot.utc_offset_seconds),
            0,
        );
        assert_eq!(first_hour_label, "10");
        let start_hour =
            forecast_start_hour(snapshot.start_timestamp_unix, snapshot.utc_offset_seconds);
        let first_hour_label_left = hour_boundary_x(0, chart_left, chart_width)
            - first_hour_label.len() as u32 * HOUR_LABEL_GLYPH_WIDTH / 2;
        let last_hour_label = hour_label(start_hour, MAX_FORECAST_HOURS);
        let last_hour_label_left = hour_boundary_x(MAX_FORECAST_HOURS, chart_left, chart_width)
            - last_hour_label.len() as u32 * HOUR_LABEL_GLYPH_WIDTH / 2;
        assert_eq!(last_hour_label, "10");
        for graph_bottom in [218, 331, 409, 610] {
            assert!(logical_pixel_is_on(
                &framebuffer,
                chart_left,
                graph_bottom + 1
            ));
            assert!(logical_pixel_is_on(
                &framebuffer,
                chart_left + chart_width,
                graph_bottom + 1
            ));
            let label_top = graph_bottom + 6;
            assert_text_at(
                &framebuffer,
                first_hour_label,
                first_hour_label_left,
                label_top,
            );
            assert_text_at(
                &framebuffer,
                last_hour_label,
                last_hour_label_left,
                label_top,
            );
        }
    }

    fn assert_text_at(framebuffer: &FrameBuffer, text: &str, x: u32, y: u32) {
        let mut expected = FrameBuffer::new(0xFF);
        draw_text(
            &mut expected,
            text,
            Point::new(x as i32, y as i32),
            MonoTextStyle::new(&FONT_6X10, BinaryColor::On),
        )
        .unwrap();
        for x in x..x + text.len() as u32 * SCALE_LABEL_GLYPH_WIDTH {
            for y in y..y + 10 {
                assert_eq!(
                    logical_pixel_is_on(framebuffer, x, y),
                    logical_pixel_is_on(&expected, x, y),
                    "unexpected hour label at ({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn temperature_and_wind_grids_have_five_horizontal_lines_and_labels() {
        let snapshot = WeatherSnapshot::new(
            0,
            core::array::from_fn(|hour| 4.0 + hour as f32 * 0.5),
            [0; MAX_FORECAST_HOURS],
            [0.0; MAX_FORECAST_HOURS],
            core::array::from_fn(|hour| 2.0 + hour as f32),
            [0; MAX_FORECAST_HOURS],
        );
        let mut framebuffer = FrameBuffer::new(0xFF);
        Meteogram::new(&snapshot)
            .draw_to(
                &mut framebuffer,
                Rectangle::new(
                    Point::zero(),
                    Size::new(PORTRAIT_WIDTH as u32, PORTRAIT_HEIGHT as u32),
                ),
            )
            .unwrap();

        for y in [68, 106, 143, 181, 218, 464, 501, 537, 574, 610] {
            assert!(logical_pixel_is_on(
                &framebuffer,
                5 + HOUR_LABEL_MAX_CHARS * HOUR_LABEL_GLYPH_WIDTH / 2,
                y
            ));
            assert!(
                scale_label_is_present(&framebuffer, y),
                "missing label at y={y}"
            );
        }
    }

    fn scale_label_is_present(framebuffer: &FrameBuffer, grid_y: u32) -> bool {
        let label_left =
            480 - SCALE_LABEL_RIGHT_MARGIN - SCALE_LABEL_MAX_CHARS * SCALE_LABEL_GLYPH_WIDTH;
        let label_right = 480 - SCALE_LABEL_RIGHT_MARGIN;
        let label_top = grid_y.saturating_sub(5);
        (label_left..label_right)
            .any(|x| (label_top..label_top + 10).any(|y| logical_pixel_is_on(framebuffer, x, y)))
    }

    fn logical_pixel_is_on(framebuffer: &FrameBuffer, x: u32, y: u32) -> bool {
        framebuffer.get_pixel(y as usize, HEIGHT - 1 - x as usize) == Some(BinaryColor::On)
    }

    fn assert_only_drawn_inside(framebuffer: &FrameBuffer, bounds: Rectangle) {
        let left = bounds.top_left.x;
        let top = bounds.top_left.y;
        let right = left + bounds.size.width as i32;
        let bottom = top + bounds.size.height as i32;
        for physical_y in 0..HEIGHT {
            for physical_x in 0..WIDTH {
                if framebuffer.get_pixel(physical_x, physical_y) != Some(BinaryColor::On) {
                    continue;
                }
                let draw_point = Point::new((HEIGHT - 1 - physical_y) as i32, physical_x as i32);
                assert!(draw_point.x >= left && draw_point.x < right);
                assert!(draw_point.y >= top && draw_point.y < bottom);
            }
        }
    }
}
