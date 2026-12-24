/// The name of a kind of definition, apart from the type its definitions read into: a crate refers to a kind another
/// crate reads by naming this alone.
pub trait DefinitionKind: 'static {
  /// The word headers name the kind by, `weapon` in `[weapon.wpn_ak74]`.
  const NAME: &'static str;
}
