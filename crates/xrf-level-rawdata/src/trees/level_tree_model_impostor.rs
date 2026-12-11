use crate::trees::level_tree_impostor::LevelTreeImpostor;

/// The impostor strips of one tree model, by the reference they are written under.
pub(crate) struct LevelTreeModelImpostor {
  pub(crate) reference: String,
  pub(crate) impostor: LevelTreeImpostor,
}
