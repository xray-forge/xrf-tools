use crate::knockback::push::hit_push::HitPush;

/// Rule by which the hits of one damage type move the body they strike.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KnockbackRule {
  /// Push they give the body.
  pub push: HitPush,
  /// Whether they stop the player who stands on the ground.
  pub stops_player: bool,
}

impl KnockbackRule {
  /// Rule of hits that move nobody.
  pub const NONE: Self = Self {
    push: HitPush::None,
    stops_player: false,
  };
}
