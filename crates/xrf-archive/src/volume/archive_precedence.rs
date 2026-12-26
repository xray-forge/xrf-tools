/// Precedence among copies of one engine path, where the greater wins: the later volume, then the later row, as
/// `CLocatorAPI::Register` overwrites a path it already holds.
///
/// The field order is the comparison order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ArchivePrecedence {
  /// Position of the volume in its project.
  pub volume: u32,
  /// Position of the row in its volume's name table.
  pub row: u32,
}
