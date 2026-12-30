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
