use crate::model::inventory::game_item_model::GameItemModel;
use crate::model::inventory::game_quick_model::GameQuickModel;

/// Inventory of an owner: items in place order (slots by number, then belt and ruck), the slot in hand, the quick slots
/// with a section, and the weight carried and allowed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameInventoryModel {
  pub items: Vec<GameItemModel>,
  pub active_slot: u8,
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
