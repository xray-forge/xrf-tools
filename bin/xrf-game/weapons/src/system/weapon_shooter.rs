use xrf_math::glam::Vec3;

/// How the player moves as a step reads it, what `CActor::GetWeaponAccuracy` reads of its state: its speed, where it
/// looks, whose change from the last step turns its view (`fCurAVelocity`), whether it crouches, and whether it moves
/// fast (`isActorAccelerated`: not walking slowly, and not leaning).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponShooter {
  /// Metres a second.
  pub speed: f32,
  /// The eye's forward, of unit length.
  pub view: Vec3,
  pub is_crouched: bool,
  pub is_accelerated: bool,
}

impl Default for WeaponShooter {
  /// Standing still and looking along +Z, the eye's first direction (`vPrevCamDir`).
  fn default() -> Self {
    Self {
      speed: 0.0,
      view: Vec3::Z,
      is_crouched: false,
      is_accelerated: false,
    }
  }
}
