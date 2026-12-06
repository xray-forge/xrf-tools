/// How a grass bender's strength moves from frame to frame, as `IGame_Persistent::GrassBendersUpdateAnimations` plays
/// it (`GrassBenders_Anim`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum GrassBenderAnimation {
  /// Eases to its target strength and holds it, as a creature's does (`BENDER_ANIM_DEFAULT`).
  #[default]
  Ease,
  /// Grows to its radius and its target strength, then fades out and frees its slot, as a shot's does
  /// (`BENDER_ANIM_EXPLOSION`).
  Explosion,
}
