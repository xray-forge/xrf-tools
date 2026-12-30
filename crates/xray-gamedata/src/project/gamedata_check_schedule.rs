use std::sync::{Mutex, PoisonError};

use xrf_collections::BTreeMap;
use xrf_job::JobHandle;

use crate::project::gamedata_verification_type::GamedataVerificationType;

/// Checks running at the moment, published as the job's detail line in selection order.
#[derive(Debug, Default)]
pub(crate) struct GamedataCheckSchedule {
  running: Mutex<BTreeMap<usize, GamedataVerificationType>>,
}

impl GamedataCheckSchedule {
  /// Adds the check at `index` and publishes the running checks.
  pub(crate) fn enter(&self, job: &JobHandle, index: usize, check: GamedataVerificationType) {
    self.publish(job, |running| {
      running.insert(index, check);
    });
  }

  /// Removes the check at `index` and publishes the running checks.
  pub(crate) fn leave(&self, job: &JobHandle, index: usize) {
    self.publish(job, |running| {
      running.remove(&index);
    });
  }

  fn publish<F>(&self, job: &JobHandle, change: F)
  where
    F: FnOnce(&mut BTreeMap<usize, GamedataVerificationType>),
  {
    let mut running = self.running.lock().unwrap_or_else(PoisonError::into_inner);

    change(&mut running);

    job.set_detail((!running.is_empty()).then(|| {
      running
        .values()
        .map(ToString::to_string)
        .collect::<Vec<String>>()
        .join(", ")
    }));
  }
}
