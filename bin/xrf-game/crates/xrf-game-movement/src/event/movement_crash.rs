/// Landing fast enough to hurt the actor (`CPHMovementControl::UpdateCollisionDamage`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementCrash {
  /// Hit power, growing linearly from 0 at the least crash speed to 1 at the most (`gcontact_HealthLost`).
  pub power: f32,
  /// Contact speed in m/s, with the material's factors applied.
  pub speed: f32,
  /// Whether the material burns, which makes the hit radiation rather than a strike (`DefineCollisionHitType`).
  pub is_injurious: bool,
}
