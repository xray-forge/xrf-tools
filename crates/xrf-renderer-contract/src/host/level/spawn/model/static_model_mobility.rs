/// Mobility of a spawned object.
///
/// Static objects are drawn into the static scene caches, which a transform change would invalidate. Movable ones are
/// drawn every frame outside them, so [`crate::RenderSceneUpdate::UpdateTransforms`] invalidates nothing.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StaticModelMobility {
  #[default]
  Static,
  Movable,
  /// View model: the player's hands and what they hold, as X-Ray draws its hud models (`r_dsgraph_render_hud`).
  ///
  /// Its transform is in eye space, with `-z` ahead, and it is drawn through the first-person lens in front of
  /// everything else. It moves like a movable object, but casts no shadow, is never culled or traced, and touches no
  /// scene cache.
  FirstPerson,
}

impl StaticModelMobility {
  /// Returns whether the object takes transform updates and keeps the last frame's transform, from which its motion is
  /// measured.
  pub fn is_moving(self) -> bool {
    self != Self::Static
  }
}
