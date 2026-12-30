use serde::Serialize;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_health::HitItemModifier;

use crate::read::inspect::game_inspect_modifier::GameInspectModifier;

/// Worn item whose modifier took part in a stage of a hit.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameHitItemReading {
  /// Id of the item, as `inspect` and `find` take it.
  pub(crate) item_id: u64,
  pub(crate) item_entity: String,
  /// Modifier at the strength it had for the hit.
  #[serde(flatten)]
  pub(crate) modifier: GameInspectModifier,
}

impl GameHitItemReading {
  /// Creates the reading of `item`; `None` for an attribute of another registry.
  pub(crate) fn of(item: &HitItemModifier, registry: &AttributeRegistry) -> Option<Self> {
    Some(Self {
      item_id: item.item.get_raw(),
      item_entity: item.entity.to_string(),
      modifier: GameInspectModifier::of(&item.modifier, registry)?,
    })
  }

  /// Describes the item and its modifier, as `af_glass 12 protection_burn +0.05`.
  pub(crate) fn describe(&self) -> String {
    format!("{} {} {}", self.item_entity, self.item_id, self.modifier.describe())
  }
}
