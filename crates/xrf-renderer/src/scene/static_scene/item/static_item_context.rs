use std::sync::Arc;

use xrf_renderer_contract::RenderAssetSource;

use crate::scene::texture::texture_cache::TextureCache;

/// Context for adding a sector or a model to the static scene: device, queue, encoder for its copies, texture cache and
/// asset `source`.
pub(crate) struct StaticItemContext<'a> {
  pub device: &'a wgpu::Device,
  pub queue: &'a wgpu::Queue,
  pub encoder: &'a mut wgpu::CommandEncoder,
  pub textures: &'a mut TextureCache,
  pub source: &'a Arc<dyn RenderAssetSource>,
}
