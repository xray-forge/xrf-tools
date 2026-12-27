//! GPU allocators: span buffers for persistent data, buffers created with their contents, the frame's encoder with its
//! reused staging, reused staging buffers for loader threads, and an upload ring for one frame's data.

mod buffer_init;
mod frame_encoder;
mod span;
mod span_allocator;
mod span_buffer;
mod span_copy;
mod span_lane;
mod span_region;
mod span_writes;
mod staging_buffer;
mod staging_pool;
mod upload_context;
mod upload_ring;
mod upload_slice;

#[cfg(test)]
mod tests;

pub use buffer_init::BufferInit;
pub use frame_encoder::FrameEncoder;
pub use span::Span;
pub use span_allocator::SpanAllocator;
pub use span_buffer::SpanBuffer;
pub use span_lane::SpanLane;
pub use span_writes::SpanWrites;
pub use staging_buffer::StagingBuffer;
pub use upload_context::UploadContext;
pub use upload_ring::UploadRing;
pub use upload_slice::UploadSlice;
