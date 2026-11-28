#![no_std]
#![forbid(unsafe_code)]

pub mod buffer;
pub mod double_buffer;

pub use buffer::{
    BYTES_PER_ROW, FRAME_BYTES, FrameBuffer, HEIGHT, PORTRAIT_HEIGHT, PORTRAIT_WIDTH, WIDTH,
};

pub use double_buffer::DoubleBuffer;
