/// Kind of definition, declared apart from the struct its definitions read into, so another crate can refer to the kind
/// without that struct.
pub trait DefinitionKind: 'static {
  /// Word that names the kind in headers, `weapon` in `[weapon.wpn_ak74]`.
  const NAME: &'static str;

  /// Whether the world's logic is built of its names: facts, events, quests. Such a name is always written out, so that
  /// what wakes what is known without playing.
  const IS_LOGIC: bool = false;

  /// Returns the names of the kind that the game has without a definition, so definitions may name them and none may
  /// declare them.
  fn list_built_in() -> Vec<&'static str> {
    Vec::new()
  }

  /// Returns the wider kind that each of these is one of, if there is one: a quest is a state machine. What names one
  /// of that kind may name one of these, unless one of its own has the name.
  fn get_wider() -> Option<&'static str> {
    None
  }
}
