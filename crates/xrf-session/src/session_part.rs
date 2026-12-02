/// Lazily built part kept with a session snapshot and dropped with it, so a value carries derived data without a field
/// for each.
pub trait SessionPart: 'static {
  /// Kept value, cloned out to each caller; usually shared, or the build error.
  type Value: Clone + Send + Sync + 'static;

  /// Name change events use when the part goes stale.
  const NAME: &'static str;

  /// Whether the part builds on its own thread as [`xrf_job::PoolOnceLock`] does, so pool workers can wait on a Rayon
  /// build without deadlock.
  const IS_POOLED: bool = true;
}
