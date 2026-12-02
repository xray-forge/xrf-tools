use std::collections::HashMap;

use crate::contract::layer::render_layer_texture_id::RenderLayerTextureId;
use crate::viewport::layer::layer_draw::LayerDraw;
use crate::viewport::layer::layer_texture::LayerTexture;

/// GPU state of a viewport layer, rebuilt from its CPU side after GPU loss: textures, mesh buffers and mesh ranges.
#[derive(Default)]
pub(crate) struct LayerGpu {
  pub textures: HashMap<RenderLayerTextureId, LayerTexture>,
  pub vertices: Option<wgpu::Buffer>,
  pub indices: Option<wgpu::Buffer>,
  /// Uploaded meshes in order.
  pub draws: Vec<LayerDraw>,
}
