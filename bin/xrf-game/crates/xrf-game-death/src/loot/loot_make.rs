use xrf_game_objects::EntityName;

/// Items that a death creates in its body's inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LootMake {
  /// New items of `entity`, `count` of them.
  Items { entity: EntityName, count: u16 },
  /// Rounds of ammo `entity`, boxed by its `box_size`.
  Rounds { entity: EntityName, rounds: u16 },
}
