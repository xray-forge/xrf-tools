/// Whether a spawned object is static, movable or first person. Static objects go into every static scene cache, which
/// a transform change would invalidate; movable ones stay out of the caches and draw every frame, so
/// [`crate::RenderSceneUpdate::UpdateTransforms`] invalidates nothing.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StaticModelMobility {
  #[default]
  Static,
  Movable,
  /// A view model, the player's hands and what they hold: its transform is from the eye's own space (the view's, `-z`
  /// ahead) rather than the world's, and it draws through the camera's first-person lens in front of everything else,
  /// as X-Ray draws its hud models (`r_dsgraph_render_hud`). It moves as a movable object does, but casts no shadow,
  /// is never culled or traced, and touches no scene cache.
  FirstPerson,
}

impl StaticModelMobility {
  /// Whether it may move after it stands, taking transform updates and keeping the transform it stood at the frame
  /// before, which its motion is measured from.
  pub fn is_moving(self) -> bool {
    self != Self::Static
  }
}
