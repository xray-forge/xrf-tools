/// A creature read and yet to be written, once every definition it shares has its name.
#[derive(Clone, Debug)]
pub(crate) struct ImportedCreature<'a> {
  /// The name its definition takes.
  pub(crate) name: String,
  /// Its `immunities_sect`; `None` for one of no health.
  pub(crate) immunities: Option<&'a str>,
  /// The place of its definition of each part among those read, in the order of the parts; `None` for one without it.
  pub(crate) parts: Vec<Option<usize>>,
}
