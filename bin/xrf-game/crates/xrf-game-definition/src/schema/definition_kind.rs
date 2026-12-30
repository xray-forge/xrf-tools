/// Kind of definition, declared apart from the struct its definitions read into, so another crate can refer to the kind
/// without that struct.
pub trait DefinitionKind: 'static {
  /// Word that names the kind in headers, `weapon` in `[weapon.wpn_ak74]`.
  const NAME: &'static str;

  /// Returns the names of the kind that the game has without a definition, so definitions may name them and none may
  /// declare them.
  fn list_built_in() -> Vec<&'static str> {
    Vec::new()
  }
}
