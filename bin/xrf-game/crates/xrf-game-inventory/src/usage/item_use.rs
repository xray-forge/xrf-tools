use xrf_game_contract::SoundDefinitionKind;
use xrf_game_definition::DefinitionReference;
use xrf_game_objects::{EntityName, ObjectId};

/// Use of an item that was made: the owner, the item, the entity whose effects apply, the sound, and whether the item
/// was spent.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ItemUse {
  pub owner: ObjectId,
  pub item: ObjectId,
  pub entity: EntityName,
  pub sound: Option<DefinitionReference<SoundDefinitionKind>>,
  pub is_spent: bool,
}
