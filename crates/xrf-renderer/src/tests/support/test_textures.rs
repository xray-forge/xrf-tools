use crate::context::gpu_context::GpuContext;
use crate::scene::texture::texture_cache::TextureCache;

/// Takes the textures the loaders staged, submits their copies and binds them, as a frame that draws does.
pub(crate) fn update_textures(textures: &mut TextureCache, context: &GpuContext) {
  let mut encoder: wgpu::CommandEncoder = context.device.create_command_encoder(&Default::default());

  textures.take_loads(&mut encoder);
  textures.rebind(&context.device, true);
  context.queue.submit([encoder.finish()]);
}
