/// Operation of a header of a definition file.
///
/// A layer applies its headers in this order, so it may delete a definition and write it anew.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum DefinitionHeaderOperation {
  /// `!![weapon.wpn_ak74]`: delete what earlier layers declare.
  Delete,
  /// `[weapon.wpn_ak74]`: declare one that no layer has.
  Declare,
  /// `![weapon.wpn_ak74]`: change one that a layer has.
  Patch,
}
