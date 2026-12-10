use crate::host::level::spawn::model::render_spawn_model::RenderSpawnModel;
use crate::host::level::spawn::render_spawn_lighting::RenderSpawnLighting;
use crate::report::load::render_load_failure::RenderLoadFailure;

/// A batch of spawned visuals read, and how the level lights each object standing as one of them.
#[derive(Debug, Default)]
pub struct RenderSpawnModels {
  pub models: Vec<RenderSpawnModel>,
  /// How the level lights each object standing as one of them; an object it was not estimated for has none.
  pub lighting: Vec<RenderSpawnLighting>,
  /// The visuals of the batch that could not be read, which their objects are left out for.
  pub failures: Vec<RenderLoadFailure>,
}
