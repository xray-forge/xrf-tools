use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;

/// Parts of a lighting pass worked through a few at once, so the GPU traces some parts' rays while the CPU's threads
/// make others' points and settle others' light. Only those in flight hold their points, millions each.
pub(crate) struct LightPipeline;

impl LightPipeline {
  /// The parts in flight at once: enough that one's rays are ready as the GPU ends another's, each adding its points to
  /// the memory held.
  pub(crate) const IN_FLIGHT: usize = 5;

  /// What `light` makes of each of `count` parts, in their order, each begun once one of those in flight is done.
  ///
  /// A thread waiting on its part's own parallel work may take up another part, so `light` must hold no lock across
  /// such work.
  ///
  /// # Errors
  ///
  /// Returns an error `light` gives a part; no part is begun after it.
  pub(crate) fn run<T: Send>(count: usize, light: impl Fn(usize) -> XrfResult<T> + Sync) -> XrfResult<Vec<T>> {
    let next: AtomicUsize = AtomicUsize::new(0);
    let lanes: Vec<Vec<(usize, T)>> = (0..Self::IN_FLIGHT.min(count))
      .into_par_iter()
      .with_max_len(1)
      .map(|_| {
        let mut done: Vec<(usize, T)> = Vec::new();

        loop {
          let part: usize = next.fetch_add(1, Ordering::Relaxed);

          if part >= count {
            return Ok(done);
          }

          match light(part) {
            Ok(lit) => done.push((part, lit)),
            Err(error) => {
              next.store(count, Ordering::Relaxed);

              return Err(error);
            }
          }
        }
      })
      .collect::<XrfResult<_>>()?;
    let mut done: Vec<(usize, T)> = lanes.into_iter().flatten().collect();

    done.sort_unstable_by_key(|(part, _)| *part);

    Ok(done.into_iter().map(|(_, lit)| lit).collect())
  }
}
