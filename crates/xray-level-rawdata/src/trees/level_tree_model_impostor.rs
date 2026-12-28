use crate::trees::level_tree_impostor::LevelTreeImpostor;

/// Impostor strips of a tree model, and the reference they are written under.
pub(crate) struct LevelTreeModelImpostor {
  pub(crate) reference: String,
  pub(crate) impostor: LevelTreeImpostor,
}
