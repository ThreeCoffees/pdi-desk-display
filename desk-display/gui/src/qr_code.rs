use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
};
use qrcodegen_no_heap::{QrCode, QrCodeEcc, Version};

const MODULE_PIXELS: u32 = 4;
const QUIET_ZONE_MODULES: u32 = 4;
const MAX_VERSION: Version = Version::new(12);
const BUFFER_SIZE: usize = MAX_VERSION.buffer_len();

#[derive(Clone, Copy)]
pub(crate) struct QrCodeLayout {
    pub(crate) left: i32,
    pub(crate) bottom: i32,
}

pub(crate) fn draw_qr_code<T>(
    target: &mut T,
    text: &str,
    area: Rectangle,
) -> Result<Option<QrCodeLayout>, T::Error>
where
    T: DrawTarget<Color = BinaryColor>,
{
    if text.is_empty() {
        return Ok(None);
    }

    let mut temp_buffer = [0; BUFFER_SIZE];
    let mut output_buffer = [0; BUFFER_SIZE];
    let Ok(qr) = QrCode::encode_text(
        text,
        &mut temp_buffer,
        &mut output_buffer,
        QrCodeEcc::Low,
        Version::MIN,
        MAX_VERSION,
        None,
        true,
    ) else {
        return Ok(None);
    };

    let qr_size = qr.size() as usize;
    let quiet_zone_pixels = QUIET_ZONE_MODULES * MODULE_PIXELS;
    let symbol_size = qr_size as u32 * MODULE_PIXELS;
    let footprint = symbol_size + 2 * quiet_zone_pixels;
    let area_width = area.size.width;
    let area_height = area.size.height;
    if footprint > area_width || footprint > area_height {
        return Ok(None);
    }

    let horizontal_offset = i32::try_from(area_width - footprint).unwrap_or(i32::MAX);
    let qr_left = area.top_left.x + horizontal_offset;
    let qr_top = area.top_left.y;
    let qr_bottom = qr_top + footprint as i32;
    let module_size = MODULE_PIXELS as i32;
    let quiet_zone = quiet_zone_pixels as i32;
    let symbol_origin = Point::new(qr_left + quiet_zone, qr_top + quiet_zone);
    Rectangle::new(Point::new(qr_left, qr_top), Size::new(footprint, footprint))
        .into_styled(PrimitiveStyle::with_fill(BinaryColor::Off))
        .draw(target)?;

    let module_style = PrimitiveStyle::with_fill(BinaryColor::On);

    for y in 0..qr_size {
        for x in 0..qr_size {
            if qr.get_module(x as i32, y as i32) {
                Rectangle::new(
                    Point::new(
                        symbol_origin.x + x as i32 * module_size,
                        symbol_origin.y + y as i32 * module_size,
                    ),
                    Size::new(MODULE_PIXELS, MODULE_PIXELS),
                )
                .into_styled(module_style)
                .draw(target)?;
            }
        }
    }

    Ok(Some(QrCodeLayout {
        left: qr_left,
        bottom: qr_bottom,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clears_the_quiet_zone_before_drawing_qr_modules() {
        let mut framebuffer = framebuffer::FrameBuffer::new(0x00);
        let area = Rectangle::new(Point::new(12, 12), Size::new(446, 166));

        let layout = draw_qr_code(&mut framebuffer, "https://example.com/articles/rss", area)
            .unwrap()
            .unwrap();
        let quiet_zone = (QUIET_ZONE_MODULES * MODULE_PIXELS) as i32;
        let symbol_left = layout.left + quiet_zone;
        let symbol_top = area.top_left.y + quiet_zone;

        for (x, y) in [
            (layout.left + 1, area.top_left.y + 1),
            (symbol_left - 1, symbol_top),
            (symbol_left, symbol_top - 1),
            (layout.left + quiet_zone * 2, layout.bottom - 1),
        ] {
            assert_eq!(
                portrait_pixel(&framebuffer, x as usize, y as usize),
                BinaryColor::Off
            );
        }
        assert_eq!(
            portrait_pixel(
                &framebuffer,
                (layout.left - 1) as usize,
                area.top_left.y as usize
            ),
            BinaryColor::On
        );
    }

    #[test]
    fn skips_empty_or_unfittable_qr_codes() {
        let mut framebuffer = framebuffer::FrameBuffer::new(0xFF);
        let original = framebuffer.as_bytes().to_vec();
        let area = Rectangle::new(Point::zero(), Size::new(10, 10));

        assert!(draw_qr_code(&mut framebuffer, "", area).unwrap().is_none());
        assert!(
            draw_qr_code(&mut framebuffer, "https://example.com", area)
                .unwrap()
                .is_none()
        );
        assert_eq!(framebuffer.as_bytes(), original);
    }

    fn portrait_pixel(framebuffer: &framebuffer::FrameBuffer, x: usize, y: usize) -> BinaryColor {
        framebuffer
            .get_pixel(y, framebuffer::HEIGHT - 1 - x)
            .unwrap()
    }
}
