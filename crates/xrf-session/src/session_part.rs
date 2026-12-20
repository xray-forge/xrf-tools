use crate::session_part_id::SessionPartId;

/// Lazily built part kept with a session snapshot and dropped with it, so a value carries derived data without a field
/// for each.
pub trait SessionPart: 'static {
  /// Kept value, cloned out to each caller; usually shared, or the build error.
  type Value: Clone + Send + Sync + 'static;

  /// Name change events use when the part goes stale.
  const NAME: &'static str;

  /// Whether the part builds on a pool of its own as [`xrf_job::PoolOnceLock`] does, so pool workers can wait on a Rayon
  /// build without deadlock.
  const IS_POOLED: bool = true;

  /// The parts its build reads, each named by [`SessionPartId::of`], and for a part that records later reads
  /// ([`crate::SessionParts::record`]), the parts those read. A host can build them ahead of a reader of this part; a
  /// debug build panics where the build reads a part it does not name.
  const DEPENDENCIES: &'static [SessionPartId] = &[];

  /// Returns the value the next snapshot keeps in place of `value`, sharing nothing a reader of the old one still fills.
  ///
  /// Shared as it is unless overridden. A value filled after its build, one key at a time, must be copied here: a reader
  /// left on the old snapshot would otherwise file what that snapshot holds where the new one looks it up.
  fn to_detached(value: &Self::Value) -> Self::Value {
    value.clone()
  }
}
