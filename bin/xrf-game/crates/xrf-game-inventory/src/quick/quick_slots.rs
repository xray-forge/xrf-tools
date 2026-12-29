use xrf_game_objects::EntityName;
use xrf_game_serialization::StateSerialize;

/// Quick slots of an owner, X-Ray's `g_quick_use_slots` (console `slot_0` to `slot_3`, saved with the actor).
///
/// Each slot names the entity of an item, and its key (`quick_use_1` to `quick_use_4`) uses one item of it. The slot
/// keeps the entity after its last item is used, and then shows a count of none.
#[derive(Clone, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct QuickSlots {
  pub entities: [Option<EntityName>; Self::COUNT],
}

impl QuickSlots {
  /// Number of quick slots, `quick_use_1` to `quick_use_4`.
  pub const COUNT: usize = 4;

  /// Returns the entity in quick slot `slot`, numbered from 1, or `None` for an empty or unknown slot.
  pub fn get(&self, slot: u8) -> Option<&EntityName> {
    self.entities.get(Self::find_index(slot)?)?.as_ref()
  }

  /// Returns the index in `entities` of quick slot `slot`, numbered from 1, or `None` for an unknown slot.
  pub fn find_index(slot: u8) -> Option<usize> {
    usize::from(slot).checked_sub(1).filter(|index| *index < Self::COUNT)
  }

  /// Returns whether every slot is empty.
  pub fn is_empty(&self) -> bool {
    self.entities.iter().all(Option::is_none)
  }
}
