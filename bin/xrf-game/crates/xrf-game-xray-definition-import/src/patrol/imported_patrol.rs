use xrf_game_definition::WrittenDefinition;

/// Patrol with the level it is a part of.
#[derive(Debug)]
pub(crate) struct ImportedPatrol<'a> {
  pub(crate) level: &'a str,
  pub(crate) definition: WrittenDefinition,
}
