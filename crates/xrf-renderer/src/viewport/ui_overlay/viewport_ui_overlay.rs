use std::collections::BTreeMap;

use xrf_collections::HashMap;

use crate::contract::ui_overlay::render_ui_overlay::RenderUiOverlay;
use crate::contract::ui_overlay::render_ui_overlay_texture::RenderUiOverlayTexture;
use crate::contract::ui_overlay::render_ui_overlay_texture_id::RenderUiOverlayTextureId;
use crate::contract::ui_overlay::render_ui_overlay_textures::RenderUiOverlayTextures;
use crate::viewport::ui_overlay::ui_overlay_gpu::UiOverlayGpu;
use crate::viewport::ui_overlay::ui_overlay_image::UiOverlayImage;
use crate::viewport::ui_overlay::ui_overlay_region::UiOverlayRegion;

/// Viewport UI overlay drawn over its window. The CPU side holds what the host sent, the latest UI overlay and texture
/// pixels; the GPU side syncs on draw (`UiOverlayPass::prepare`) and is rebuilt from the CPU side after GPU loss.
#[derive(Default)]
pub(crate) struct ViewportUiOverlay {
  /// Latest UI overlay sent.
  pub ui_overlay: RenderUiOverlay,
  pub images: HashMap<RenderUiOverlayTextureId, UiOverlayImage>,
  /// Whether `ui_overlay` changed since upload.
  pub is_ui_overlay_changed: bool,
  /// Textures changed since upload, with the changed region; freed textures have no image.
  pub changed: BTreeMap<RenderUiOverlayTextureId, UiOverlayRegion>,
  pub gpu: UiOverlayGpu,
}

impl ViewportUiOverlay {
  /// Replaces the UI overlay drawn from the next frame.
  pub(crate) fn set(&mut self, ui_overlay: RenderUiOverlay) {
    self.ui_overlay = ui_overlay;
    self.is_ui_overlay_changed = true;
  }

  /// Applies texture changes after earlier ones: pixel writes, then frees. Changes that do not fit their texture are
  /// skipped and logged.
  pub(crate) fn change_textures(&mut self, textures: RenderUiOverlayTextures) {
    for set in textures.set {
      let id: RenderUiOverlayTextureId = set.id;

      if let Err(reason) = self.set_pixels(set) {
        log::warn!("Layer texture {} not set: {reason}", id.0);
      }
    }

    for id in textures.free {
      self.images.remove(&id);
      self.changed.insert(id, UiOverlayRegion::default());
    }
  }

  /// Drops the GPU side with the GPU, for the next GPU to rebuild from the CPU side.
  pub(crate) fn release_gpu(&mut self) {
    self.gpu = UiOverlayGpu::default();
    self.is_ui_overlay_changed = true;
    self.changed = self
      .images
      .iter()
      .map(|(id, image)| (*id, UiOverlayRegion::new(0, 0, image.width, image.height)))
      .collect();
  }

  /// Returns whether the host sent a UI overlay with at least one mesh, uploaded or not.
  pub(crate) fn is_sent(&self) -> bool {
    !self.ui_overlay.meshes.is_empty()
  }

  /// Returns whether there is anything to draw.
  pub(crate) fn is_drawn(&self) -> bool {
    !self.gpu.draws.is_empty()
  }

  /// Sets `set`'s pixels: a whole new image, or a region of an existing one.
  fn set_pixels(&mut self, set: RenderUiOverlayTexture) -> Result<(), String> {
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
        UiOverlayImage {
          width: set.width,
          height: set.height,
          pixels: set.pixels,
          is_nearest: set.is_nearest,
        },
      );
      // What changed of the image before it goes with it, as that may have been larger.
      self
        .changed
        .insert(set.id, UiOverlayRegion::new(0, 0, set.width, set.height));

      return Ok(());
    };
    let image: &mut UiOverlayImage = self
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

    self.mark(set.id, UiOverlayRegion::new(x, y, set.width, set.height));

    Ok(())
  }

  fn mark(&mut self, id: RenderUiOverlayTextureId, region: UiOverlayRegion) {
    self
      .changed
      .entry(id)
      .and_modify(|changed| *changed = changed.union(region))
      .or_insert(region);
  }
}
