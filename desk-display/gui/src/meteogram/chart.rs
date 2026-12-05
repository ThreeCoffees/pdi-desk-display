use core::convert::TryFrom;

use embedded_graphics::{
    mono_font::MonoTextStyle,
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{Circle, Line, PrimitiveStyle, Rectangle},
};

use super::{
    axis::{HourAxisConfig, draw_hour_axis, draw_scale_labels},
    time::ForecastTime,
    viewport::Viewport,
};
use weather_parser::MAX_FORECAST_HOURS;

#[derive(Clone, Copy)]
pub(crate) struct ChartLayout {
    pub(crate) bounds: Rectangle,
}

#[derive(Clone, Copy)]
pub(crate) enum HourPosition {
    Center,
    Boundary,
}

impl ChartLayout {
    pub(crate) fn from_corners(top_left: Point, bottom_right: Point) -> Self {
        let width = bottom_right
            .x
            .saturating_sub(top_left.x)
            .try_into()
            .unwrap_or(0_u32)
            .saturating_add(1);
        let height = bottom_right
            .y
            .saturating_sub(top_left.y)
            .try_into()
            .unwrap_or(0_u32)
            .saturating_add(1);
        Self {
            bounds: Rectangle::new(top_left, Size::new(width, height)),
        }
    }

    pub(crate) fn left(self) -> i32 {
        self.bounds.top_left.x
    }

    pub(crate) fn right(self) -> i32 {
        self.left().saturating_add(to_i32(self.width()))
    }

    pub(crate) fn top(self) -> i32 {
        self.bounds.top_left.y
    }

    pub(crate) fn bottom(self) -> i32 {
        self.top().saturating_add(to_i32(self.height()))
    }

    pub(crate) const fn width(self) -> u32 {
        // The stored size includes both endpoints, so the coordinate extent is size - 1.
        self.bounds.size.width.saturating_sub(1)
    }

    pub(crate) const fn height(self) -> u32 {
        // Keep this consistent with the inclusive bottom coordinate.
        self.bounds.size.height.saturating_sub(1)
    }

    pub(crate) fn hour_position(self, index: usize, position: HourPosition) -> i32 {
        self.left()
            .saturating_add(to_i32(hour_offset(index, self.width(), position)))
    }

    fn value_y(self, value: f32, minimum: f32, maximum: f32) -> i32 {
        let offset = value_y(value, minimum, maximum, 0, self.height());
        self.bottom().saturating_sub(to_i32(offset))
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ChartConfig {
    /// Number of horizontal grid lines and scale labels.
    pub(crate) grid_line_count: u32,
    pub(crate) decimal_places: usize,
    /// Width of chart lines.
    pub(crate) stroke_width: u32,
}

impl Default for ChartConfig {
    fn default() -> Self {
        Self {
            grid_line_count: 5,
            decimal_places: 0,
            stroke_width: 1,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct LineChartConfig {
    pub(crate) zero_floor: bool,
    pub(crate) marker_radius: u32,
}

#[derive(Clone, Copy)]
pub(crate) struct BarChartConfig {
    pub(crate) maximum: Option<f32>,
    pub(crate) width_percent: u32,
}

pub(crate) struct ChartRenderContext<'a, 'font> {
    pub(crate) viewport: &'a Viewport,
    pub(crate) layout: ChartLayout,
    pub(crate) time: &'a ForecastTime,
    pub(crate) axis_config: HourAxisConfig,
    pub(crate) style: MonoTextStyle<'font, BinaryColor>,
}

pub(crate) fn draw_line_chart<T>(
    target: &mut T,
    values: &[f32; MAX_FORECAST_HOURS],
    context: &ChartRenderContext<'_, '_>,
    chart_config: ChartConfig,
    config: LineChartConfig,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    let (minimum, maximum) = display_range(values, config.zero_floor);
    draw_chart_grid_and_axes(target, context, minimum, maximum, chart_config)?;

    let points = line_points(values, context.layout, minimum, maximum);
    draw_trace(
        target,
        &points,
        config.marker_radius,
        chart_config.stroke_width,
    )?;
    Ok(())
}

pub(crate) fn draw_bar_chart<T, V>(
    target: &mut T,
    values: &[V; MAX_FORECAST_HOURS],
    context: &ChartRenderContext<'_, '_>,
    chart_config: ChartConfig,
    config: BarChartConfig,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
    V: Copy + Into<f32>,
{
    let maximum = config
        .maximum
        .unwrap_or_else(|| finite_range(values).1.max(1.0));
    draw_chart_grid_and_axes(target, context, 0.0, maximum, chart_config)?;
    draw_bars(target, values, maximum, context.layout, config)?;
    Ok(())
}

fn draw_chart_grid_and_axes<T>(
    target: &mut T,
    context: &ChartRenderContext<'_, '_>,
    minimum: f32,
    maximum: f32,
    chart_config: ChartConfig,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    draw_grid(
        target,
        context.layout,
        chart_config.grid_line_count,
        chart_config.stroke_width,
    )?;
    if chart_config.grid_line_count >= 2 {
        draw_scale_labels(
            target,
            context.viewport,
            context.layout,
            scale_values(minimum, maximum, chart_config.grid_line_count as usize),
            chart_config.decimal_places,
            context.style,
        )?;
    }
    draw_hour_axis(
        target,
        context.layout,
        context.time,
        context.axis_config,
        context.style,
        chart_config.stroke_width,
    )?;
    Ok(())
}

fn draw_grid<T>(
    target: &mut T,
    layout: ChartLayout,
    horizontal_line_count: u32,
    stroke_width: u32,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    if horizontal_line_count < 2 {
        return Ok(());
    }
    let style = PrimitiveStyle::with_stroke(BinaryColor::On, stroke_width);
    let divisions = horizontal_line_count - 1;
    for index in 0..horizontal_line_count {
        let y = layout.top().saturating_add(to_i32(proportional_offset(
            index,
            divisions,
            layout.height(),
        )));
        Line::new(Point::new(layout.left(), y), Point::new(layout.right(), y))
            .into_styled(style)
            .draw(target)?;
    }
    Ok(())
}

fn line_points(
    values: &[f32; MAX_FORECAST_HOURS],
    layout: ChartLayout,
    minimum: f32,
    maximum: f32,
) -> [Option<Point>; MAX_FORECAST_HOURS] {
    core::array::from_fn(|hour| {
        let value = values[hour];
        value.is_finite().then(|| {
            Point::new(
                layout.hour_position(hour, HourPosition::Center),
                layout.value_y(value, minimum, maximum),
            )
        })
    })
}

fn draw_trace<T>(
    target: &mut T,
    points: &[Option<Point>; MAX_FORECAST_HOURS],
    marker_radius: u32,
    stroke_width: u32,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    let line_style = PrimitiveStyle::with_stroke(BinaryColor::On, stroke_width);
    for pair in points.windows(2) {
        if let [Some(start), Some(end)] = pair {
            Line::new(*start, *end)
                .into_styled(line_style)
                .draw(target)?;
        }
    }
    for point in points.iter().flatten() {
        draw_marker(target, *point, marker_radius)?;
    }
    Ok(())
}

fn draw_marker<T>(target: &mut T, point: Point, radius: u32) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    let diameter = radius.saturating_mul(2);
    Circle::new(
        Point::new(
            point.x.saturating_sub(to_i32(radius)),
            point.y.saturating_sub(to_i32(radius)),
        ),
        diameter,
    )
    .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
    .draw(target)
}

fn draw_bars<T, V>(
    target: &mut T,
    values: &[V; MAX_FORECAST_HOURS],
    maximum: f32,
    layout: ChartLayout,
    config: BarChartConfig,
) -> Result<(), T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
    V: Copy + Into<f32>,
{
    let chart_height = layout.height();
    for (hour, value) in values.iter().copied().enumerate() {
        let value = value.into();
        if !value.is_finite() || !maximum.is_finite() || maximum <= 0.0 {
            continue;
        }
        let fraction = (value / maximum).clamp(0.0, 1.0);
        let bar_height = round_to_u32(chart_height as f32 * fraction);
        if bar_height == 0 {
            continue;
        }
        let interval_width = forecast_interval_width(layout, hour);
        if interval_width == 0 {
            continue;
        }
        let bar_width =
            proportional_width(interval_width, config.width_percent).min(interval_width);
        let bar_left = bar_left(layout, hour, bar_width);
        Rectangle::new(
            Point::new(bar_left, layout.bottom().saturating_sub(to_i32(bar_height))),
            Size::new(bar_width, bar_height),
        )
        .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
        .draw(target)?;
    }
    Ok(())
}

fn finite_range<V>(values: &[V; MAX_FORECAST_HOURS]) -> (f32, f32)
where
    V: Copy + Into<f32>,
{
    let mut minimum = f32::INFINITY;
    let mut maximum = f32::NEG_INFINITY;
    for value in values
        .iter()
        .copied()
        .map(Into::into)
        .filter(|value| value.is_finite())
    {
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

fn scale_value_at(index: usize, count: usize, minimum: f32, maximum: f32) -> f32 {
    assert!(count >= 2, "scale values require at least two labels");
    let fraction = index as f32 / (count - 1) as f32;
    maximum - (maximum - minimum) * fraction
}

pub(crate) fn scale_values(
    minimum: f32,
    maximum: f32,
    count: usize,
) -> impl ExactSizeIterator<Item = f32> {
    assert!(count >= 2, "scale values require at least two labels");
    (0..count).map(move |index| scale_value_at(index, count, minimum, maximum))
}

pub(crate) fn proportional_offset(index: u32, divisions: u32, extent: u32) -> u32 {
    if divisions == 0 {
        return 0;
    }

    let offset =
        (u64::from(extent) * u64::from(index) + u64::from(divisions) / 2) / u64::from(divisions);
    offset.try_into().unwrap_or(u32::MAX)
}

fn forecast_interval_width(layout: ChartLayout, hour: usize) -> u32 {
    layout
        .hour_position(hour + 1, HourPosition::Boundary)
        .saturating_sub(layout.hour_position(hour, HourPosition::Boundary))
        .try_into()
        .unwrap_or(0)
}

fn proportional_width(width: u32, percentage: u32) -> u32 {
    ((u64::from(width) * u64::from(percentage.min(100)) + 50) / 100)
        .try_into()
        .unwrap_or(u32::MAX)
        .max(1)
}

fn bar_left(layout: ChartLayout, hour: usize, bar_width: u32) -> i32 {
    let interval_width = forecast_interval_width(layout, hour);
    layout
        .hour_position(hour, HourPosition::Boundary)
        .saturating_add(to_i32(interval_width.saturating_sub(bar_width) / 2))
}

fn interval_position(index: usize, width: u32, centered: bool) -> u32 {
    let intervals = MAX_FORECAST_HOURS as u64;
    if intervals == 0 {
        return 0;
    }

    let numerator = if centered {
        (index as u64 * 2 + 1) * u64::from(width)
    } else {
        index as u64 * u64::from(width)
    };
    let denominator = if centered { intervals * 2 } else { intervals };
    let offset = (numerator + denominator / 2) / denominator;
    offset.try_into().unwrap_or(u32::MAX)
}

fn hour_offset(index: usize, width: u32, position: HourPosition) -> u32 {
    interval_position(index, width, matches!(position, HourPosition::Center))
}

#[cfg(test)]
pub(crate) fn hour_boundary_x(boundary: usize, left: u32, width: u32) -> u32 {
    left.saturating_add(hour_offset(boundary, width, HourPosition::Boundary))
}

fn value_y(value: f32, minimum: f32, maximum: f32, top: u32, bottom: u32) -> u32 {
    let height = bottom.saturating_sub(top);
    if maximum <= minimum || !value.is_finite() {
        return top.saturating_add(height / 2);
    }
    let fraction = ((value - minimum) / (maximum - minimum)).clamp(0.0, 1.0);
    bottom.saturating_sub(round_to_u32(height as f32 * fraction))
}

fn round_to_u32(value: f32) -> u32 {
    if value.is_finite() && value > 0.0 {
        (value + 0.5) as u32
    } else {
        0
    }
}

fn to_i32(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use framebuffer::{FrameBuffer, HEIGHT};

    #[test]
    fn hour_positions_use_integer_rounding() {
        let layout = ChartLayout::from_corners(Point::new(29, 68), Point::new(433, 218));

        assert_eq!(layout.hour_position(0, HourPosition::Center), 37);
        assert_eq!(layout.hour_position(24, HourPosition::Boundary), 433);
        assert_eq!(hour_boundary_x(0, 29, 404), 29);
    }

    #[test]
    fn scale_values_support_different_label_counts() {
        assert_eq!(
            collect_scale_values::<5>(0.0, 40.0),
            [40.0, 30.0, 20.0, 10.0, 0.0]
        );
        assert_eq!(collect_scale_values::<3>(0.0, 40.0), [40.0, 20.0, 0.0]);
    }

    #[test]
    fn proportional_offsets_round_to_nearest_pixel() {
        assert_eq!(proportional_offset(0, 3, 10), 0);
        assert_eq!(proportional_offset(1, 3, 10), 3);
        assert_eq!(proportional_offset(2, 3, 10), 7);
        assert_eq!(proportional_offset(3, 3, 10), 10);
        assert_eq!(proportional_offset(1, 0, 10), 0);
    }

    #[test]
    fn bar_width_uses_rounded_forecast_boundaries() {
        let layout = ChartLayout::from_corners(Point::zero(), Point::new(404, 100));

        assert_eq!(forecast_interval_width(layout, 0), 17);
        assert_eq!(
            proportional_width(forecast_interval_width(layout, 0), 55),
            9
        );
        assert_eq!(proportional_width(forecast_interval_width(layout, 0), 0), 1);
        assert_eq!(
            proportional_width(forecast_interval_width(layout, 0), 200),
            17
        );
    }

    #[test]
    fn adjacent_forecast_intervals_can_have_different_widths() {
        let layout = ChartLayout::from_corners(Point::zero(), Point::new(29, 100));

        assert_eq!(forecast_interval_width(layout, 0), 1);
        assert_eq!(forecast_interval_width(layout, 2), 2);
        let bar_width = proportional_width(forecast_interval_width(layout, 2), 100);
        let left = bar_left(layout, 2, bar_width);
        let right = left + bar_width as i32;
        assert!(left >= layout.hour_position(2, HourPosition::Boundary));
        assert!(right <= layout.hour_position(3, HourPosition::Boundary));
    }

    #[test]
    fn narrow_forecast_intervals_never_overflow_their_boundaries() {
        for width in 0..=MAX_FORECAST_HOURS as u32 * 2 {
            let layout = ChartLayout::from_corners(Point::zero(), Point::new(width as i32, 10));
            for hour in 0..MAX_FORECAST_HOURS {
                let interval_left = layout.hour_position(hour, HourPosition::Boundary);
                let interval_right = layout.hour_position(hour + 1, HourPosition::Boundary);
                let interval_width = forecast_interval_width(layout, hour);

                if interval_width == 0 {
                    continue;
                }
                let bar_width = proportional_width(interval_width, 100).min(interval_width);
                let left = bar_left(layout, hour, bar_width);
                let right = left + bar_width as i32;
                assert!(left >= interval_left);
                assert!(right <= interval_right);
            }
        }
    }

    #[test]
    fn non_finite_values_create_gaps_in_line_points() {
        let values = core::array::from_fn(|hour| if hour == 1 { f32::NAN } else { hour as f32 });
        let layout = ChartLayout::from_corners(Point::zero(), Point::new(100, 100));
        let points = line_points(&values, layout, 0.0, 23.0);

        assert!(points[0].is_some());
        assert!(points[1].is_none());
        assert!(points[2].is_some());
    }

    #[test]
    fn trace_does_not_connect_or_mark_a_missing_measurement() {
        let mut points = [None; MAX_FORECAST_HOURS];
        points[0] = Some(Point::new(10, 10));
        points[2] = Some(Point::new(30, 10));
        let mut framebuffer = FrameBuffer::new(0xFF);

        draw_trace(&mut framebuffer, &points, 2, 1).unwrap();

        assert!(logical_pixel_is_on(&framebuffer, 10, 10));
        assert!(!logical_pixel_is_on(&framebuffer, 20, 10));
        assert!(logical_pixel_is_on(&framebuffer, 30, 10));
    }

    fn logical_pixel_is_on(framebuffer: &FrameBuffer, x: u32, y: u32) -> bool {
        framebuffer.get_pixel(y as usize, HEIGHT - 1 - x as usize) == Some(BinaryColor::On)
    }

    fn collect_scale_values<const N: usize>(minimum: f32, maximum: f32) -> [f32; N] {
        let mut values = scale_values(minimum, maximum, N);
        core::array::from_fn(|_| values.next().unwrap())
    }
}
