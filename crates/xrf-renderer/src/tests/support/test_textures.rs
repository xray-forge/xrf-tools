use crate::context::gpu_context::GpuContext;
use crate::scene::texture::texture_cache::TextureCache;

/// Takes the textures the loaders staged and submits their copies, as a frame does.
pub(crate) fn update_textures(textures: &mut TextureCache, context: &GpuContext) {
  let mut encoder: wgpu::CommandEncoder = context.device.create_command_encoder(&Default::default());

  textures.update(&context.device, &mut encoder);
  context.queue.submit([encoder.finish()]);
}
