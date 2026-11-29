use xrf_game_objects::ObjectId;

/// A squad with members online near the player, as the A-Life read copies it: who it is, how many of its members are
/// online of how many, the smart terrain it is assigned to by name, and how far its nearest online member stands, in
/// metres.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameAlifeNearSquad {
  pub id: ObjectId,
  pub name: String,
  pub online: usize,
  pub members: usize,
  /// The name of the smart terrain it is assigned to, none while it belongs to none.
  pub smart: Option<String>,
  pub distance: f32,
}
