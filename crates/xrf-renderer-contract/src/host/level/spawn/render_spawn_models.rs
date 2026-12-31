use crate::host::level::spawn::model::render_spawn_model::RenderSpawnModel;
use crate::report::load::render_load_failure::RenderLoadFailure;

/// Result of reading a batch of spawned visuals.
#[derive(Debug, Default)]
pub struct RenderSpawnModels {
  pub models: Vec<RenderSpawnModel>,
  /// Visuals of the batch that could not be read. One that `models` has too is drawn as a placeholder, and the objects
  /// of the others are left out.
  pub failures: Vec<RenderLoadFailure>,
}
