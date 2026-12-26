use crate::session_part_id::SessionPartId;

/// Lazily built data kept with a session snapshot and dropped with it.
pub trait SessionPart: 'static {
  /// Value cloned out to each caller, usually an `Arc` or a build error.
  type Value: Clone + Send + Sync + 'static;

  /// Name reported in change events when the part goes stale.
  const NAME: &'static str;

  /// Whether the part builds on its own pool, as [`xrf_job::PoolOnceLock`] does, so pool workers can wait on a Rayon
  /// build without a deadlock.
  const IS_POOLED: bool = true;

  /// Parts the build reads, or later reads of a part that records them ([`crate::SessionParts::record`]).
  ///
  /// A host can build them ahead of a reader. A test panics when the build reads a part not listed here.
  const DEPENDENCIES: &'static [SessionPartId] = &[];

  /// Whether the value is kept only while a reader that lists this part as a dependency runs, for a large value other
  /// parts derive from.
  ///
  /// A reader is another part's build or [`crate::SessionParts::record`], or a declared read
  /// ([`crate::SessionParts::read_declared`]). The last one to end drops the value and keeps its inputs, and the next
  /// reader builds it again. A value built while no reader runs stays until one ends.
  const IS_TRANSIENT: bool = false;

  /// Returns the value the next snapshot keeps, by default a clone of `value`.
  ///
  /// Override it with a real copy when the value is filled key by key after its build: a reader of the old snapshot
  /// would otherwise add old data to the new one.
  fn to_detached(value: &Self::Value) -> Self::Value {
    value.clone()
  }
}
