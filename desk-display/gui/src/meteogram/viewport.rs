use core::convert::TryFrom;

use embedded_graphics::{prelude::*, primitives::Rectangle};

#[derive(Clone, Copy)]
pub(crate) struct Viewport {
    origin: Point,
    width: u32,
    height: u32,
}

impl Viewport {
    const REFERENCE_WIDTH: f32 = 480.0;
    pub(crate) const REFERENCE_HEIGHT: f32 = 800.0;

    pub(crate) const fn new(bounds: Rectangle) -> Self {
        Self {
            origin: bounds.top_left,
            width: bounds.size.width,
            height: bounds.size.height,
        }
    }

    pub(crate) const fn width(&self) -> u32 {
        self.width
    }

    pub(crate) fn bounds(&self) -> Rectangle {
        Rectangle::new(self.origin, Size::new(self.width, self.height))
    }

    pub(crate) fn scale_x(&self, value: f32) -> u32 {
        round_to_u32(value * self.width as f32 / Self::REFERENCE_WIDTH)
    }

    pub(crate) fn scale_y(&self, value: f32) -> u32 {
        round_to_u32(value * self.height as f32 / Self::REFERENCE_HEIGHT)
    }

    pub(crate) fn point(&self, x: u32, y: u32) -> Point {
        Point::new(
            self.origin
                .x
                .saturating_add(i32::try_from(x).unwrap_or(i32::MAX)),
            self.origin
                .y
                .saturating_add(i32::try_from(y).unwrap_or(i32::MAX)),
        )
    }

    pub(crate) fn point_in_section(&self, section_top: i32, x: u32, y: u32) -> Point {
        let point = self.point(x, y);
        Point::new(
            point.x,
            section_top.saturating_add(i32::try_from(y).unwrap_or(i32::MAX)),
        )
    }

    pub(crate) fn screen_x(&self, x: u32) -> i32 {
        self.origin
            .x
            .saturating_add(i32::try_from(x).unwrap_or(i32::MAX))
    }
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

    #[test]
    fn scales_and_translates_from_non_zero_origins() {
        let viewport = Viewport::new(Rectangle::new(Point::new(20, 30), Size::new(240, 400)));

        assert_eq!(viewport.scale_x(240.0), 120);
        assert_eq!(viewport.scale_y(400.0), 200);
        assert_eq!(viewport.point(120, 200), Point::new(140, 230));
    }

    #[test]
    fn scales_reference_coordinates_for_different_target_sizes() {
        let viewport = Viewport::new(Rectangle::new(Point::zero(), Size::new(960, 1200)));

        assert_eq!(viewport.scale_x(120.0), 240);
        assert_eq!(viewport.scale_y(400.0), 600);
        assert_eq!(viewport.point(240, 600), Point::new(240, 600));
    }
}
