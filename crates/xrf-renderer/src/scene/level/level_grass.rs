use std::sync::Arc;

use xrf_renderer_contract::{RenderAssetSource, RenderLevelDetails};

use crate::feature::scene::grass::level::grass_level::GrassLevel;
use crate::scene::texture::texture_cache::TextureCache;

/// Grass slots and models of a level (`CDetailManager`), which each view plants around its own camera (`GrassView`).
#[derive(Default)]
pub(crate) struct LevelGrass {
  level: Option<GrassLevel>,
}

impl LevelGrass {
  /// Returns the posted grass, or `None` before it is posted or on a level without grass.
  pub(crate) fn get_level(&self) -> Option<&GrassLevel> {
    self.level.as_ref()
  }

  /// Returns the texture slots the grass models sample, none before the grass is posted.
  pub(crate) fn list_texture_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self.level.iter().flat_map(|level| level.texture_slots.iter().copied())
  }

  /// Replaces the level's grass and requests its textures; `None` leaves the level without grass.
  pub(crate) fn replace(
    &mut self,
    device: &wgpu::Device,
    details: Option<RenderLevelDetails>,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
  ) {
    self.level = details.map(|details| GrassLevel::new(device, &details, textures, source));

    if let Some(level) = &self.level {
      log::info!(
        "Native viewport grass {} models over {}x{} slots",
        level.model_count,
        level.grid[0],
        level.grid[1]
      );
    }
  }
}
