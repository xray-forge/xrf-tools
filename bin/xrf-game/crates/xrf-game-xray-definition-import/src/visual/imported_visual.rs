use crate::import::config_section::ConfigSection;

/// Visual with the sections its user data names, those that the tree has.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ImportedVisual<'a> {
  /// Name in the meshes directory.
  pub(crate) name: &'a str,
  /// `immunities_sect` of its `[immunities]`.
  pub(crate) immunities: Option<ConfigSection<'a>>,
  /// `bones_protection_sect` of its `[bone_protection]`.
  pub(crate) protection: Option<ConfigSection<'a>>,
}
