use std::ops::{Deref, DerefMut};

use wgpu::util::StagingBelt;

/// The frame's own command encoder, submitted before the frame graph's groups, with a staging belt for buffer writes.
///
/// The belt reuses its chunks, while a queue's `write_buffer` allocates a staging buffer on every call. A write takes
/// effect where it is recorded, so record it before the commands of this encoder that read it.
pub struct FrameEncoder {
  encoder: wgpu::CommandEncoder,
  belt: StagingBelt,
}

impl FrameEncoder {
  /// Bytes per staging chunk; a larger write is split over several, so every chunk serves any later write.
  pub const CHUNK: u64 = 1 << 20;

  /// Alignment of a write within its chunk, required by the copy.
  const ALIGNMENT: wgpu::BufferSize = wgpu::BufferSize::new(wgpu::COPY_BUFFER_ALIGNMENT).unwrap();

  pub fn new(device: &wgpu::Device, belt: StagingBelt) -> Self {
    Self {
      encoder: device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") }),
      belt,
    }
  }

  /// Creates the staging belt for frames of `device`.
  pub fn create_belt(device: &wgpu::Device) -> StagingBelt {
    StagingBelt::new(device.clone(), Self::CHUNK)
  }

  /// Writes `bytes` into `target` at `offset`; both the length and the offset must be multiples of four bytes.
  ///
  /// When the GPU is lost or out of memory the write is dropped, where the belt's own `write_buffer` would panic.
  pub fn write_buffer(&mut self, target: &wgpu::Buffer, offset: u64, bytes: &[u8]) {
    for (index, part) in bytes.chunks(Self::CHUNK as usize).enumerate() {
      let Some(size) = wgpu::BufferSize::new(part.len() as u64) else {
        return;
      };
      let chunk: wgpu::BufferSlice<'_> = self.belt.allocate(size, Self::ALIGNMENT);

      // Copying from a chunk that failed to allocate would invalidate all commands of the frame.
      if let Ok(mut mapped) = chunk.get_mapped_range_mut() {
        mapped.copy_from_slice(part);
        self.encoder.copy_buffer_to_buffer(
          chunk.buffer(),
          chunk.offset(),
          target,
          offset + index as u64 * Self::CHUNK,
          size.get(),
        );
      }
    }
  }

  /// Finishes the encoder and returns its commands, which must be submitted, and the belt, which reclaims its chunks
  /// once they are.
  pub fn finish(mut self) -> (wgpu::CommandBuffer, StagingBelt) {
    self.belt.finish_and_recall_on_submit(&self.encoder);

    (self.encoder.finish(), self.belt)
  }
}

impl Deref for FrameEncoder {
  type Target = wgpu::CommandEncoder;

  fn deref(&self) -> &wgpu::CommandEncoder {
    &self.encoder
  }
}

impl DerefMut for FrameEncoder {
  fn deref_mut(&mut self) -> &mut wgpu::CommandEncoder {
    &mut self.encoder
  }
}
