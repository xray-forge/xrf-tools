use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use xrf_error::XrfResult;
use xrf_job::parallel::Scope;

use crate::compile::early_level_part::EarlyLevelPart;
use crate::level::{LevelPart, PackedLevel};

/// Scope in which a part may compile early, and the place for its result.
pub(crate) struct EarlyStart<'a, 'scope> {
  pub(crate) scope: &'a Scope<'scope>,
  pub(crate) early: &'scope Mutex<Option<EarlyLevelPart>>,
}

impl<'scope> EarlyStart<'_, 'scope> {
  /// Runs `compile` for `part` on a free thread of the pool, at the latest when the scope ends.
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
