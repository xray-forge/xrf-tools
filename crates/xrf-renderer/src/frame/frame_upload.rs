use crate::frame::frame_encoder::FrameEncoder;

/// Device, queue and frame encoder used for a frame's uploads and copies.
pub(crate) struct FrameUpload<'a> {
  pub device: &'a wgpu::Device,
  pub queue: &'a wgpu::Queue,
  pub encoder: &'a mut FrameEncoder,
}
