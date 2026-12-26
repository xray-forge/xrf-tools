use crate::host::level::spawn::render_spawn_group::RenderSpawnGroup;

/// Spawned object of a level that the viewer draws.
#[derive(Clone, Copy, Debug)]
pub struct RenderSpawnObject {
  /// Index among the level's spawned objects, which a pick returns.
  pub index: u32,
  /// Visibility group of the object.
  pub group: RenderSpawnGroup,
  /// Index of its visual in [`crate::RenderLevelSpawn::visuals`].
  pub visual: u32,
  /// `XFORM` of the object in renderer space, as sixteen floats column by column.
  pub transform: [f32; 16],
}
