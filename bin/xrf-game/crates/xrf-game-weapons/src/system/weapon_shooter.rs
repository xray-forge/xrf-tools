use xrf_game_archive::Archived;
use xrf_game_contract::ShotAim;

/// How a holder moves as a step reads it, what `CActor::GetWeaponAccuracy` reads of its state: its speed, where it
/// looks from and toward, which its shots fire along and whose change from the last step turns its view
/// (`fCurAVelocity`), whether it crouches, and whether it moves fast (`isActorAccelerated`: not walking slowly, and not
/// leaning).
#[derive(Clone, Copy, Debug, Default, PartialEq, Archived)]
pub struct WeaponShooter {
  /// Metres a second.
  pub speed: f32,
  /// The eye's place and forward, which its shots fire along; standing still at the origin looking along +Z, the eye's
  /// first direction (`vPrevCamDir`), by default.
  pub aim: ShotAim,
  pub is_crouched: bool,
  pub is_accelerated: bool,
}
