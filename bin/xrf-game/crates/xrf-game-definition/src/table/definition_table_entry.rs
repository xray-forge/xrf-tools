/// Definition of a [`DefinitionTable`](crate::DefinitionTable).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DefinitionTableEntry<I, T> {
  pub(crate) id: I,
  pub(crate) name: String,
  pub(crate) definition: T,
  /// Fingerprint of what its files say, or `None` for a definition that no file has.
  pub(crate) fingerprint: Option<u64>,
}
