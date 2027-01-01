/// Least and greatest count of an item that the dead drop.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct ImportedLootCount {
  pub(crate) min: u16,
  pub(crate) max: u16,
}
