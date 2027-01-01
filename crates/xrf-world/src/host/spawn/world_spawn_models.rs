use xrf_renderer_contract::RenderLoadFailure;

use crate::host::spawn::world_spawn_model::WorldSpawnModel;

/// Result of reading a batch of spawned visuals.
#[derive(Debug, Default)]
pub struct WorldSpawnModels {
  pub models: Vec<WorldSpawnModel>,
  /// Visuals of the batch that could not be read. One that `models` has too is drawn as a placeholder, and the objects
  /// of the others are left out.
  pub failures: Vec<RenderLoadFailure>,
}
