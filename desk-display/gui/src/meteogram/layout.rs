use core::cell::Cell;

use embedded_graphics::{
    Drawable,
    mono_font::{
        MonoTextStyle,
        ascii::{FONT_6X10, FONT_6X13_BOLD},
    },
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::Rectangle,
};
use embedded_layout::prelude::View;
use weather_parser::WeatherSnapshot;

use super::{
    axis::{
        HOUR_LABEL_GLYPH_WIDTH, HOUR_LABEL_MAX_CHARS, HourAxisConfig, SCALE_LABEL_GAP,
        SCALE_LABEL_MAX_CHARS, SCALE_LABEL_RIGHT_MARGIN, draw_text,
    },
    chart::{
        BarChartConfig, ChartConfig, ChartLayout, ChartRenderContext, LineChartConfig,
        draw_bar_chart, draw_line_chart,
    },
    time::ForecastTime,
    viewport::Viewport,
};

pub(crate) struct ScreenLayout {
    viewport: Viewport,
    config: ScreenLayoutConfig,
}

impl ScreenLayout {
    pub(crate) const MINIMUM_WIDTH: u32 = 240;
    pub(crate) const MINIMUM_SUPPORTED_HEIGHT: u32 = 500;
    const MAXIMUM_SUPPORTED_HEIGHT: u32 = i32::MAX as u32;

    pub(crate) const fn new(viewport: Viewport, config: ScreenLayoutConfig) -> Self {
        Self { viewport, config }
    }

    pub(crate) fn fits(bounds: Rectangle, config: ScreenLayoutConfig) -> bool {
        if bounds.size.width < Self::MINIMUM_WIDTH
            || bounds.size.height < Self::MINIMUM_SUPPORTED_HEIGHT
            || bounds.size.height > Self::MAXIMUM_SUPPORTED_HEIGHT
        {
            return false;
        }
        let Some(minimum_height) = config.minimum_screen_height() else {
            return false;
        };

        bounds.size.height >= minimum_height
            && config.dimensions(Viewport::new(bounds)).content_height <= bounds.size.height
    }

    pub(crate) fn draw<T>(&self, target: &mut T, snapshot: &WeatherSnapshot) -> Result<(), T::Error>
    where
        T: DrawTarget<Color = BinaryColor>,
    {
        let time = ForecastTime::new(snapshot.start_timestamp_unix, snapshot.utc_offset_seconds);
        composed_sections(self.viewport, self.config, snapshot, &time, None).draw(target)?;
        Ok(())
    }
}

const HEADER_TEXT_PADDING: f32 = 12.0;
const HEADER_BOTTOM_PADDING: f32 = 6.0;
const CHART_TITLE_LEFT_PADDING: f32 = 8.0;
const HOUR_AXIS_LABEL_OFFSET: f32 = 6.0;
const HOUR_AXIS_LINE_OFFSET: f32 = 1.0;
const HOUR_AXIS_TICK_HALF_HEIGHT: f32 = 3.0;

#[derive(Clone, Copy)]
pub struct ScreenLayoutConfig {
    pub horizontal_padding: u32,
    pub section_spacing: u32,
    pub large_chart_height: u32,
    pub small_chart_height: u32,
    pub title_height: u32,
    pub title_to_chart_spacing: u32,
    pub precipitation_title_to_chart_spacing: u32,
    pub precipitation_chart_spacing: u32,
}

impl ScreenLayoutConfig {
    pub const DEFAULT: Self = Self {
        horizontal_padding: 5,
        section_spacing: 12,
        large_chart_height: 150,
        small_chart_height: 45,
        title_height: 10,
        title_to_chart_spacing: 15,
        precipitation_title_to_chart_spacing: 6,
        precipitation_chart_spacing: 1,
    };

    fn dimensions(self, viewport: Viewport) -> ScreenDimensions {
        let title_height = viewport.scale_y(self.title_height as f32);
        let title_to_chart_spacing = viewport.scale_y(self.title_to_chart_spacing as f32);
        let large_chart_height = viewport.scale_y(self.large_chart_height as f32);
        let small_chart_height = viewport.scale_y(self.small_chart_height as f32);
        let axis_bottom_padding = viewport
            .scale_y(HOUR_AXIS_LABEL_OFFSET)
            .saturating_add(FONT_6X10.character_size.height);
        let large_chart_top = title_height.saturating_add(title_to_chart_spacing);
        let precipitation_title_to_chart_spacing =
            viewport.scale_y(self.precipitation_title_to_chart_spacing as f32);
        let small_chart_top = title_height.saturating_add(precipitation_title_to_chart_spacing);
        let precipitation_chance_chart_top = large_chart_top.saturating_add(small_chart_top);
        let precipitation_chart_spacing = viewport.scale_y(self.precipitation_chart_spacing as f32);
        let precipitation_chance_height = precipitation_chance_chart_top
            .saturating_add(small_chart_height)
            .saturating_add(axis_bottom_padding);
        let precipitation_amount_height = small_chart_top
            .saturating_add(small_chart_height)
            .saturating_add(axis_bottom_padding);
        let large_section_height = large_chart_top
            .saturating_add(large_chart_height)
            .saturating_add(axis_bottom_padding);
        let precipitation_height = precipitation_chance_height
            .saturating_add(precipitation_chart_spacing)
            .saturating_add(precipitation_amount_height);
        let header_height = viewport
            .scale_y(HEADER_TEXT_PADDING)
            .saturating_add(FONT_6X13_BOLD.character_size.height)
            .saturating_add(viewport.scale_y(HEADER_BOTTOM_PADDING));
        let section_spacing = viewport.scale_y(self.section_spacing as f32);
        let mut dimensions = ScreenDimensions {
            header_height,
            section_spacing,
            large_chart_top,
            large_chart_height,
            large_section_height,
            small_chart_top,
            small_chart_height,
            precipitation_chance_chart_top,
            precipitation_chance_height,
            precipitation_amount_height,
            precipitation_chart_spacing,
            precipitation_height,
            content_height: 0,
        };
        dimensions.content_height =
            content_height(header_height, section_spacing, &SECTION_KINDS, dimensions);
        dimensions
    }

    fn minimum_screen_height(self) -> Option<u32> {
        let dimensions_at_height = |height| {
            let viewport = Viewport::new(Rectangle::new(
                Point::zero(),
                Size::new(ScreenLayout::MINIMUM_WIDTH, height),
            ));
            self.dimensions(viewport)
        };
        let fits_at_height = |height| dimensions_at_height(height).content_height <= height;
        let content_height_at = |height| dimensions_at_height(height).content_height;
        let minimum = ScreenLayout::MINIMUM_SUPPORTED_HEIGHT;
        let maximum = ScreenLayout::MAXIMUM_SUPPORTED_HEIGHT;

        if !fits_at_height(maximum) {
            return None;
        }

        find_minimum_fitting_height(minimum, maximum, &fits_at_height, &content_height_at)
    }
}

impl Default for ScreenLayoutConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

fn find_minimum_fitting_height<F, C>(
    low: u32,
    high: u32,
    fits_at_height: &F,
    content_height_at: &C,
) -> Option<u32>
where
    F: Fn(u32) -> bool,
    C: Fn(u32) -> u32,
{
    // Independent rounding can make the fit predicate toggle; content dimensions remain monotonic.
    if content_height_at(low) > high {
        return None;
    }
    if fits_at_height(low) {
        return Some(low);
    }
    if low == high {
        return None;
    }

    let middle = low + (high - low) / 2;
    find_minimum_fitting_height(low, middle, fits_at_height, content_height_at).or_else(|| {
        find_minimum_fitting_height(middle + 1, high, fits_at_height, content_height_at)
    })
}

#[derive(Clone, Copy)]
struct ScreenDimensions {
    header_height: u32,
    section_spacing: u32,
    large_chart_top: u32,
    large_chart_height: u32,
    large_section_height: u32,
    small_chart_top: u32,
    small_chart_height: u32,
    precipitation_chance_chart_top: u32,
    precipitation_chance_height: u32,
    precipitation_amount_height: u32,
    precipitation_chart_spacing: u32,
    precipitation_height: u32,
    content_height: u32,
}

#[derive(Clone, Copy)]
struct ChartGeometry {
    left: u32,
    right: u32,
}

impl ChartGeometry {
    fn new(viewport: Viewport, config: ScreenLayoutConfig) -> Self {
        let left = viewport
            .scale_x(config.horizontal_padding as f32)
            .saturating_add(HOUR_LABEL_MAX_CHARS * HOUR_LABEL_GLYPH_WIDTH / 2);
        let scale_label_width = SCALE_LABEL_MAX_CHARS * super::axis::SCALE_LABEL_GLYPH_WIDTH;
        let right = viewport
            .width()
            .saturating_sub(scale_label_width + SCALE_LABEL_GAP + SCALE_LABEL_RIGHT_MARGIN);
        Self { left, right }
    }

    fn layout(
        self,
        viewport: Viewport,
        section_top: i32,
        chart_top: u32,
        chart_height: u32,
    ) -> ChartLayout {
        ChartLayout::from_corners(
            viewport.point_in_section(section_top, self.left, chart_top),
            viewport.point_in_section(
                section_top,
                self.right,
                chart_top.saturating_add(chart_height),
            ),
        )
    }
}

#[derive(Clone, Copy)]
enum SectionKind {
    Header,
    Temperature,
    Precipitation,
    Wind,
}

const SECTION_KINDS: [SectionKind; 3] = [
    SectionKind::Temperature,
    SectionKind::Precipitation,
    SectionKind::Wind,
];
const SECTION_COUNT: usize = SECTION_KINDS.len();
const MAX_TRACKED_BOUNDS_PER_SECTION: usize = 2;
const HEADER_TRACKED_BOUNDS_COUNT: usize = 1;
const TRACKED_BOUNDS_CAPACITY: usize =
    HEADER_TRACKED_BOUNDS_COUNT + SECTION_COUNT * MAX_TRACKED_BOUNDS_PER_SECTION;

#[derive(Clone, Copy)]
struct TrackedBoundsLayout {
    y_offset: u32,
    height: u32,
}

#[derive(Clone, Copy)]
struct SectionLayout {
    height: u32,
    tracked_bounds: [Option<TrackedBoundsLayout>; MAX_TRACKED_BOUNDS_PER_SECTION],
}

fn section_layout(kind: SectionKind, dimensions: ScreenDimensions) -> SectionLayout {
    match kind {
        SectionKind::Header => SectionLayout {
            height: dimensions.header_height,
            tracked_bounds: [
                Some(TrackedBoundsLayout {
                    y_offset: 0,
                    height: dimensions.header_height,
                }),
                None,
            ],
        },
        SectionKind::Temperature | SectionKind::Wind => SectionLayout {
            height: dimensions.large_section_height,
            tracked_bounds: [
                Some(TrackedBoundsLayout {
                    y_offset: 0,
                    height: dimensions.large_section_height,
                }),
                None,
            ],
        },
        SectionKind::Precipitation => SectionLayout {
            height: dimensions.precipitation_height,
            tracked_bounds: [
                Some(TrackedBoundsLayout {
                    y_offset: 0,
                    height: dimensions.precipitation_chance_height,
                }),
                Some(TrackedBoundsLayout {
                    y_offset: dimensions
                        .precipitation_chance_height
                        .saturating_add(dimensions.precipitation_chart_spacing),
                    height: dimensions.precipitation_amount_height,
                }),
            ],
        },
    }
}

fn content_height(
    header_height: u32,
    section_spacing: u32,
    section_kinds: &[SectionKind],
    dimensions: ScreenDimensions,
) -> u32 {
    section_kinds.iter().fold(header_height, |height, kind| {
        height
            .saturating_add(section_spacing)
            .saturating_add(section_layout(*kind, dimensions).height)
    })
}

#[derive(Clone, Copy)]
struct TrackedBounds<'a> {
    cell: &'a Cell<Rectangle>,
    y_offset: u32,
    height: u32,
}

#[derive(Clone, Copy)]
struct SectionContext<'a> {
    viewport: Viewport,
    dimensions: ScreenDimensions,
    chart_geometry: ChartGeometry,
    snapshot: &'a WeatherSnapshot,
    time: &'a ForecastTime,
}

struct SectionView<'a> {
    kind: SectionKind,
    viewport: Viewport,
    dimensions: ScreenDimensions,
    chart_geometry: ChartGeometry,
    snapshot: &'a WeatherSnapshot,
    time: &'a ForecastTime,
    bounds: Rectangle,
    tracked_bounds: [Option<TrackedBounds<'a>>; MAX_TRACKED_BOUNDS_PER_SECTION],
}

impl<'a> SectionView<'a> {
    fn new(
        kind: SectionKind,
        top: u32,
        height: u32,
        context: SectionContext<'a>,
        tracked_bounds: [Option<TrackedBounds<'a>>; MAX_TRACKED_BOUNDS_PER_SECTION],
    ) -> Self {
        let origin = context.viewport.bounds().top_left;
        let bounds = Rectangle::new(
            Point::new(origin.x, origin.y.saturating_add(to_i32(top))),
            Size::new(context.viewport.width(), height),
        );
        let section = Self {
            kind,
            viewport: context.viewport,
            dimensions: context.dimensions,
            chart_geometry: context.chart_geometry,
            snapshot: context.snapshot,
            time: context.time,
            bounds,
            tracked_bounds,
        };
        section.update_tracked_bounds();
        section
    }

    fn point(&self, x: f32, y: f32) -> Point {
        self.point_scaled(self.viewport.scale_x(x), self.viewport.scale_y(y))
    }

    fn point_scaled(&self, x: u32, y: u32) -> Point {
        self.viewport.point_in_section(self.bounds.top_left.y, x, y)
    }

    fn title_point(&self, y: u32) -> Point {
        self.point_scaled(self.viewport.scale_x(CHART_TITLE_LEFT_PADDING), y)
    }

    fn chart_layout(&self, top: u32, height: u32) -> ChartLayout {
        self.chart_geometry
            .layout(self.viewport, self.bounds.top_left.y, top, height)
    }

    fn hour_axis_config(&self) -> HourAxisConfig {
        HourAxisConfig {
            line_offset: self.viewport.scale_y(HOUR_AXIS_LINE_OFFSET),
            tick_half_height: self.viewport.scale_y(HOUR_AXIS_TICK_HALF_HEIGHT),
            label_offset: self.viewport.scale_y(HOUR_AXIS_LABEL_OFFSET),
        }
    }

    fn chart_render_context<'view, 'font>(
        &'view self,
        layout: ChartLayout,
        style: MonoTextStyle<'font, BinaryColor>,
    ) -> ChartRenderContext<'view, 'font> {
        ChartRenderContext {
            viewport: &self.viewport,
            layout,
            time: self.time,
            axis_config: self.hour_axis_config(),
            style,
        }
    }

    fn draw<T>(&self, target: &mut T) -> Result<(), T::Error>
    where
        T: DrawTarget<Color = BinaryColor>,
    {
        let text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
        match self.kind {
            SectionKind::Header => {
                let title_style = MonoTextStyle::new(&FONT_6X13_BOLD, BinaryColor::On);
                draw_text(
                    target,
                    self.time.date(),
                    self.point(HEADER_TEXT_PADDING, HEADER_TEXT_PADDING),
                    title_style,
                )?;
            }
            SectionKind::Temperature => {
                draw_text(target, "TEMPERATURE (C)", self.title_point(0), text_style)?;
                draw_line_chart(
                    target,
                    &self.snapshot.temperature_celsius,
                    &self.chart_render_context(
                        self.chart_layout(
                            self.dimensions.large_chart_top,
                            self.dimensions.large_chart_height,
                        ),
                        text_style,
                    ),
                    ChartConfig {
                        decimal_places: 1,
                        ..ChartConfig::default()
                    },
                    LineChartConfig {
                        zero_floor: false,
                        marker_radius: 2,
                    },
                )?;
            }
            SectionKind::Precipitation => {
                let amount_top = self
                    .dimensions
                    .precipitation_chance_height
                    .saturating_add(self.dimensions.precipitation_chart_spacing);
                draw_text(target, "PRECIPITATION", self.title_point(0), text_style)?;
                draw_text(
                    target,
                    "CHANCE (%)",
                    self.title_point(self.dimensions.large_chart_top),
                    text_style,
                )?;
                draw_bar_chart(
                    target,
                    &self.snapshot.precipitation_probability_percent,
                    &self.chart_render_context(
                        self.chart_layout(
                            self.dimensions.precipitation_chance_chart_top,
                            self.dimensions.small_chart_height,
                        ),
                        text_style,
                    ),
                    ChartConfig {
                        grid_line_count: 3,
                        ..ChartConfig::default()
                    },
                    BarChartConfig {
                        maximum: Some(100.0),
                        width_percent: 55,
                    },
                )?;
                draw_text(
                    target,
                    "AMOUNT (MM)",
                    self.title_point(amount_top),
                    text_style,
                )?;
                draw_bar_chart(
                    target,
                    &self.snapshot.precipitation_mm,
                    &self.chart_render_context(
                        self.chart_layout(
                            amount_top.saturating_add(self.dimensions.small_chart_top),
                            self.dimensions.small_chart_height,
                        ),
                        text_style,
                    ),
                    ChartConfig {
                        grid_line_count: 3,
                        decimal_places: 1,
                        ..ChartConfig::default()
                    },
                    BarChartConfig {
                        maximum: None,
                        width_percent: 55,
                    },
                )?;
            }
            SectionKind::Wind => {
                draw_text(target, "WIND SPEED (KM/H)", self.title_point(0), text_style)?;
                draw_line_chart(
                    target,
                    &self.snapshot.wind_speed_kmh,
                    &self.chart_render_context(
                        self.chart_layout(
                            self.dimensions.large_chart_top,
                            self.dimensions.large_chart_height,
                        ),
                        text_style,
                    ),
                    ChartConfig::default(),
                    LineChartConfig {
                        zero_floor: true,
                        marker_radius: 2,
                    },
                )?;
            }
        }
        Ok(())
    }

    fn update_tracked_bounds(&self) {
        for tracked in self.tracked_bounds.iter().flatten() {
            tracked.cell.set(Rectangle::new(
                Point::new(
                    self.bounds.top_left.x,
                    self.bounds
                        .top_left
                        .y
                        .saturating_add(to_i32(tracked.y_offset)),
                ),
                Size::new(self.bounds.size.width, tracked.height),
            ));
        }
    }
}

impl View for SectionView<'_> {
    fn translate_impl(&mut self, by: Point) {
        self.bounds.top_left.x = self.bounds.top_left.x.saturating_add(by.x);
        self.bounds.top_left.y = self.bounds.top_left.y.saturating_add(by.y);
        self.update_tracked_bounds();
    }

    fn bounds(&self) -> Rectangle {
        self.bounds
    }
}

impl Drawable for SectionView<'_> {
    type Color = BinaryColor;
    type Output = ();

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
    where
        D: DrawTarget<Color = Self::Color>,
    {
        SectionView::draw(self, target)
    }
}

struct ComposedSections<'a> {
    header: SectionView<'a>,
    sections: [SectionView<'a>; SECTION_COUNT],
    bounds: Rectangle,
}

impl View for ComposedSections<'_> {
    fn translate_impl(&mut self, by: Point) {
        self.header.translate_impl(by);
        for section in &mut self.sections {
            section.translate_impl(by);
        }
        self.bounds.top_left.x = self.bounds.top_left.x.saturating_add(by.x);
        self.bounds.top_left.y = self.bounds.top_left.y.saturating_add(by.y);
    }

    fn bounds(&self) -> Rectangle {
        self.bounds
    }
}

impl Drawable for ComposedSections<'_> {
    type Color = BinaryColor;
    type Output = ();

    fn draw<T>(&self, target: &mut T) -> Result<Self::Output, T::Error>
    where
        T: DrawTarget<Color = Self::Color>,
    {
        self.header.draw(target)?;
        for section in &self.sections {
            section.draw(target)?;
        }
        Ok(())
    }
}

fn composed_sections<'a>(
    viewport: Viewport,
    config: ScreenLayoutConfig,
    snapshot: &'a WeatherSnapshot,
    time: &'a ForecastTime,
    anchors: Option<&'a [Cell<Rectangle>; TRACKED_BOUNDS_CAPACITY]>,
) -> ComposedSections<'a> {
    let dimensions = config.dimensions(viewport);
    let context = SectionContext {
        viewport,
        dimensions,
        chart_geometry: ChartGeometry::new(viewport, config),
        snapshot,
        time,
    };
    let mut next_anchor_index = 0;
    let header_layout = section_layout(SectionKind::Header, dimensions);
    let header = SectionView::new(
        SectionKind::Header,
        0,
        header_layout.height,
        context,
        tracked_bounds_for_layout(anchors, &mut next_anchor_index, header_layout),
    );

    let mut previous_bottom = header_layout.height;
    let sections = core::array::from_fn(|index| {
        let kind = SECTION_KINDS[index];
        let layout = section_layout(kind, dimensions);
        let top = previous_bottom.saturating_add(dimensions.section_spacing);
        previous_bottom = top.saturating_add(layout.height);
        SectionView::new(
            kind,
            top,
            layout.height,
            context,
            tracked_bounds_for_layout(anchors, &mut next_anchor_index, layout),
        )
    });
    let origin = viewport.bounds().top_left;

    ComposedSections {
        header,
        sections,
        bounds: Rectangle::new(
            origin,
            Size::new(viewport.width(), dimensions.content_height),
        ),
    }
}

fn tracked_bounds_for_layout<'a>(
    anchors: Option<&'a [Cell<Rectangle>; TRACKED_BOUNDS_CAPACITY]>,
    next_anchor_index: &mut usize,
    layout: SectionLayout,
) -> [Option<TrackedBounds<'a>>; MAX_TRACKED_BOUNDS_PER_SECTION] {
    layout.tracked_bounds.map(|tracked| {
        tracked.and_then(|tracked| {
            let index = *next_anchor_index;
            *next_anchor_index += 1;
            anchors.map(|anchors| TrackedBounds {
                cell: &anchors[index],
                y_offset: tracked.y_offset,
                height: tracked.height,
            })
        })
    })
}

fn to_i32(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_are_derived_from_shared_chart_dimensions_and_spacing() {
        let viewport = Viewport::new(Rectangle::new(Point::zero(), Size::new(480, 800)));
        let config = ScreenLayoutConfig::default();
        let dimensions = config.dimensions(viewport);
        let snapshot = WeatherSnapshot::new(0, [0.0; 24], [0; 24], [0.0; 24], [0.0; 24], [0; 24]);
        let time = ForecastTime::new(0, 0);
        let sections = composed_sections(viewport, config, &snapshot, &time, None);

        assert_eq!(dimensions.large_chart_height, 150);
        assert_eq!(dimensions.small_chart_height, 45);
        assert_eq!(dimensions.large_section_height, 191);
        assert_eq!(dimensions.precipitation_chance_height, 102);
        assert_eq!(dimensions.precipitation_amount_height, 77);
        assert_eq!(dimensions.precipitation_height, 180);
        assert_eq!(sections.sections.len(), SECTION_COUNT);
    }

    #[test]
    fn section_positions_and_content_height_follow_layout_invariants() {
        let viewport = Viewport::new(Rectangle::new(Point::zero(), Size::new(480, 800)));
        let config = ScreenLayoutConfig::default();
        let dimensions = config.dimensions(viewport);
        let snapshot = WeatherSnapshot::new(0, [0.0; 24], [0; 24], [0.0; 24], [0.0; 24], [0; 24]);
        let time = ForecastTime::new(0, 0);
        let sections = composed_sections(viewport, config, &snapshot, &time, None);

        assert_eq!(sections.header.bounds().top_left.y, 0);
        assert!(sections.header.bounds().size.height > 0);
        let first = sections.sections.first().unwrap().bounds();
        assert_eq!(
            first.top_left.y,
            sections.header.bounds().size.height as i32 + dimensions.section_spacing as i32
        );

        for (section, kind) in sections.sections.iter().zip(SECTION_KINDS) {
            let bounds = section.bounds();
            assert!(bounds.size.height > 0);
            assert_eq!(bounds.size.height, section_layout(kind, dimensions).height);
        }
        for adjacent in sections.sections.windows(2) {
            let previous = adjacent[0].bounds();
            let following = adjacent[1].bounds();
            let expected_top = previous
                .top_left
                .y
                .saturating_add(previous.size.height as i32)
                .saturating_add(dimensions.section_spacing as i32);
            assert!(following.top_left.y >= previous.top_left.y + previous.size.height as i32);
            assert_eq!(following.top_left.y, expected_top);
        }

        let final_bottom = sections
            .sections
            .last()
            .map(|section| {
                let bounds = section.bounds();
                bounds.top_left.y.saturating_add(bounds.size.height as i32)
            })
            .unwrap_or(sections.header.bounds().size.height as i32);
        assert_eq!(sections.bounds.size.height as i32, final_bottom);
        assert_eq!(dimensions.content_height as i32, final_bottom);
    }

    #[test]
    fn adding_a_section_adds_its_height_and_preceding_spacing() {
        let viewport = Viewport::new(Rectangle::new(Point::zero(), Size::new(480, 800)));
        let config = ScreenLayoutConfig::default();
        let dimensions = config.dimensions(viewport);
        let mut expanded_kinds = [SectionKind::Temperature; SECTION_COUNT + 1];
        expanded_kinds[..SECTION_COUNT].copy_from_slice(&SECTION_KINDS);
        expanded_kinds[SECTION_COUNT] = SECTION_KINDS[0];

        let current_height = content_height(
            dimensions.header_height,
            dimensions.section_spacing,
            &SECTION_KINDS,
            dimensions,
        );
        let expanded_height = content_height(
            dimensions.header_height,
            dimensions.section_spacing,
            &expanded_kinds,
            dimensions,
        );

        assert_eq!(
            expanded_height,
            current_height
                + dimensions.section_spacing
                + section_layout(SECTION_KINDS[0], dimensions).height
        );
    }

    #[test]
    fn changing_chart_heights_updates_section_and_content_dimensions() {
        let viewport = Viewport::new(Rectangle::new(Point::zero(), Size::new(480, 800)));
        let config = ScreenLayoutConfig::default();
        let defaults = config.dimensions(viewport);
        let larger_charts = ScreenLayoutConfig {
            large_chart_height: config.large_chart_height + 20,
            small_chart_height: config.small_chart_height + 10,
            ..config
        }
        .dimensions(viewport);

        assert_eq!(
            larger_charts.large_section_height,
            defaults.large_section_height + 20
        );
        assert_eq!(
            larger_charts.precipitation_height,
            defaults.precipitation_height + 20
        );
        assert_eq!(larger_charts.content_height, defaults.content_height + 60);
    }

    #[test]
    fn every_chart_uses_the_same_horizontal_boundaries() {
        let viewport = Viewport::new(Rectangle::new(Point::zero(), Size::new(480, 800)));
        let config = ScreenLayoutConfig::default();
        let geometry = ChartGeometry::new(viewport, config);
        let layouts = chart_layouts(geometry, viewport);

        assert!(layouts.iter().all(|layout| layout.left() == 11));
        assert!(layouts.iter().all(|layout| layout.right() == 433));

        let padded_geometry = ChartGeometry::new(
            viewport,
            ScreenLayoutConfig {
                horizontal_padding: config.horizontal_padding + 10,
                ..config
            },
        );
        let padded_layouts = chart_layouts(padded_geometry, viewport);
        assert!(padded_layouts.iter().all(|layout| layout.left() == 21));
        assert!(padded_layouts.iter().all(|layout| layout.right() == 433));
    }

    fn chart_layouts(geometry: ChartGeometry, viewport: Viewport) -> [ChartLayout; 3] {
        [
            geometry.layout(viewport, 0, 10, 150),
            geometry.layout(viewport, 200, 30, 45),
            geometry.layout(viewport, 400, 50, 45),
        ]
    }

    #[test]
    fn section_spacing_moves_later_sections_without_changing_their_heights() {
        let viewport = Viewport::new(Rectangle::new(Point::zero(), Size::new(480, 800)));
        let config = ScreenLayoutConfig::default();
        let snapshot = WeatherSnapshot::new(0, [0.0; 24], [0; 24], [0.0; 24], [0.0; 24], [0; 24]);
        let time = ForecastTime::new(0, 0);
        let default_sections = composed_sections(viewport, config, &snapshot, &time, None);
        let wider_config = ScreenLayoutConfig {
            section_spacing: config.section_spacing + 5,
            ..config
        };
        let wider_sections = composed_sections(viewport, wider_config, &snapshot, &time, None);

        assert_eq!(
            wider_sections.header.bounds().top_left.y,
            default_sections.header.bounds().top_left.y
        );
        for (index, (default, wider)) in default_sections
            .sections
            .iter()
            .zip(wider_sections.sections.iter())
            .enumerate()
        {
            assert_eq!(
                wider.bounds().top_left.y,
                default.bounds().top_left.y + (index as i32 + 1) * 5
            );
            assert_eq!(wider.bounds().size, default.bounds().size);
        }
    }

    #[test]
    fn precipitation_title_spacing_updates_both_charts_and_section_height() {
        let viewport = Viewport::new(Rectangle::new(Point::zero(), Size::new(480, 800)));
        let config = ScreenLayoutConfig::default();
        let defaults = config.dimensions(viewport);
        let adjusted = ScreenLayoutConfig {
            precipitation_title_to_chart_spacing: config.precipitation_title_to_chart_spacing + 4,
            ..config
        }
        .dimensions(viewport);

        assert_eq!(adjusted.small_chart_top, defaults.small_chart_top + 4);
        assert_eq!(
            adjusted.precipitation_chance_chart_top,
            defaults.precipitation_chance_chart_top + 4
        );
        assert_eq!(
            adjusted.precipitation_chance_height,
            defaults.precipitation_chance_height + 4
        );
        assert_eq!(
            adjusted.precipitation_chance_height
                + adjusted.precipitation_chart_spacing
                + adjusted.small_chart_top,
            defaults.precipitation_chance_height
                + defaults.precipitation_chart_spacing
                + defaults.small_chart_top
                + 8
        );
        assert_eq!(
            adjusted.precipitation_height,
            defaults.precipitation_height + 8
        );
    }

    #[test]
    fn minimum_dimensions_include_the_configured_content_and_supported_floor() {
        let config = ScreenLayoutConfig::default();
        let minimum_height = config.minimum_screen_height().unwrap();
        assert!(minimum_height >= ScreenLayout::MINIMUM_SUPPORTED_HEIGHT);
        assert!(
            config
                .dimensions(Viewport::new(Rectangle::new(
                    Point::zero(),
                    Size::new(ScreenLayout::MINIMUM_WIDTH, minimum_height),
                )))
                .content_height
                <= minimum_height
        );
        assert!(ScreenLayout::fits(
            Rectangle::new(
                Point::zero(),
                Size::new(ScreenLayout::MINIMUM_WIDTH, minimum_height),
            ),
            config,
        ));
        assert!(!ScreenLayout::fits(
            Rectangle::new(
                Point::zero(),
                Size::new(ScreenLayout::MINIMUM_WIDTH - 1, minimum_height),
            ),
            config,
        ));
        assert!(!ScreenLayout::fits(
            Rectangle::new(
                Point::zero(),
                Size::new(ScreenLayout::MINIMUM_WIDTH, minimum_height - 1),
            ),
            config,
        ));

        let taller_config = ScreenLayoutConfig {
            large_chart_height: 220,
            ..config
        };
        let taller_minimum_height = taller_config.minimum_screen_height().unwrap();
        assert!(taller_minimum_height > minimum_height);
        assert!(ScreenLayout::fits(
            Rectangle::new(
                Point::zero(),
                Size::new(ScreenLayout::MINIMUM_WIDTH, taller_minimum_height),
            ),
            taller_config,
        ));
    }

    #[test]
    fn minimum_height_search_finds_first_fit_when_rounding_breaks_monotonicity() {
        let config = ScreenLayoutConfig {
            large_chart_height: 261,
            ..ScreenLayoutConfig::default()
        };

        let minimum_height = config.minimum_screen_height().unwrap();
        assert!(minimum_height < ScreenLayout::MAXIMUM_SUPPORTED_HEIGHT);
        let fits_at_height = |height| {
            let viewport = Viewport::new(Rectangle::new(
                Point::zero(),
                Size::new(ScreenLayout::MINIMUM_WIDTH, height),
            ));
            config.dimensions(viewport).content_height <= height
        };
        assert!(fits_at_height(minimum_height));
        assert!(
            (ScreenLayout::MINIMUM_SUPPORTED_HEIGHT..minimum_height)
                .all(|height| !fits_at_height(height))
        );
        assert!(
            (minimum_height..minimum_height + 1_000)
                .any(|height| fits_at_height(height) && !fits_at_height(height + 1))
        );
        assert!(ScreenLayout::fits(
            Rectangle::new(
                Point::zero(),
                Size::new(ScreenLayout::MINIMUM_WIDTH, minimum_height),
            ),
            config,
        ));
    }

    #[test]
    fn minimum_height_uses_calculated_dimensions_at_the_supported_maximum() {
        let config = ScreenLayoutConfig {
            large_chart_height: 262,
            ..ScreenLayoutConfig::default()
        };
        let maximum = ScreenLayout::MAXIMUM_SUPPORTED_HEIGHT;
        let maximum_viewport = Viewport::new(Rectangle::new(
            Point::zero(),
            Size::new(ScreenLayout::MINIMUM_WIDTH, maximum),
        ));
        let maximum_fits = config.dimensions(maximum_viewport).content_height <= maximum;
        let minimum_height = config.minimum_screen_height();

        assert_eq!(minimum_height.is_some(), maximum_fits);
        assert_eq!(
            ScreenLayout::fits(maximum_viewport.bounds(), config),
            maximum_fits
        );
        if let Some(minimum_height) = minimum_height {
            let viewport = Viewport::new(Rectangle::new(
                Point::zero(),
                Size::new(ScreenLayout::MINIMUM_WIDTH, minimum_height),
            ));
            assert!(config.dimensions(viewport).content_height <= minimum_height);
        }
    }
}
