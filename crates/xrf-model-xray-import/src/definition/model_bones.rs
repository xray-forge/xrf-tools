use xrf_visual::VisualBone;

use crate::definition::definition_name::DefinitionName;

/// Bones of a model and the names they are written by, in the glTF file and in the rig alike.
pub(crate) struct ModelBones<'a> {
  /// Bones as the source has them.
  pub(crate) sources: &'a [VisualBone],
  /// Written name of each.
  pub(crate) names: Vec<String>,
}

impl<'a> ModelBones<'a> {
  pub(crate) fn new(sources: &'a [VisualBone]) -> Self {
    Self {
      sources,
      names: DefinitionName::clean_all(&sources.iter().map(|it| it.name.as_str()).collect::<Vec<&str>>()),
    }
  }

  /// Finds a bone by its name in the source, whatever the case.
  pub(crate) fn find(&self, name: &str) -> Option<usize> {
    self.sources.iter().position(|it| it.name.eq_ignore_ascii_case(name))
  }

  /// Returns the first bone without a parent.
  pub(crate) fn get_root(&self) -> usize {
    self
      .sources
      .iter()
      .position(|it| it.parent_index.is_none())
      .unwrap_or_default()
  }
}
