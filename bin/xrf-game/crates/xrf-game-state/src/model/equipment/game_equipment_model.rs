use crate::model::equipment::game_equipped_item_model::GameEquippedItemModel;

/// Items in an owner's slots, in the order of the slots.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct GameEquipmentModel {
  pub items: Vec<GameEquippedItemModel>,
}
