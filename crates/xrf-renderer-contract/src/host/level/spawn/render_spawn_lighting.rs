use crate::host::level::spawn::model::static_object_hemisphere::StaticObjectHemisphere;

/// How the level lights one spawned object, as the game estimates it for a dynamic object standing still.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderSpawnLighting {
  /// The object, by its index among the level's spawned objects.
  pub object: u32,
  pub hemisphere: StaticObjectHemisphere,
}
