//! Outcomes of packing one file, finer than the counts of a result: reverted and empty entries are counted as stored.

/// Outcome of packing one file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchivePackEntryOutcome<'e> {
  /// Written compressed, because that saved more than the volume's format requires.
  Compressed,
  /// Written as read, because the engine does not expect this kind of file compressed or the run stores everything.
  Stored,
  /// Written as read, because compression saved too little; `VFS (R)` in xrCompress.
  Reverted,
  /// A zero-byte file.
  Empty,
  /// A row pointing at the identical payload already written to this volume for `source`.
  Aliased { source: &'e str },
}
