/// A creature read and yet to be written, once every health has its name.
#[derive(Clone, Debug)]
pub(crate) struct ImportedCreature<'a> {
  /// The name its definition takes.
  pub(crate) name: String,
  /// The place of its health among those read.
  pub(crate) health: usize,
  /// Its `immunities_sect`.
  pub(crate) immunities: &'a str,
}
