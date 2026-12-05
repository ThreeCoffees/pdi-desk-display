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
use embedded_layout::{
    layout::linear::{FixedMargin, LinearLayout},
    prelude::{Align, Chain, View, horizontal, vertical},
};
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
}

impl ScreenLayout {
    pub(crate) const MINIMUM_WIDTH: u32 = 240;
    pub(crate) const MINIMUM_HEIGHT: u32 = 500;

    pub(crate) const fn new(viewport: Viewport) -> Self {
        Self { viewport }
    }

    pub(crate) fn fits(bounds: Rectangle) -> bool {
        bounds.size.width >= Self::MINIMUM_WIDTH && bounds.size.height >= Self::MINIMUM_HEIGHT
    }

    pub(crate) fn draw<T>(&self, target: &mut T, snapshot: &WeatherSnapshot) -> Result<(), T::Error>
    where
        T: DrawTarget<Color = BinaryColor>,
    {
        let time = ForecastTime::new(snapshot.start_timestamp_unix, snapshot.utc_offset_seconds);
        composed_sections(self.viewport, snapshot, &time, None).draw(target)?;
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum SectionKind {
    Header,
    Temperature,
    PrecipitationChance,
    PrecipitationAmount,
    Wind,
    Spacer,
}

struct SectionView<'a> {
    kind: SectionKind,
    viewport: Viewport,
    snapshot: &'a WeatherSnapshot,
    time: &'a ForecastTime,
    bounds: Rectangle,
    tracked_bounds: Option<&'a Cell<Rectangle>>,
}

impl<'a> SectionView<'a> {
    fn new(
        kind: SectionKind,
        height: u32,
        viewport: Viewport,
        snapshot: &'a WeatherSnapshot,
        time: &'a ForecastTime,
        tracked_bounds: Option<&'a Cell<Rectangle>>,
    ) -> Self {
        let bounds = Rectangle::new(Point::zero(), Size::new(viewport.width(), height));
        if let Some(tracked_bounds) = tracked_bounds {
            tracked_bounds.set(bounds);
        }
        Self {
            kind,
            viewport,
            snapshot,
            time,
            bounds,
            tracked_bounds,
        }
    }

    fn point(&self, x: f32, y: f32) -> Point {
        self.point_scaled(self.viewport.scale_x(x), self.viewport.scale_y(y))
    }

    fn point_scaled(&self, x: u32, y: u32) -> Point {
        self.viewport.point_in_section(self.bounds.top_left.y, x, y)
    }

    fn chart_layout(&self, top: f32, bottom: f32) -> ChartLayout {
        let chart_left = self
            .viewport
            .scale_x(5.0)
            .saturating_add(HOUR_LABEL_MAX_CHARS * HOUR_LABEL_GLYPH_WIDTH / 2);
        let label_column_width = SCALE_LABEL_MAX_CHARS * super::axis::SCALE_LABEL_GLYPH_WIDTH;
        let chart_right = self
            .viewport
            .width()
            .saturating_sub(label_column_width + SCALE_LABEL_GAP + SCALE_LABEL_RIGHT_MARGIN);
        ChartLayout::from_corners(
            self.point_scaled(chart_left, self.viewport.scale_y(top)),
            self.point_scaled(chart_right, self.viewport.scale_y(bottom)),
        )
    }

    fn hour_axis_config(&self) -> HourAxisConfig {
        HourAxisConfig {
            line_offset: self.viewport.scale_y(1.0),
            tick_half_height: self.viewport.scale_y(3.0),
            label_offset: self.viewport.scale_y(6.0),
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
                    self.point(12.0, 12.0),
                    title_style,
                )?;
            }
            SectionKind::Temperature => {
                draw_text(target, "TEMPERATURE (C)", self.point(8.0, 0.0), text_style)?;
                draw_line_chart(
                    target,
                    &self.snapshot.temperature_celsius,
                    &self.chart_render_context(self.chart_layout(25.0, 175.0), text_style),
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
            SectionKind::PrecipitationChance => {
                draw_text(target, "PRECIPITATION", self.point(8.0, 0.0), text_style)?;
                draw_text(target, "CHANCE (%)", self.point(8.0, 25.0), text_style)?;
                draw_bar_chart(
                    target,
                    &self.snapshot.precipitation_probability_percent,
                    &self.chart_render_context(self.chart_layout(41.0, 86.0), text_style),
                    ChartConfig {
                        grid_line_count: 3,
                        ..ChartConfig::default()
                    },
                    BarChartConfig {
                        maximum: Some(100.0),
                        width_percent: 55,
                    },
                )?;
            }
            SectionKind::PrecipitationAmount => {
                draw_text(target, "AMOUNT (MM)", self.point(8.0, 0.0), text_style)?;
                draw_bar_chart(
                    target,
                    &self.snapshot.precipitation_mm,
                    &self.chart_render_context(self.chart_layout(16.0, 61.0), text_style),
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
                draw_text(
                    target,
                    "WIND SPEED (KM/H)",
                    self.point(8.0, 0.0),
                    text_style,
                )?;
                draw_line_chart(
                    target,
                    &self.snapshot.wind_speed_kmh,
                    &self.chart_render_context(self.chart_layout(26.0, 172.0), text_style),
                    ChartConfig::default(),
                    LineChartConfig {
                        zero_floor: true,
                        marker_radius: 2,
                    },
                )?;
            }
            SectionKind::Spacer => {}
        }
        Ok(())
    }
}

impl View for SectionView<'_> {
    fn translate_impl(&mut self, by: Point) {
        self.bounds.top_left.x = self.bounds.top_left.x.saturating_add(by.x);
        self.bounds.top_left.y = self.bounds.top_left.y.saturating_add(by.y);
        if let Some(tracked_bounds) = self.tracked_bounds {
            tracked_bounds.set(self.bounds);
        }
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

fn composed_sections<'a>(
    viewport: Viewport,
    snapshot: &'a WeatherSnapshot,
    time: &'a ForecastTime,
    anchors: Option<&'a [Cell<Rectangle>; 5]>,
) -> impl Drawable<Color = BinaryColor, Output = ()> + View + 'a {
    let header = SectionView::new(
        SectionKind::Header,
        viewport.scale_y(31.0),
        viewport,
        snapshot,
        time,
        anchors.map(|anchors| &anchors[0]),
    );
    let header_gap = SectionView::new(
        SectionKind::Spacer,
        viewport.scale_y(12.0),
        viewport,
        snapshot,
        time,
        None,
    );
    let temperature = SectionView::new(
        SectionKind::Temperature,
        viewport.scale_y(191.0),
        viewport,
        snapshot,
        time,
        anchors.map(|anchors| &anchors[1]),
    );
    let temperature_gap = SectionView::new(
        SectionKind::Spacer,
        viewport.scale_y(11.0),
        viewport,
        snapshot,
        time,
        None,
    );
    let precipitation_chance = SectionView::new(
        SectionKind::PrecipitationChance,
        viewport.scale_y(102.0),
        viewport,
        snapshot,
        time,
        anchors.map(|anchors| &anchors[2]),
    );
    let precipitation_gap = SectionView::new(
        SectionKind::Spacer,
        viewport.scale_y(1.0),
        viewport,
        snapshot,
        time,
        None,
    );
    let precipitation_amount = SectionView::new(
        SectionKind::PrecipitationAmount,
        viewport.scale_y(78.0),
        viewport,
        snapshot,
        time,
        anchors.map(|anchors| &anchors[3]),
    );
    let wind_gap = SectionView::new(
        SectionKind::Spacer,
        viewport.scale_y(12.0),
        viewport,
        snapshot,
        time,
        None,
    );
    let wind = SectionView::new(
        SectionKind::Wind,
        viewport.scale_y(202.0),
        viewport,
        snapshot,
        time,
        anchors.map(|anchors| &anchors[4]),
    );

    LinearLayout::vertical(
        Chain::new(header)
            .append(header_gap)
            .append(temperature)
            .append(temperature_gap)
            .append(precipitation_chance)
            .append(precipitation_gap)
            .append(precipitation_amount)
            .append(wind_gap)
            .append(wind),
    )
    .with_spacing(FixedMargin(0))
    .arrange()
    .align_to(&viewport.bounds(), horizontal::Left, vertical::Top)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_are_composed_with_expected_reference_spacing() {
        let viewport = Viewport::new(Rectangle::new(Point::zero(), Size::new(480, 800)));
        let snapshot = WeatherSnapshot::new(0, [0.0; 24], [0; 24], [0.0; 24], [0.0; 24], [0; 24]);
        let time = ForecastTime::new(0, 0);
        let anchors = core::array::from_fn(|_| Cell::new(Rectangle::zero()));
        let _sections = composed_sections(viewport, &snapshot, &time, Some(&anchors));

        let expected_y = [0, 43, 245, 348, 438];
        for (index, expected) in expected_y.into_iter().enumerate() {
            assert_eq!(anchors[index].get().top_left.y, expected);
        }
    }

    #[test]
    fn minimum_size_is_an_explicit_layout_constraint() {
        assert!(ScreenLayout::fits(Rectangle::new(
            Point::zero(),
            Size::new(ScreenLayout::MINIMUM_WIDTH, ScreenLayout::MINIMUM_HEIGHT),
        )));
        assert!(!ScreenLayout::fits(Rectangle::new(
            Point::zero(),
            Size::new(
                ScreenLayout::MINIMUM_WIDTH - 1,
                ScreenLayout::MINIMUM_HEIGHT
            ),
        )));
        assert!(!ScreenLayout::fits(Rectangle::new(
            Point::zero(),
            Size::new(
                ScreenLayout::MINIMUM_WIDTH,
                ScreenLayout::MINIMUM_HEIGHT - 1
            ),
        )));
    }
}
