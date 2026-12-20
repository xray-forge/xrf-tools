use crate::host::level::spawn::model::render_spawn_model::RenderSpawnModel;
use crate::report::load::render_load_failure::RenderLoadFailure;

/// A batch of spawned visuals read, and those of the batch that could not be.
#[derive(Debug, Default)]
pub struct RenderSpawnModels {
  pub models: Vec<RenderSpawnModel>,
  /// The visuals of the batch that could not be read, which their objects are left out for.
  pub failures: Vec<RenderLoadFailure>,
}
