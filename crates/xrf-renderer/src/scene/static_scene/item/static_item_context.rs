use std::sync::Arc;

use xrf_renderer_contract::RenderAssetSource;
use xrf_renderer_core::FrameEncoder;

use crate::scene::texture::texture_cache::TextureCache;

/// Context for adding a sector or a model to the static scene: device, encoder for its writes and copies, texture cache
/// and asset `source`.
pub(crate) struct StaticItemContext<'a> {
  pub device: &'a wgpu::Device,
  pub encoder: &'a mut FrameEncoder,
  pub textures: &'a mut TextureCache,
  pub source: &'a Arc<dyn RenderAssetSource>,
}
