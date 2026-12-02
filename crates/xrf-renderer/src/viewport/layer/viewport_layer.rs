use std::collections::{BTreeMap, HashMap};

use crate::contract::layer::render_layer::RenderLayer;
use crate::contract::layer::render_layer_texture::RenderLayerTexture;
use crate::contract::layer::render_layer_texture_id::RenderLayerTextureId;
use crate::contract::layer::render_layer_textures::RenderLayerTextures;
use crate::viewport::layer::layer_gpu::LayerGpu;
use crate::viewport::layer::layer_image::LayerImage;
use crate::viewport::layer::layer_region::LayerRegion;

/// Viewport layer drawn over its window. The CPU side holds what the host sent, the latest layer and texture pixels;
/// the GPU side syncs on draw (`LayerPass::prepare`) and is rebuilt from the CPU side after GPU loss.
#[derive(Default)]
pub(crate) struct ViewportLayer {
  /// Latest layer sent.
  pub layer: RenderLayer,
  pub images: HashMap<RenderLayerTextureId, LayerImage>,
  /// Whether `layer` changed since upload.
  pub is_layer_changed: bool,
  /// Textures changed since upload, with the changed region; freed textures have no image.
  pub changed: BTreeMap<RenderLayerTextureId, LayerRegion>,
  pub gpu: LayerGpu,
}

impl ViewportLayer {
  /// Replaces the layer drawn from the next frame.
  pub(crate) fn set(&mut self, layer: RenderLayer) {
    self.layer = layer;
    self.is_layer_changed = true;
  }

  /// Applies texture changes after earlier ones: pixel writes, then frees. Changes that do not fit their texture are
  /// skipped and logged.
  pub(crate) fn change_textures(&mut self, textures: RenderLayerTextures) {
    for set in textures.set {
      let id: RenderLayerTextureId = set.id;

      if let Err(reason) = self.set_pixels(set) {
        log::warn!("Layer texture {} not set: {reason}", id.0);
      }
    }

    for id in textures.free {
      self.images.remove(&id);
      self.changed.insert(id, LayerRegion::default());
    }
  }

  /// Drops the GPU side with the GPU, for the next GPU to rebuild from the CPU side.
  pub(crate) fn release_gpu(&mut self) {
    self.gpu = LayerGpu::default();
    self.is_layer_changed = true;
    self.changed = self
      .images
      .iter()
      .map(|(id, image)| (*id, LayerRegion::new(0, 0, image.width, image.height)))
      .collect();
  }

  /// Returns whether the host sent a layer with at least one mesh, uploaded or not.
  pub(crate) fn is_sent(&self) -> bool {
    !self.layer.meshes.is_empty()
  }

  /// Returns whether there is anything to draw.
  pub(crate) fn is_drawn(&self) -> bool {
    !self.gpu.draws.is_empty()
  }

  /// Sets `set`'s pixels: a whole new image, or a region of an existing one.
  fn set_pixels(&mut self, set: RenderLayerTexture) -> Result<(), String> {
    let expected: usize = set.width as usize * set.height as usize * 4;

    if set.width == 0 || set.height == 0 || set.pixels.len() != expected {
      return Err(format!(
        "{} bytes sent for {}x{} pixels",
        set.pixels.len(),
        set.width,
        set.height
      ));
    }

    let Some([x, y]) = set.origin else {
      self.images.insert(
        set.id,
        LayerImage {
          width: set.width,
          height: set.height,
          pixels: set.pixels,
          is_nearest: set.is_nearest,
        },
      );
      self.mark(set.id, LayerRegion::new(0, 0, set.width, set.height));

      return Ok(());
    };
    let image: &mut LayerImage = self
      .images
      .get_mut(&set.id)
      .ok_or_else(|| String::from("a region is set before its texture is made"))?;

    if u64::from(x) + u64::from(set.width) > u64::from(image.width)
      || u64::from(y) + u64::from(set.height) > u64::from(image.height)
    {
      return Err(format!(
        "{}x{} pixels at {x},{y} pass the edge of its {}x{}",
        set.width, set.height, image.width, image.height
      ));
    }

    let row: usize = set.width as usize * 4;
    let stride: usize = image.width as usize * 4;

    for (index, source) in set.pixels.chunks_exact(row).enumerate() {
      let start: usize = (y as usize + index) * stride + x as usize * 4;

      image.pixels[start..start + row].copy_from_slice(source);
    }

    self.mark(set.id, LayerRegion::new(x, y, set.width, set.height));

    Ok(())
  }

  fn mark(&mut self, id: RenderLayerTextureId, region: LayerRegion) {
    self
      .changed
      .entry(id)
      .and_modify(|changed| *changed = changed.union(region))
      .or_insert(region);
  }
}
