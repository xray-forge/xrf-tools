use xrf_game_definition::Definition;

use crate::item::item_kind::ItemKind;
use crate::item::item_usage::ItemUsage;

/// What an item does. Its weight, cost and places are still read from the section it is made of.
#[derive(Clone, Debug, Definition, Eq, PartialEq)]
#[definition(kind = ItemKind)]
pub struct ItemDefinition {
  /// How its owner uses it up; without it, it is not for using.
  pub usage: Option<ItemUsage>,
}
