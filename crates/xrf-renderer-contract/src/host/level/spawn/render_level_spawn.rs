use crate::host::level::spawn::render_spawn_object::RenderSpawnObject;

/// Spawned objects of a level that the viewer draws, and the names of their visuals, each listed once.
#[derive(Clone, Debug, Default)]
pub struct RenderLevelSpawn {
  pub visuals: Vec<String>,
  pub objects: Vec<RenderSpawnObject>,
  /// Level of detail of every model in its collapse chain: 0 is the finest, 1 the coarsest.
  pub detail: f32,
}
