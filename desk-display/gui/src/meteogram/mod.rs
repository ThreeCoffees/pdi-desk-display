#[cfg(test)]
use embedded_graphics::{
    mono_font::{
        MonoTextStyle,
        ascii::{FONT_6X10, FONT_6X13_BOLD},
    },
    text::{Baseline, Text},
};
use embedded_graphics::{pixelcolor::BinaryColor, prelude::*, primitives::Rectangle};
#[cfg(test)]
use weather_parser::MAX_FORECAST_HOURS;
use weather_parser::WeatherSnapshot;

mod axis;
mod chart;
mod layout;
mod time;
mod viewport;

#[cfg(test)]
use axis::{
    HOUR_LABEL_GLYPH_WIDTH, HOUR_LABEL_MAX_CHARS, SCALE_LABEL_GAP, SCALE_LABEL_GLYPH_WIDTH,
    SCALE_LABEL_MAX_CHARS, SCALE_LABEL_RIGHT_MARGIN, draw_text, scale_label_x,
};
#[cfg(test)]
use chart::hour_boundary_x;
use layout::ScreenLayout;
pub use layout::ScreenLayoutConfig;
#[cfg(test)]
use time::{forecast_start_hour, format_utc_date, hour_label};
use viewport::Viewport;

/// Draws a 24-hour meteogram from a borrowed weather snapshot.
pub struct Meteogram<'a> {
    snapshot: &'a WeatherSnapshot,
    layout_config: ScreenLayoutConfig,
}

impl<'a> Meteogram<'a> {
    /// Creates a renderer for the supplied hourly forecast.
    pub const fn new(snapshot: &'a WeatherSnapshot) -> Self {
        Self {
            snapshot,
            layout_config: ScreenLayoutConfig::DEFAULT,
        }
    }

    /// Creates a renderer using the supplied screen layout configuration.
    pub const fn with_layout_config(
        snapshot: &'a WeatherSnapshot,
        layout_config: ScreenLayoutConfig,
    ) -> Self {
        Self {
            snapshot,
            layout_config,
        }
    }

    /// Returns whether this renderer's configured layout fits within `bounds`.
    pub fn fits(&self, bounds: Rectangle) -> bool {
        ScreenLayout::fits(bounds, self.layout_config)
    }

    /// Draws temperature, precipitation, wind, and forecast hours within `bounds`.
    pub fn draw_to<T>(&self, target: &mut T, bounds: Rectangle) -> Result<(), T::Error>
    where
        T: DrawTarget<Color = BinaryColor>,
    {
        if !self.fits(bounds) {
            return Ok(());
        }
        let viewport = Viewport::new(bounds);
        ScreenLayout::new(viewport, self.layout_config).draw(target, self.snapshot)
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
    fn undersized_bounds_are_not_rendered() {
        let snapshot = WeatherSnapshot::new(0, [7.0; 24], [0; 24], [0.0; 24], [0.0; 24], [0; 24]);
        let bounds = Rectangle::new(Point::zero(), Size::new(239, 800));
        let mut framebuffer = FrameBuffer::new(0xFF);

        Meteogram::new(&snapshot)
            .draw_to(&mut framebuffer, bounds)
            .unwrap();

        assert!(framebuffer.as_bytes().iter().all(|byte| *byte == 0xFF));
    }

    #[test]
    fn configured_layout_controls_fit_checks_and_rendering() {
        let snapshot = WeatherSnapshot::new(0, [7.0; 24], [0; 24], [0.0; 24], [0.0; 24], [0; 24]);
        let renderer = Meteogram::with_layout_config(
            &snapshot,
            ScreenLayoutConfig {
                large_chart_height: 220,
                ..ScreenLayoutConfig::default()
            },
        );
        let default_size_bounds = Rectangle::new(Point::zero(), Size::new(480, 500));
        let sufficient_bounds = Rectangle::new(Point::zero(), Size::new(480, 800));

        assert!(Meteogram::new(&snapshot).fits(default_size_bounds));
        assert!(!renderer.fits(default_size_bounds));
        assert!(renderer.fits(sufficient_bounds));

        let mut too_short_framebuffer = FrameBuffer::new(0xFF);
        renderer
            .draw_to(&mut too_short_framebuffer, default_size_bounds)
            .unwrap();
        assert!(
            too_short_framebuffer
                .as_bytes()
                .iter()
                .all(|byte| *byte == 0xFF)
        );

        let mut sufficient_framebuffer = FrameBuffer::new(0xFF);
        renderer
            .draw_to(&mut sufficient_framebuffer, sufficient_bounds)
            .unwrap();
        assert!(
            sufficient_framebuffer
                .as_bytes()
                .iter()
                .any(|byte| *byte != 0xFF)
        );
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
        assert_eq!(forecast_start_hour(0, 3 * 3600), 3);
        assert_eq!(hour_label(3, 0).as_str(), "3");
        assert_eq!(hour_label(3, 23).as_str(), "2");
        assert_eq!(hour_label(3, MAX_FORECAST_HOURS).as_str(), "3");
        assert_eq!(forecast_start_hour(21 * 3600, 3 * 3600), 0);
        assert_eq!(hour_label(21, 3).as_str(), "0");
        assert_eq!(forecast_start_hour(0, -3600), 23);
        assert_eq!(hour_label(23, 1).as_str(), "0");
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
        assert_eq!(first_hour_label.as_str(), "10");
        let start_hour =
            forecast_start_hour(snapshot.start_timestamp_unix, snapshot.utc_offset_seconds);
        let first_hour_label_left = hour_boundary_x(0, chart_left, chart_width)
            - first_hour_label.len() as u32 * HOUR_LABEL_GLYPH_WIDTH / 2;
        let last_hour_label = hour_label(start_hour, MAX_FORECAST_HOURS);
        let last_hour_label_left = hour_boundary_x(MAX_FORECAST_HOURS, chart_left, chart_width)
            - last_hour_label.len() as u32 * HOUR_LABEL_GLYPH_WIDTH / 2;
        assert_eq!(last_hour_label.as_str(), "10");
        for graph_bottom in [218, 332, 410, 613] {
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
                first_hour_label.as_str(),
                first_hour_label_left,
                label_top,
            );
            assert_text_at(
                &framebuffer,
                last_hour_label.as_str(),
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

        for y in [68, 106, 143, 181, 218, 463, 501, 538, 576, 613] {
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
