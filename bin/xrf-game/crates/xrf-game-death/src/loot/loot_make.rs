/// Items a death makes in its body's inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LootMake {
  /// `count` items of `section`, each made whole.
  Items { section: String, count: u16 },
  /// `rounds` rounds of ammo `section`, boxed as its `box_size` boxes them.
  Rounds { section: String, rounds: u16 },
}
