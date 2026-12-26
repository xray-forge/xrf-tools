use std::path::Path;

use crate::pack::events::ArchivePackEvent;
use crate::patch::compare::ArchivePatchChange;
use crate::patch::config::ArchivePatchConfig;

/// One event of a patch run, borrowed from the run and sent as it happens.
#[derive(Clone, Copy, Debug)]
pub enum ArchivePatchEvent<'e> {
  /// Settings of the run and the roots of both sides, sent once they are mounted.
  Settings {
    config: &'e ArchivePatchConfig,
    base_root: &'e Path,
    target_root: &'e Path,
  },
  /// Added and modified entries, and the counts of the comparison.
  Comparison {
    added: &'e [ArchivePatchChange],
    modified: &'e [ArchivePatchChange],
    carried: usize,
    unchanged: usize,
    /// Number of entry pairs for which a payload was read to compute a checksum.
    payloads_read: usize,
  },
  /// Event of the packer while it writes the volumes.
  Pack(ArchivePackEvent<'e>),
}
