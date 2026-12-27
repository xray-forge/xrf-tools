use xrf_game_contract::ShotAim;
use xrf_game_serialization::StateSerialize;

/// Movement and aim of a holder in a step, as X-Ray's `CActor::GetWeaponAccuracy` reads them.
///
/// The change of the aim since the last step is the turning of the view (`fCurAVelocity`). A holder moves fast
/// (`isActorAccelerated`) while it neither walks slowly nor leans.
#[derive(Clone, Copy, Debug, Default, PartialEq, StateSerialize)]
pub struct WeaponShooter {
  /// Speed, in metres a second.
  pub speed: f32,
  /// Position and direction of the eye, along which the shots go. The default is the origin looking along `+z`
  /// (`vPrevCamDir`).
  pub aim: ShotAim,
  pub is_crouched: bool,
  pub is_accelerated: bool,
}
