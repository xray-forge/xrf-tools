use xrf_game_objects::{StateDigest, StateHasher};

/// An owner's quick slots, X-Ray's `g_quick_use_slots` (console `slot_0` to `slot_3`, saved with the actor), numbered
/// from 1 as their keys `quick_use_1` to `quick_use_4` are: the item section each names, which its key uses one of. A
/// slot names a section, not an item, so it outlives the items it uses and shows a count of none when none is carried.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuickSlots {
  pub sections: [Option<String>; Self::COUNT],
}

impl QuickSlots {
  /// How many an owner has, `quick_use_1` to `quick_use_4`.
  pub const COUNT: usize = 4;

  /// Returns the section quick slot `slot` names, numbered from 1 as its key; `None` for an empty slot or one that is
  /// not.
  pub fn get(&self, slot: u8) -> Option<&str> {
    self.sections.get(Self::find_index(slot)?)?.as_deref()
  }

  /// Returns the place in `sections` of quick slot `slot`, numbered from 1; `None` for 0 or one past the last.
  pub fn find_index(slot: u8) -> Option<usize> {
    usize::from(slot).checked_sub(1).filter(|index| *index < Self::COUNT)
  }

  /// Returns whether no slot names a section.
  pub fn is_empty(&self) -> bool {
    self.sections.iter().all(Option::is_none)
  }
}

impl StateDigest for QuickSlots {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { sections } = self;

    sections.digest(hasher);
  }
}
