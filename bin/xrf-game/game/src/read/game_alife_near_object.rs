use xrf_game_objects::ObjectId;

/// An online object near the player, as the A-Life read copies it: who it is, how far it stands, in metres, and the
/// tick it came online at.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameAlifeNearObject {
  pub id: ObjectId,
  pub section: String,
  pub name: String,
  pub distance: f32,
  pub since: u64,
}
