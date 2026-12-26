use xrf_game_objects::ObjectId;

/// Weapon worn by a death, with the condition it keeps from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LootWear {
  pub item: ObjectId,
  pub condition: f32,
}
