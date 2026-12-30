use xrf_game_attributes::AttributeId;
use xrf_game_contract::DamageTypeId;
use xrf_game_objects::ObjectId;

/// Effect of one hit before it is applied, as X-Ray's `ConditionHit` weighs it: the health (`m_fHealthLost`), stamina
/// (`m_fDeltaPower`), attribute it adds to (`m_fDeltaRadiation`), wound and wear of the worn armour.
///
/// The wound size is the one before the random draw, 0 for a damage type that opens none.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CreatureHarm {
  pub damage_type: DamageTypeId,
  pub lost: f32,
  pub power_lost: f32,
  /// Attribute that the hit adds to, and the amount.
  pub filled: Option<(AttributeId, f32)>,
  pub wound: f32,
  pub wear: Vec<(ObjectId, f32)>,
}
