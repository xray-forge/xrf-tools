use serde::Serialize;
use xrf_game_attributes::AttributeModifierDefinition;
use xrf_game_definition::Definition;

/// Item as worn gear: what it changes of its wearer, a creature or the item it is fitted in.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
pub struct ItemGear {
  /// Changes to the wearer's attributes, by the part of them that the slot it is worn in counts.
  pub modifiers: Vec<AttributeModifierDefinition>,
  /// How much it tires its wearer: walking and jumping cost more stamina by the sum of this over everything worn.
  /// Without it, the item adds nothing to the sum.
  #[field(above = 0, max = 1)]
  pub power_loss: Option<f32>,
}
