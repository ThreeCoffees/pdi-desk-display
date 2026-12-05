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
}

impl Default for ScreenLayoutConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl ScreenLayoutConfig {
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
        let content_height = header_height
            .saturating_add(section_spacing)
            .saturating_add(large_section_height)
            .saturating_add(section_spacing)
            .saturating_add(precipitation_height)
            .saturating_add(section_spacing)
            .saturating_add(large_section_height);

        ScreenDimensions {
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
            content_height,
        }
    }

    fn minimum_screen_height(self) -> Option<u32> {
        let mut height = ScreenLayout::MINIMUM_SUPPORTED_HEIGHT;
        // Vertical dimensions scale with the candidate height, so find their fixed point.
        loop {
            let viewport = Viewport::new(Rectangle::new(
                Point::zero(),
                Size::new(ScreenLayout::MINIMUM_WIDTH, height),
            ));
            let required = self.dimensions(viewport).content_height;
            if required <= height {
                return Some(height);
            }
            // The font heights exceed the rounding error when scaled dimensions grow by a full
            // reference height, so such a layout cannot converge once it exceeds the floor.
            if self.scaled_height_units() >= Viewport::REFERENCE_HEIGHT as u64 {
                return None;
            }
            let next_height = required.max(ScreenLayout::MINIMUM_SUPPORTED_HEIGHT);
            if next_height > ScreenLayout::MAXIMUM_SUPPORTED_HEIGHT {
                return None;
            }
            height = next_height;
        }
    }

    fn scaled_height_units(self) -> u64 {
        // Weights count repeated charts, spacings, and padding in the total content height.
        HEADER_TEXT_PADDING as u64
            + HEADER_BOTTOM_PADDING as u64
            + 3 * self.section_spacing as u64
            + 5 * self.title_height as u64
            + 3 * self.title_to_chart_spacing as u64
            + 2 * self.large_chart_height as u64
            + 2 * self.small_chart_height as u64
            + 4 * HOUR_AXIS_LABEL_OFFSET as u64
            + 2 * self.precipitation_title_to_chart_spacing as u64
            + self.precipitation_chart_spacing as u64
    }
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

#[derive(Clone, Copy)]
struct TrackedBounds<'a> {
    cell: &'a Cell<Rectangle>,
    y_offset: u32,
    height: u32,
}

struct SectionView<'a> {
    kind: SectionKind,
    viewport: Viewport,
    dimensions: ScreenDimensions,
    chart_geometry: ChartGeometry,
    snapshot: &'a WeatherSnapshot,
    time: &'a ForecastTime,
    bounds: Rectangle,
    tracked_bounds: [Option<TrackedBounds<'a>>; 2],
}

impl<'a> SectionView<'a> {
    fn new(
        kind: SectionKind,
        top: u32,
        height: u32,
        viewport: Viewport,
        dimensions: ScreenDimensions,
        chart_geometry: ChartGeometry,
        snapshot: &'a WeatherSnapshot,
        time: &'a ForecastTime,
        tracked_bounds: [Option<TrackedBounds<'a>>; 2],
    ) -> Self {
        let origin = viewport.bounds().top_left;
        let bounds = Rectangle::new(
            Point::new(origin.x, origin.y.saturating_add(to_i32(top))),
            Size::new(viewport.width(), height),
        );
        let section = Self {
            kind,
            viewport,
            dimensions,
            chart_geometry,
            snapshot,
            time,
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
    sections: [SectionView<'a>; 4],
    bounds: Rectangle,
}

impl View for ComposedSections<'_> {
    fn translate_impl(&mut self, by: Point) {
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
    anchors: Option<&'a [Cell<Rectangle>; 5]>,
) -> ComposedSections<'a> {
    let dimensions = config.dimensions(viewport);
    let chart_geometry = ChartGeometry::new(viewport, config);
    let section_heights = [
        dimensions.header_height,
        dimensions.large_section_height,
        dimensions.precipitation_height,
        dimensions.large_section_height,
    ];
    let mut section_tops = [0; 4];
    let mut content_height: u32 = 0;
    for (index, height) in section_heights.into_iter().enumerate() {
        section_tops[index] = content_height;
        content_height = content_height.saturating_add(height);
        if index + 1 < section_heights.len() {
            content_height = content_height.saturating_add(dimensions.section_spacing);
        }
    }

    let sections = core::array::from_fn(|index| {
        let tracked_bounds = match index {
            0 => [
                tracked_bounds(anchors, 0, 0, dimensions.header_height),
                None,
            ],
            1 => [
                tracked_bounds(anchors, 1, 0, dimensions.large_section_height),
                None,
            ],
            2 => [
                tracked_bounds(anchors, 2, 0, dimensions.precipitation_chance_height),
                tracked_bounds(
                    anchors,
                    3,
                    dimensions
                        .precipitation_chance_height
                        .saturating_add(dimensions.precipitation_chart_spacing),
                    dimensions.precipitation_amount_height,
                ),
            ],
            _ => [
                tracked_bounds(anchors, 4, 0, dimensions.large_section_height),
                None,
            ],
        };
        let kind = [
            SectionKind::Header,
            SectionKind::Temperature,
            SectionKind::Precipitation,
            SectionKind::Wind,
        ][index];
        SectionView::new(
            kind,
            section_tops[index],
            section_heights[index],
            viewport,
            dimensions,
            chart_geometry,
            snapshot,
            time,
            tracked_bounds,
        )
    });
    let origin = viewport.bounds().top_left;

    ComposedSections {
        sections,
        bounds: Rectangle::new(origin, Size::new(viewport.width(), content_height)),
    }
}

fn tracked_bounds<'a>(
    anchors: Option<&'a [Cell<Rectangle>; 5]>,
    index: usize,
    y_offset: u32,
    height: u32,
) -> Option<TrackedBounds<'a>> {
    anchors.map(|anchors| TrackedBounds {
        cell: &anchors[index],
        y_offset,
        height,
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
        let anchors = core::array::from_fn(|_| Cell::new(Rectangle::zero()));
        let _sections = composed_sections(viewport, config, &snapshot, &time, Some(&anchors));

        assert_eq!(dimensions.large_chart_height, 150);
        assert_eq!(dimensions.small_chart_height, 45);
        assert_eq!(dimensions.large_section_height, 191);
        assert_eq!(dimensions.precipitation_chance_height, 102);
        assert_eq!(dimensions.precipitation_amount_height, 77);
        assert_eq!(dimensions.precipitation_height, 180);

        let expected_y = [0, 43, 246, 349, 438];
        for (index, expected) in expected_y.into_iter().enumerate() {
            assert_eq!(anchors[index].get().top_left.y, expected);
        }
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
        let default_anchors = core::array::from_fn(|_| Cell::new(Rectangle::zero()));
        let wider_anchors = core::array::from_fn(|_| Cell::new(Rectangle::zero()));
        let _default_sections =
            composed_sections(viewport, config, &snapshot, &time, Some(&default_anchors));
        let wider_config = ScreenLayoutConfig {
            section_spacing: config.section_spacing + 5,
            ..config
        };
        let _wider_sections = composed_sections(
            viewport,
            wider_config,
            &snapshot,
            &time,
            Some(&wider_anchors),
        );

        for (index, offset) in [0, 5, 10, 10, 15].into_iter().enumerate() {
            let default = default_anchors[index].get();
            let wider = wider_anchors[index].get();
            assert_eq!(wider.top_left.y, default.top_left.y + offset);
            assert_eq!(wider.size, default.size);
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
    fn minimum_height_converges_for_layouts_near_the_scaling_limit() {
        let config = ScreenLayoutConfig {
            large_chart_height: 261,
            ..ScreenLayoutConfig::default()
        };

        let minimum_height = config.minimum_screen_height().unwrap();
        assert!(minimum_height < ScreenLayout::MAXIMUM_SUPPORTED_HEIGHT);
        assert!(ScreenLayout::fits(
            Rectangle::new(
                Point::zero(),
                Size::new(ScreenLayout::MINIMUM_WIDTH, minimum_height),
            ),
            config,
        ));
    }

    #[test]
    fn minimum_height_reports_unconvergent_configurations_as_unfit() {
        let config = ScreenLayoutConfig {
            large_chart_height: 262,
            ..ScreenLayoutConfig::default()
        };

        assert_eq!(
            config.scaled_height_units(),
            Viewport::REFERENCE_HEIGHT as u64
        );
        assert!(config.minimum_screen_height().is_none());
        assert!(!ScreenLayout::fits(
            Rectangle::new(
                Point::zero(),
                Size::new(
                    ScreenLayout::MINIMUM_WIDTH,
                    ScreenLayout::MAXIMUM_SUPPORTED_HEIGHT
                ),
            ),
            config,
        ));
    }
}
