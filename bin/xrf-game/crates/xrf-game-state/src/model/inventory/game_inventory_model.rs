use xrf_game_inventory::ItemPlace;
use xrf_game_objects::ObjectId;

use crate::model::inventory::game_item_model::GameItemModel;
use crate::model::inventory::game_quick_model::GameQuickModel;

/// An owner's inventory for presentation: what it holds in place order (slots by number, then the belt and the ruck),
/// the slot in hand, the quick slots naming a section, and the weight carried against what it may carry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameInventoryModel {
  pub items: Vec<GameItemModel>,
  pub active_slot: u8,
  pub quick: Vec<GameQuickModel>,
  pub weight_kg: f32,
  pub max_weight_kg: f32,
}

impl GameInventoryModel {
  /// Says the weight carried against what may be carried, `3.5 of 50.0 kg`.
  pub fn describe_weight(&self) -> String {
    format!("{:.1} of {:.1} kg", self.weight_kg, self.max_weight_kg)
  }

  /// Returns the item in the slot in hand, which the drop key drops; `None` with empty hands.
  pub fn find_active_item(&self) -> Option<ObjectId> {
    self
      .items
      .iter()
      .find(|item| item.place == Some(ItemPlace::Slot(self.active_slot)))
      .map(|item| item.id)
  }
}
