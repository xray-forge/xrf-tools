use xrf_collections::HashMap;

use crate::graph::access::GraphTarget;
use crate::param::BindGroupCache;

/// Views of single mips and layers used as attachments, kept across frames by their texture.
///
/// A view unused for longer than the idle limit is dropped, releasing its texture.
#[derive(Default)]
pub struct AttachmentViewCache {
  views: HashMap<AttachmentViewKey, CachedView>,
  frame: u64,
}

/// Texture, mip and layer of an attachment view.
#[derive(PartialEq, Eq, Hash)]
struct AttachmentViewKey {
  texture: wgpu::Texture,
  mip_level: u32,
  array_layer: u32,
}

/// Kept view and the last frame that used it.
struct CachedView {
  view: wgpu::TextureView,
  last_frame: u64,
}

impl AttachmentViewCache {
  /// Frames an unused view is kept, as long as an unused bind group.
  pub const MAX_IDLE_FRAMES: u64 = BindGroupCache::MAX_IDLE_FRAMES;

  /// Starts a frame, dropping the views unused for too long.
  pub(crate) fn begin_frame(&mut self) {
    self.frame += 1;

    let frame: u64 = self.frame;

    self
      .views
      .retain(|_, cached| frame - cached.last_frame <= Self::MAX_IDLE_FRAMES);
  }

  /// Drops the views the current frame did not use, releasing their textures.
  pub(crate) fn forget_unused(&mut self) {
    let frame: u64 = self.frame;

    self.views.retain(|_, cached| cached.last_frame == frame);
  }

  /// Drops every view, releasing its texture, for a renderer that draws no frames.
  pub(crate) fn clear(&mut self) {
    self.views.clear();
  }

  /// Returns the two-dimensional view of `texture` at the mip and layer of `target`, creating it on first use.
  pub(crate) fn get_view(&mut self, texture: &wgpu::Texture, target: GraphTarget, label: &str) -> wgpu::TextureView {
    let frame: u64 = self.frame;
    let (mip_level, array_layer): (u32, u32) = (target.get_mip_level(), target.get_array_layer());
    let cached: &mut CachedView = self
      .views
      .entry(AttachmentViewKey {
        texture: texture.clone(),
        mip_level,
        array_layer,
      })
      .or_insert_with(|| CachedView {
        view: texture.create_view(&wgpu::TextureViewDescriptor {
          label: Some(label),
          dimension: Some(wgpu::TextureViewDimension::D2),
          base_mip_level: mip_level,
          mip_level_count: Some(1),
          base_array_layer: array_layer,
          array_layer_count: Some(1),
          ..Default::default()
        }),
        last_frame: frame,
      });

    cached.last_frame = frame;
    cached.view.clone()
  }

  pub fn get_view_count(&self) -> usize {
    self.views.len()
  }
}
