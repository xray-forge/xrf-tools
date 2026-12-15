use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_job::parallel::Scope;

use crate::level::{LevelPart, PackedLevel};

/// A level's part compiled beside an earlier one that had already made all it reads, held until its turn to settle: only
/// the compile runs early, and what becomes of it is decided in the parts' order.
pub(crate) struct EarlyLevelPart {
  pub(crate) part: LevelPart,
  pub(crate) started: Instant,
  pub(crate) duration: Duration,
  pub(crate) packed: XrfResult<PackedLevel>,
}

/// Where a part may be compiled early: the scope its compile runs in, and where it leaves what it made.
pub(crate) struct EarlyStart<'a, 'scope> {
  pub(crate) scope: &'a Scope<'scope>,
  pub(crate) early: &'scope Mutex<Option<EarlyLevelPart>>,
}

impl<'scope> EarlyStart<'_, 'scope> {
  /// Runs `compile`, which compiles `part`, on a free thread of the pool, at the latest when the scope ends.
  pub(crate) fn spawn(&self, part: LevelPart, compile: impl FnOnce() -> XrfResult<PackedLevel> + Send + 'scope) {
    let early: &'scope Mutex<Option<EarlyLevelPart>> = self.early;

    self.scope.spawn(move |_| {
      let started: Instant = Instant::now();
      let packed: XrfResult<PackedLevel> = compile();

      *early.lock().unwrap_or_else(PoisonError::into_inner) = Some(EarlyLevelPart {
        part,
        started,
        duration: started.elapsed(),
        packed,
      });
    });
  }
}
