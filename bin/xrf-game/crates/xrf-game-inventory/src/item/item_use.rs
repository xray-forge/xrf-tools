use xrf_game_objects::ObjectId;

/// Use of an item that was made: the owner, the item, the section whose effects apply, the sound, and whether the item
/// was spent.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ItemUse {
  pub owner: ObjectId,
  pub item: ObjectId,
  pub section: String,
  pub sound: Option<String>,
  pub is_spent: bool,
}
