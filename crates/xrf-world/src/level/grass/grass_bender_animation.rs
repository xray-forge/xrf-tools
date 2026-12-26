/// Animation of a grass bender's strength, `GrassBenders_Anim`, played by
/// `IGame_Persistent::GrassBendersUpdateAnimations`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum GrassBenderAnimation {
  /// Eases to the target strength and holds it, for a creature (`BENDER_ANIM_DEFAULT`).
  #[default]
  Ease,
  /// Grows to its radius and target strength, then fades out and frees its slot, for a shot (`BENDER_ANIM_EXPLOSION`).
  Explosion,
}
