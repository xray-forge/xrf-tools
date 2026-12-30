use crate::model::inventory::game_item_model::GameItemModel;
use crate::model::inventory::game_quick_model::GameQuickModel;

/// Inventory of an owner: items by their slots, then those in the pack, the slot in hand, the quick slots with an
/// entity, and the weight carried and allowed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameInventoryModel {
  pub items: Vec<GameItemModel>,
  /// Name of the slot in hand; `None` for empty hands.
  pub active_slot: Option<String>,
  pub quick: Vec<GameQuickModel>,
  pub weight_kg: f32,
  pub max_weight_kg: f32,
}

impl GameInventoryModel {
  /// Formats the carried and allowed weight, such as `3.5 of 50.0 kg`.
  pub fn describe_weight(&self) -> String {
    format!("{:.1} of {:.1} kg", self.weight_kg, self.max_weight_kg)
  }
}
