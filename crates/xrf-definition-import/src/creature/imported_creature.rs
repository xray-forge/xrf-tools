/// A creature read and yet to be written, once every definition it shares has its name.
#[derive(Clone, Debug)]
pub(crate) struct ImportedCreature<'a> {
  /// The name its definition takes.
  pub(crate) name: String,
  /// The place of its health among those read; `None` for one nothing harms.
  pub(crate) health: Option<usize>,
  /// Its `immunities_sect`; `None` for one of no health.
  pub(crate) immunities: Option<&'a str>,
  /// The place of its body; `None` for one others walk through.
  pub(crate) body: Option<usize>,
  /// The place of its perception; `None` for the player's, who notices for itself.
  pub(crate) perception: Option<usize>,
}
