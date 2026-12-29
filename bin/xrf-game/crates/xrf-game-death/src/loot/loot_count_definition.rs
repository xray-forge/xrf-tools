use xrf_game_definition::Definition;

/// Count of an item, drawn between two bounds. That of ammo is in rounds.
#[derive(Clone, Debug, Definition, Eq, PartialEq)]
pub struct LootCountDefinition {
  /// Least count.
  pub min: u16,
  /// Greatest count. Left out, it is the least one.
  pub max: Option<u16>,
}
