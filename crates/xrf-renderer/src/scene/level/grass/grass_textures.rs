use std::sync::Arc;

use xrf_collections::BTreeSet;
use xrf_renderer_contract::{RenderAssetSource, RenderLevelDetails};

use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;

/// Texture slots of a level's grass models.
pub(crate) struct GrassTextures {
  /// Slot of each model, in the models' order.
  pub models: Vec<u32>,
  /// Every slot once.
  pub slots: BTreeSet<u32>,
}

impl GrassTextures {
  /// Requests the textures of the models in `details`.
  pub(crate) fn request(
    details: &RenderLevelDetails,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
  ) -> Self {
    let mut slots: BTreeSet<u32> = BTreeSet::new();
    let models: Vec<u32> = details
      .package
      .description
      .models
      .iter()
      .map(|model| textures.request_atlas(&model.texture, TextureRole::CutOutBase, source, &mut slots))
      .collect();

    Self { models, slots }
  }
}
