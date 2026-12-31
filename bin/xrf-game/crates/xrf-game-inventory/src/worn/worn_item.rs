use xrf_game_objects::ObjectId;

use crate::slot::slot_id::SlotId;

/// Item that its owner wears, in a slot with a `worn_share`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WornItem {
  pub item: ObjectId,
  pub slot: SlotId,
  /// Part of its modifiers that counts, from 0 to 1, by the slot's `worn_share`.
  pub share: f32,
}
