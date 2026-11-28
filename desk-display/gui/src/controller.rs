use core::convert::Infallible;

use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
};
use framebuffer::{DoubleBuffer, PORTRAIT_HEIGHT, PORTRAIT_WIDTH};

pub struct GuiController;

impl GuiController {
    pub const fn new() -> Self {
        Self
    }

    /// Clears the full frame and commits it
    pub async fn draw<State>(
        &self,
        double_buffer: &DoubleBuffer,
        _app_state: &State,
    ) -> Result<(), Infallible> {
        let mut back_buffer = double_buffer.write_back().await;
        self.clear_frame(&mut *back_buffer)?;
        drop(back_buffer);
        double_buffer.commit().await;

        Ok(())
    }

    fn clear_frame<T>(&self, target: &mut T) -> Result<(), T::Error>
    where
        T: DrawTarget<Color = BinaryColor>,
    {
        Rectangle::new(
            Point::zero(),
            Size::new(PORTRAIT_WIDTH as u32, PORTRAIT_HEIGHT as u32),
        )
        .into_styled(PrimitiveStyle::with_fill(BinaryColor::Off))
        .draw(target)
    }
}

impl Default for GuiController {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;

    struct TestAppState {
        rss_item_count: usize,
    }

    #[test]
    fn draw_clears_full_frame_and_commits_once_without_mutating_app_state() {
        block_on(async {
            let double_buffer = DoubleBuffer::new(0);
            let gui = GuiController::new();
            let app_state = TestAppState { rss_item_count: 2 };

            let mut back_buffer = double_buffer.write_back().await;
            Rectangle::new(Point::new(5, 5), Size::new(1, 1))
                .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
                .draw(&mut *back_buffer)
                .unwrap();
            drop(back_buffer);

            gui.draw(&double_buffer, &app_state).await.unwrap();

            assert_eq!(double_buffer.version().await, 1);
            assert_eq!(app_state.rss_item_count, 2);
            let front = double_buffer.read_front().await;
            assert!(front.as_bytes().iter().all(|&byte| byte == 0xFF));
        });
    }
}
