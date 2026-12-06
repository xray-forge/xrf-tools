use xrf_game_combat::ShotAim;
use xrf_game_objects::{StateDigest, StateHasher};

/// How a holder moves as a step reads it, what `CActor::GetWeaponAccuracy` reads of its state: its speed, where it
/// looks from and toward, which its shots fire along and whose change from the last step turns its view
/// (`fCurAVelocity`), whether it crouches, and whether it moves fast (`isActorAccelerated`: not walking slowly, and not
/// leaning).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeaponShooter {
  /// Metres a second.
  pub speed: f32,
  /// The eye's place and forward, which its shots fire along; standing still at the origin looking along +Z, the eye's
  /// first direction (`vPrevCamDir`), by default.
  pub aim: ShotAim,
  pub is_crouched: bool,
  pub is_accelerated: bool,
}

impl StateDigest for WeaponShooter {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      speed,
      aim: ShotAim { origin, direction },
      is_crouched,
      is_accelerated,
    } = self;

    speed.digest(hasher);
    origin.digest(hasher);
    direction.digest(hasher);
    is_crouched.digest(hasher);
    is_accelerated.digest(hasher);
  }
}
