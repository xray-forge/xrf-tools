use xrf_math::glam::UVec4;

use crate::feature::scene::statics::cull::cascade_cull_uniform::{CASCADE_CULL_CUTS, CascadeCullUniform};
use crate::frame::frame_encoder::FrameEncoder;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;
use crate::scene::static_scene::geometry::growable_buffer::GrowableBuffer;

/// The sun cascades' cuts a frame culls, culled together in one dispatch a phase: every cut's visible list and draw
/// arguments a range of one buffer each, and what the cull is told of each cut.
pub(crate) struct CascadeCulls {
  /// Every cut's visible list, `region` bytes apart.
  lists: GrowableBuffer,
  region: u64,
  /// Every cut's draw arguments, `args_stride` bytes apart.
  args: wgpu::Buffer,
  args_stride: u64,
  /// What a cut's range of a buffer starts at a multiple of.
  alignment: u64,
  uniform: CascadeCullUniform,
}

impl CascadeCulls {
  pub(crate) fn new(device: &wgpu::Device) -> Self {
    let alignment: u64 = u64::from(device.limits().min_storage_buffer_offset_alignment);
    let args_stride: u64 = StaticCullScratch::ARGS_SIZE.next_multiple_of(alignment);

    Self {
      lists: GrowableBuffer::new(device, "sun shadow lists", wgpu::BufferUsages::STORAGE),
      region: 0,
      args: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sun shadow draw arguments"),
        size: args_stride * CASCADE_CULL_CUTS as u64,
        usage: wgpu::BufferUsages::STORAGE
          | wgpu::BufferUsages::INDIRECT
          | wgpu::BufferUsages::COPY_DST
          | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
      }),
      args_stride,
      alignment,
      uniform: bytemuck::Zeroable::zeroed(),
    }
  }

  /// Forgets the last frame's cuts, this frame's each taking a copy of the scene's visible list (`list_bytes`).
  pub(crate) fn begin(&mut self, list_bytes: u64) {
    self.region = list_bytes.next_multiple_of(self.alignment);
    self.uniform.count = UVec4::ZERO;
  }

  /// Adds a cut culled by `camera`'s frustum, its draw arguments started from those every cull starts with
  /// (`scratch`); answers its slot.
  pub(crate) fn add(&mut self, encoder: &mut FrameEncoder, scratch: &StaticCullScratch, camera: &CameraUniform) -> u32 {
    let slot: u32 = self.uniform.count.x;
    let index: usize = slot as usize;

    assert!(
      index < CASCADE_CULL_CUTS,
      "a frame culls at most {CASCADE_CULL_CUTS} cascade cuts"
    );

    self.uniform.planes[index * 6..index * 6 + 6].copy_from_slice(&camera.planes);
    self.uniform.cuts[index] = UVec4::new(
      (self.get_list_offset(slot) / StaticCullScratch::ENTRY_BYTES) as u32,
      (self.get_args_offset(slot) / 4) as u32,
      0,
      0,
    );
    self.uniform.count.x += 1;
    scratch.reset_args_at(encoder, &self.args, self.get_args_offset(slot));

    slot
  }

  /// Marks a cut as keeping only the trees whose shadows can fall in the camera's view.
  pub(crate) fn set_received(&mut self, slot: u32, is_received: bool) {
    self.uniform.cuts[slot as usize].z = u32::from(is_received);
  }

  /// Makes the lists hold every cut added this frame.
  pub(crate) fn reserve(&mut self, device: &wgpu::Device, encoder: &mut FrameEncoder) {
    self.lists.reserve(device, encoder, self.get_lists_size());
  }

  pub(crate) fn get_count(&self) -> u32 {
    self.uniform.count.x
  }

  pub(crate) fn get_uniform(&self) -> &CascadeCullUniform {
    &self.uniform
  }

  pub(crate) fn get_lists(&self) -> &wgpu::Buffer {
    self.lists.get_buffer()
  }

  /// Bytes of the lists this frame's cuts take.
  pub(crate) fn get_lists_size(&self) -> u64 {
    self.region * u64::from(self.get_count())
  }

  pub(crate) fn get_args(&self) -> &wgpu::Buffer {
    &self.args
  }

  /// Where a cut's visible list starts in the lists, and its bytes.
  pub(crate) fn get_list_range(&self, slot: u32) -> (u64, u64) {
    (self.get_list_offset(slot), self.region)
  }

  pub(crate) fn get_list_offset(&self, slot: u32) -> u64 {
    u64::from(slot) * self.region
  }

  pub(crate) fn get_args_offset(&self, slot: u32) -> u64 {
    u64::from(slot) * self.args_stride
  }
}
