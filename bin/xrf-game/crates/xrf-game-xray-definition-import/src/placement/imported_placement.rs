use xrf_game_definition::WrittenDefinition;
use xrf_game_objects::PlacementKey;

/// Placement of an object of a spawn.
#[derive(Debug)]
pub(crate) struct ImportedPlacement<'a> {
  pub(crate) level: &'a str,
  pub(crate) key: PlacementKey,
  pub(crate) definition: WrittenDefinition,
  /// Whether it is read with its level alone, rather than with the whole world.
  pub(crate) is_level_scoped: bool,
}
