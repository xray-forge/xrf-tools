/// Whether a spawned object is static or movable: a static one is drawn into every cache the static scene keeps (the
/// sun's static layers, the scene's trace, the surroundings, the overhead maps, the lamps' faces), which a transform
/// update would stale; a movable one is left out of them and drawn every frame where it stands, so a transform update
/// ([`crate::RenderSceneUpdate::UpdateTransforms`]) changes nothing a cache holds.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StaticModelMobility {
  #[default]
  Static,
  Movable,
}
