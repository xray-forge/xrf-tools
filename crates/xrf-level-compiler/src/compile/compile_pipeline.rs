use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_error::XrfResult;
use xrf_job::parallel::{Scope, scope};

/// Parts of a pass worked through a few at once, so the GPU traces some parts' rays while the CPU's threads make others'
/// and settle what others brought back. Only those in flight hold their rays, millions each.
pub(crate) struct CompilePipeline;

impl CompilePipeline {
  /// The parts in flight at once: enough that one's rays are ready as the GPU ends another's, each adding its rays to
  /// the memory held.
  pub(crate) const IN_FLIGHT: usize = 5;

  /// What `work` makes of each of `count` parts, in their order, each begun once one of those in flight is done.
  ///
  /// Each part is a task of its own, so a thread waiting on other work that takes one up is back once that part is done.
  /// As a thread waiting on its part's own parallel work may take up another part too, `work` must hold no lock across
  /// such work.
  ///
  /// # Errors
  ///
  /// Returns the error `work` gives the first part it fails; no part is begun after it.
  pub(crate) fn run<T: Send + Sync>(count: usize, work: impl Fn(usize) -> XrfResult<T> + Sync) -> XrfResult<Vec<T>> {
    let next: AtomicUsize = AtomicUsize::new(0);
    let done: Vec<OnceLock<XrfResult<T>>> = (0..count).map(|_| OnceLock::new()).collect();

    scope(|scope| {
      for _ in 0..Self::IN_FLIGHT.min(count) {
        scope.spawn(|scope| Self::run_next(scope, &next, &done, &work));
      }
    });

    // Parts begin in order, so one never begun follows the error that stopped it.
    done
      .into_iter()
      .map_while(OnceLock::into_inner)
      .collect::<XrfResult<Vec<T>>>()
  }

  /// Works through the next of the parts `done` has a place for, then leaves the one after it to a new task of `scope`.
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
