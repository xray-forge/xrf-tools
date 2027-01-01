use crate::read::relations::game_relation_reading::GameRelationReading;

/// Relations between the definition asked for and `other`, each way.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameRelationPair {
  pub(crate) other: String,
  /// How the one asked for regards `other`.
  pub(crate) to_other: GameRelationReading,
  /// How `other` regards the one asked for.
  pub(crate) from_other: GameRelationReading,
}
