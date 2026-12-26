/// Items that a death creates in its body's inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LootMake {
  /// New items of `section`, `count` of them.
  Items { section: String, count: u16 },
  /// Rounds of ammo `section`, boxed by its `box_size`.
  Rounds { section: String, rounds: u16 },
}
