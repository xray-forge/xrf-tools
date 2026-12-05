/// A landing fast enough to hurt the actor, as `CPHMovementControl::UpdateCollisionDamage` measures it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementCrash {
  /// The hit's power, the share of the way from the least crash speed to the most (`gcontact_HealthLost`).
  pub power: f32,
  /// Speed in m/s the contact counted at, by its material's factors.
  pub speed: f32,
  /// Whether the material it crashed on burns, making the hit radiation, not a strike (`DefineCollisionHitType`).
  pub is_injurious: bool,
}
