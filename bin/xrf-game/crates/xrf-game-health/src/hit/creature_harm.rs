use xrf_game_attributes::AttributeId;
use xrf_game_contract::DamageTypeId;
use xrf_game_objects::ObjectId;

use crate::hit::hit_step::HitStep;

/// Effect of one hit on a creature, as X-Ray's `ConditionHit` weighs it: the health (`m_fHealthLost`), stamina
/// (`m_fDeltaPower`), attribute it adds to (`m_fDeltaRadiation`), wound and wear of the worn armour.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureHarm {
  pub damage_type: DamageTypeId,
  /// Stages that changed the power of the hit, in order.
  pub steps: Vec<HitStep>,
  /// Power left after every stage, which does the harm.
  pub power_left: f32,
  /// Health the hit takes.
  pub lost: f32,
  /// Stamina the hit takes.
  pub power_lost: f32,
  /// Attribute that the hit adds to, and the amount.
  pub filled: Option<(AttributeId, f32)>,
  /// Size of the wound before the random draw, 0 for a damage type that opens none.
  pub wound: f32,
  /// Condition that each worn armour loses, for those that lose any.
  pub wear: Vec<(ObjectId, f32)>,
}

impl CreatureHarm {
  /// Hits up to which they are counted one by one. Past it, the rounding of a health that is taken bit by bit tells
  /// nothing.
  const MAX_COUNTED_HITS: u32 = 1_000;

  /// Returns the number of hits with this harm that take all of `health`, each weighed alike: without the wear of
  /// armour, wounds and the last chance. `None` when they take none, and for the dead.
  ///
  /// The health is taken hit by hit, as in a game, since what the floats leave of it may need one hit more.
  pub fn count_hits(&self, health: f32) -> Option<u32> {
    if !(health > 0.0 && self.lost > 0.0) {
      return None;
    }

    let mut left: f32 = health;

    for hits in 1..=Self::MAX_COUNTED_HITS {
      left -= self.lost;

      if left <= 0.0 {
        return Some(hits);
      }
    }

    Some((health / self.lost).ceil() as u32)
  }
}
