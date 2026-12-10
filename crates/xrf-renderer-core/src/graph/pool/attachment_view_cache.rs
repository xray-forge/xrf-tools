use xrf_collections::HashMap;

use crate::graph::access::GraphTarget;
use crate::param::BindGroupCache;

/// Views of one mip and layer of the textures render passes draw into, kept across frames by the texture they view: a
/// view no frame asked for in longer than the cache's patience is dropped, and its hold on the texture with it.
#[derive(Default)]
pub struct AttachmentViewCache {
  views: HashMap<AttachmentViewKey, CachedView>,
  frame: u64,
}

/// What an attachment's view is of.
#[derive(PartialEq, Eq, Hash)]
struct AttachmentViewKey {
  texture: wgpu::Texture,
  mip_level: u32,
  array_layer: u32,
}

/// A view kept, and the last frame that asked for it.
struct CachedView {
  view: wgpu::TextureView,
  last_frame: u64,
}

impl AttachmentViewCache {
  /// Frames an unused view is kept for before it is dropped: as long as the bind groups made over it.
  pub const MAX_IDLE_FRAMES: u64 = BindGroupCache::MAX_IDLE_FRAMES;

  /// Starts a frame: drops the views the frames before it left unused for too long.
  pub(crate) fn begin_frame(&mut self) {
    self.frame += 1;

    let frame: u64 = self.frame;

    self
      .views
      .retain(|_, cached| frame - cached.last_frame <= Self::MAX_IDLE_FRAMES);
  }

  /// Drops the views the current frame did not ask for, and their hold on their textures.
  pub(crate) fn forget_unused(&mut self) {
    let frame: u64 = self.frame;

    self.views.retain(|_, cached| cached.last_frame == frame);
  }

  /// Drops every view, and its hold on its texture, for a renderer drawing no frames.
  pub(crate) fn clear(&mut self) {
    self.views.clear();
  }

  /// The two-dimensional view of the mip and layer of `texture` that `target`, which stands for it in the graph, names,
  /// made the first time a frame asks for it.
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
