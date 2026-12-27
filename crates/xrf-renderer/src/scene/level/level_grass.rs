use std::sync::Arc;

use xrf_collections::BTreeSet;
use xrf_renderer_contract::{RenderAssetSource, RenderLevelDetails};
use xrf_streaming::LoadWorkers;

use crate::feature::scene::grass::level::grass_level::GrassLevel;
use crate::feature::scene::grass::level::grass_textures::GrassTextures;
use crate::scene::level::load::level_part_staging::LevelPartStaging;
use crate::scene::texture::texture_cache::TextureCache;

/// Grass slots and models of a level (`CDetailManager`), which each view plants around its own camera (`GrassView`).
#[derive(Default)]
pub(crate) struct LevelGrass {
  level: Option<GrassLevel>,
  /// Posted grass being built, and the texture slots it will sample.
  staging: LevelPartStaging<GrassLevel>,
  staged_slots: BTreeSet<u32>,
}

impl LevelGrass {
  /// Returns the built grass, or `None` before it is built or on a level without grass.
  pub(crate) fn get_level(&self) -> Option<&GrassLevel> {
    self.level.as_ref()
  }

  /// Returns whether posted grass is still being built.
  pub(crate) fn is_staged(&self) -> bool {
    self.staging.is_staged()
  }

  /// Returns the texture slots the grass models sample, those of posted grass included, none before it is posted.
  pub(crate) fn list_texture_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self
      .level
      .iter()
      .flat_map(|level| &level.texture_slots)
      .chain(&self.staged_slots)
      .copied()
  }

  /// Requests the textures of posted grass and builds it on `workers` in place of the level's; `None` leaves the level
  /// without grass.
  pub(crate) fn replace(
    &mut self,
    device: &wgpu::Device,
    workers: &LoadWorkers,
    details: Option<RenderLevelDetails>,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
  ) {
    let Some(details) = details else {
      self.level = None;
      self.staging.cancel();
      self.staged_slots.clear();

      return;
    };
    let (device, textures): (wgpu::Device, GrassTextures) =
      (device.clone(), GrassTextures::request(&details, textures, source));

    self.staged_slots.clone_from(&textures.slots);
    self
      .staging
      .stage(workers, "grass", move || GrassLevel::new(&device, &details, textures));
  }

  /// Takes the posted grass once it is built.
  pub(crate) fn take_staged(&mut self) {
    let Some(level) = self.staging.take() else {
      return;
    };

    log::info!(
      "Native viewport grass {} models over {}x{} slots",
      level.model_count,
      level.grid[0],
      level.grid[1]
    );
    self.level = Some(level);
    self.staged_slots.clear();
  }
}
