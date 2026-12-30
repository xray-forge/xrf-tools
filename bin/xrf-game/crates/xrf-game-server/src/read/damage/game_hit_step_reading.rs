use serde::Serialize;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_health::{HitItemModifier, HitStage, HitStep};

use crate::read::damage::game_hit_item_reading::GameHitItemReading;

/// Stage that changed the power of a hit.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameHitStepReading {
  /// Stage: `rank`, `visual_armor`, `hide`, `worn_armor`, `protection`, `immunity`, `damage_taken` or `script`.
  pub(crate) stage: &'static str,
  /// Id of the worn armour; null for any other stage.
  pub(crate) item_id: Option<u64>,
  /// Entity of the worn armour; null for any other stage.
  pub(crate) item_entity: Option<String>,
  /// Worn items whose modifiers took part. What timed effects add is in the power alone.
  pub(crate) items: Vec<GameHitItemReading>,
  /// Power the stage left.
  pub(crate) power: f32,
}

impl GameHitStepReading {
  /// Creates the reading of `step`, with the names of attributes from `registry`.
  pub(crate) fn of(step: &HitStep, registry: &AttributeRegistry) -> Self {
    let read = |items: &[HitItemModifier]| -> Vec<GameHitItemReading> {
      items
        .iter()
        .filter_map(|item| GameHitItemReading::of(item, registry))
        .collect()
    };
    let (stage, items): (&'static str, Vec<GameHitItemReading>) = match &step.stage {
      HitStage::Rank => ("rank", Vec::new()),
      HitStage::VisualArmor => ("visual_armor", Vec::new()),
      HitStage::Hide => ("hide", Vec::new()),
      HitStage::WornArmor { .. } => ("worn_armor", Vec::new()),
      HitStage::Protection { items } => ("protection", read(items)),
      HitStage::Immunity { items } => ("immunity", read(items)),
      HitStage::DamageTaken => ("damage_taken", Vec::new()),
      HitStage::Script => ("script", Vec::new()),
    };
    let (item_id, item_entity): (Option<u64>, Option<String>) = match &step.stage {
      HitStage::WornArmor { item, entity } => (Some(item.get_raw()), Some(entity.to_string())),
      _ => (None, None),
    };

    Self {
      stage,
      item_id,
      item_entity,
      items,
      power: step.power,
    }
  }

  /// Describes the stage, the items that took part and the power it left, as `hide 0.200` or `vest_outfit 12 0.300`.
  pub(crate) fn describe(&self) -> String {
    let stage: String = match (&self.item_entity, self.item_id) {
      (Some(entity), Some(id)) => format!("{entity} {id}"),
      _ => self.stage.replace('_', " "),
    };

    if self.items.is_empty() {
      return format!("{stage} {:.3}", self.power);
    }

    let items: Vec<String> = self.items.iter().map(GameHitItemReading::describe).collect();

    format!("{stage} ({}) {:.3}", items.join(", "), self.power)
  }
}
