#![no_std]
#![forbid(unsafe_code)]

use core::convert::Infallible;
use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::BinaryColor,
    prelude::*,
    text::{Baseline, Text},
};
use framebuffer::{DoubleBuffer, PORTRAIT_HEIGHT, PORTRAIT_WIDTH};

/// A stateless controller that draws borrowed content to an external buffer.
pub struct GuiController;

impl GuiController {
    /// Creates a controller without taking ownership of a display or content.
    pub const fn new() -> Self {
        Self
    }

    /// Draws borrowed lines into the double buffer's back buffer.
    pub async fn draw(
        &self,
        double_buffer: &DoubleBuffer,
        lines: &[&str],
    ) -> Result<(), Infallible> {
        let mut back_buffer = double_buffer.write_back().await;
        self.draw_to(&mut *back_buffer, lines)
    }

    /// Draws borrowed lines to an external draw target using portrait coordinates.
    pub fn draw_to<T>(&self, target: &mut T, lines: &[&str]) -> Result<(), T::Error>
    where
        T: DrawTarget<Color = BinaryColor>,
    {
        let character_width = FONT_6X10.character_size.width as usize;
        let character_height = FONT_6X10.character_size.height as usize;
        let visible_lines = lines.len().min(PORTRAIT_HEIGHT / character_height);
        let text_height = visible_lines * character_height;
        let first_y = (PORTRAIT_HEIGHT - text_height) / 2;
        let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

        for (index, line) in lines.iter().take(visible_lines).enumerate() {
            let text_width = line.len().saturating_mul(character_width);
            let x = (PORTRAIT_WIDTH.saturating_sub(text_width)) / 2;
            let y = first_y + index * character_height;

            Text::with_baseline(line, Point::new(x as i32, y as i32), style, Baseline::Top)
                .draw(target)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;

    #[test]
    fn hello_world_draws_to_portrait_framebuffer_without_changing_storage_size() {
        let mut framebuffer = framebuffer::FrameBuffer::new(0xFF);
        let lines = ["Hello, world!"];

        GuiController::new()
            .draw_to(&mut framebuffer, &lines)
            .unwrap();

        assert_eq!(framebuffer.size(), Size::new(480, 800));
        assert_eq!(framebuffer.as_bytes().len(), 48_000);
        assert!(framebuffer.as_bytes().iter().any(|&byte| byte != 0xFF));
    }

    #[test]
    fn draw_gui_writes_to_back_buffer_and_releases_lock() {
        block_on(async {
            let double_buffer = DoubleBuffer::new(0xFF);
            let lines = ["Hello, world!"];

            GuiController::new()
                .draw(&double_buffer, &lines)
                .await
                .unwrap();

            let front = double_buffer.read_front().await;
            assert!(front.as_bytes().iter().all(|&byte| byte == 0xFF));
            drop(front);

            let back = double_buffer.read_back().await;
            assert!(back.as_bytes().iter().any(|&byte| byte != 0xFF));
        });
    }
}
