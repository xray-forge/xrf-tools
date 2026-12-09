/// What decides between two copies of one engine path, the greater winning: the later volume, then the later row of
/// one volume's name table, as `CLocatorAPI::Register` overwrites a path it already holds in the order it reads them.
///
/// Compared field by field in that order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ArchivePrecedence {
  /// Position of the copy's volume in its project.
  pub volume: u32,
  /// Position of the copy's row in its volume's name table.
  pub row: u32,
}
