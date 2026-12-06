/// One of the sounds a weapon sound line may play, as `HUD_SOUND_ITEM::LoadSound` reads a line: `path[, volume[,
/// delay]]`. The delay is not kept: no line a firearm plays gives one in the shipped trees but a single empty click.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponSoundVariant {
  /// Sound relative to `sounds\`, no extension.
  pub reference: String,
  /// Volume against the sound's own, 1 where the line gives none.
  pub volume: f32,
}
