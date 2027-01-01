/// Creature that is read but not written, since its shared definitions have no names yet.
#[derive(Clone, Debug)]
pub(crate) struct ImportedCreature<'a> {
  /// Name of its definition.
  pub(crate) name: String,
  /// Text of its type.
  pub(crate) r#type: &'static str,
  /// Name of its species; `None` when it has none that is imported.
  pub(crate) species: Option<&'a str>,
  /// Creature's `immunities_sect`; `None` for a creature without health and for the player of a tree whose difficulties
  /// give them.
  pub(crate) immunities: Option<&'a str>,
  /// Index of its definition of each part among those read, in the order of the parts; `None` for a missing part.
  pub(crate) parts: Vec<Option<usize>>,
}
