/// Whether a spawned object is static or movable. Static objects go into every static scene cache, which a transform
/// change would invalidate; movable ones stay out of the caches and draw every frame, so
/// [`crate::RenderSceneUpdate::UpdateTransforms`] invalidates nothing.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StaticModelMobility {
  #[default]
  Static,
  Movable,
}
