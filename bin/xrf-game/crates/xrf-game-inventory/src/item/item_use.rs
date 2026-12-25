use xrf_game_objects::ObjectId;

/// An item an owner used: who, which, the section whose effects the use applies, the sound it makes, and whether it
/// was spent, released where its definition says so.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ItemUse {
  pub owner: ObjectId,
  pub item: ObjectId,
  pub section: String,
  pub sound: Option<String>,
  pub is_spent: bool,
}
