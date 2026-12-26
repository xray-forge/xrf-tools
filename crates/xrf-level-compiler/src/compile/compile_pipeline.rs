use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_error::XrfResult;
use xrf_job::parallel::{Scope, scope};

/// Runs the parts of a pass a few at once, so the GPU traces one while the CPU prepares and settles others.
///
/// Only the parts in flight hold their rays, millions each.
pub(crate) struct CompilePipeline;

impl CompilePipeline {
  /// Parts in flight at once: enough to keep the GPU busy, each adding its rays to the memory held.
  pub(crate) const IN_FLIGHT: usize = 5;

  /// Returns the results of `work` for `count` parts in order, starting each part as an earlier one ends.
  ///
  /// `work` must hold no lock across its own parallel work, because a thread waiting there may pick up another part.
  ///
  /// # Errors
  ///
  /// Returns the error of the first part that fails; no part starts after it.
  pub(crate) fn run<T: Send + Sync>(count: usize, work: impl Fn(usize) -> XrfResult<T> + Sync) -> XrfResult<Vec<T>> {
    let next: AtomicUsize = AtomicUsize::new(0);
    let done: Vec<OnceLock<XrfResult<T>>> = (0..count).map(|_| OnceLock::new()).collect();

    scope(|scope| {
      for _ in 0..Self::IN_FLIGHT.min(count) {
        scope.spawn(|scope| Self::run_next(scope, &next, &done, &work));
      }
    });

    // Parts start in order, so one never started follows the error that stopped it.
    done
      .into_iter()
      .map_while(OnceLock::into_inner)
      .collect::<XrfResult<Vec<T>>>()
  }

  /// Runs the next part, then spawns a new task of `scope` for the one after it.
  fn run_next<'scope, T: Send + Sync>(
    scope: &Scope<'scope>,
    next: &'scope AtomicUsize,
    done: &'scope [OnceLock<XrfResult<T>>],
    work: &'scope (impl Fn(usize) -> XrfResult<T> + Sync),
  ) {
    let part: usize = next.fetch_add(1, Ordering::Relaxed);
    let Some(place) = done.get(part) else {
      return;
    };
    let outcome: XrfResult<T> = work(part);

    if outcome.is_err() {
      next.store(done.len(), Ordering::Relaxed);
    }

    // Each part is taken once, so its place is empty.
    let _ = place.set(outcome);

    scope.spawn(|scope| Self::run_next(scope, next, done, work));
  }
}
