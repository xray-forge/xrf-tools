use crate::read::relations::game_relation_reading::GameRelationReading;

/// Relations between the definition asked for and `other`, each way.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameMutualRelation {
  pub(crate) other: String,
  /// Regard of the one asked for for `other`.
  pub(crate) to_other: GameRelationReading,
  /// Regard of `other` for the one asked for.
  pub(crate) from_other: GameRelationReading,
}
