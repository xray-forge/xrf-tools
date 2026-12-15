use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_error::XrfResult;
use xrf_job::parallel::{Scope, scope};

/// Parts of a lighting pass worked through a few at once, so the GPU traces some parts' rays while the CPU's threads
/// make others' points and settle others' light. Only those in flight hold their points, millions each.
pub(crate) struct LightPipeline;

impl LightPipeline {
  /// The parts in flight at once: enough that one's rays are ready as the GPU ends another's, each adding its points to
  /// the memory held.
  pub(crate) const IN_FLIGHT: usize = 5;

  /// What `light` makes of each of `count` parts, in their order, each begun once one of those in flight is done.
  ///
  /// Each part is a task of its own, so a thread waiting on other work that takes one up is back once that part is done.
  /// As a thread waiting on its part's own parallel work may take up another part too, `light` must hold no lock across
  /// such work.
  ///
  /// # Errors
  ///
  /// Returns the error `light` gives the first part it fails; no part is begun after it.
  pub(crate) fn run<T: Send + Sync>(count: usize, light: impl Fn(usize) -> XrfResult<T> + Sync) -> XrfResult<Vec<T>> {
    let next: AtomicUsize = AtomicUsize::new(0);
    let lit: Vec<OnceLock<XrfResult<T>>> = (0..count).map(|_| OnceLock::new()).collect();

    scope(|scope| {
      for _ in 0..Self::IN_FLIGHT.min(count) {
        scope.spawn(|scope| Self::light_next(scope, &next, &lit, &light));
      }
    });

    // Parts begin in order, so one never begun follows the error that stopped it.
    lit
      .into_iter()
      .map_while(OnceLock::into_inner)
      .collect::<XrfResult<Vec<T>>>()
  }

  /// Lights the next of the parts `lit` has a place for, then leaves the one after it to a new task of `scope`.
  fn light_next<'scope, T: Send + Sync>(
    scope: &Scope<'scope>,
    next: &'scope AtomicUsize,
    lit: &'scope [OnceLock<XrfResult<T>>],
    light: &'scope (impl Fn(usize) -> XrfResult<T> + Sync),
  ) {
    let part: usize = next.fetch_add(1, Ordering::Relaxed);
    let Some(place) = lit.get(part) else {
      return;
    };
    let done: XrfResult<T> = light(part);

    if done.is_err() {
      next.store(lit.len(), Ordering::Relaxed);
    }

    // Each part is taken once, so its place is empty.
    let _ = place.set(done);

    scope.spawn(|scope| Self::light_next(scope, next, lit, light));
  }
}
