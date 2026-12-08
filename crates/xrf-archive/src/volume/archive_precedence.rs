/// What decides between two copies of one engine path, the greater winning: the later volume, then the later authored
/// name, which settles two spellings one volume holds the same way every time.
///
/// Compared field by field in that order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ArchivePrecedence<'a> {
  /// Position of the copy's volume in its project.
  pub volume: u32,
  /// The copy's name within its project.
  pub name: &'a str,
}
