/// Id of a damage type: its place in the game's [`DamageTypes`](crate::DamageTypes), which holds only within one game.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DamageTypeId(u16);

impl DamageTypeId {
  /// Creates the id of the type at `index` of its table.
  pub(crate) const fn new(index: u16) -> Self {
    Self(index)
  }

  /// Returns the place of the type in its table, by which systems keep what they know of each type.
  pub const fn get_index(self) -> usize {
    self.0 as usize
  }
}
