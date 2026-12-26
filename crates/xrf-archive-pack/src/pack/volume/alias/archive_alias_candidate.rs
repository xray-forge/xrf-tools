use crate::pack::source::ArchivePackEntry;
use crate::pack::volume::ArchiveAlias;

/// One recorded payload and the entry it was written for, whose bytes prove a match.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ArchiveAliasCandidate<'e, L> {
  pub(crate) source: &'e ArchivePackEntry,
  pub(crate) alias: ArchiveAlias<L>,
}
