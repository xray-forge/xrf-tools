use std::time::Instant;

use xrf_job::parallel;

use crate::compile::level_compile_phase::LevelCompilePhase;

/// The phases of a step as it runs them, each timed and marked for a profiler while it runs.
#[derive(Debug, Default)]
pub(crate) struct LevelCompilePhases {
  phases: Vec<LevelCompilePhase>,
}

impl LevelCompilePhases {
  /// The phases of a step that go on from `phases`, the ones an earlier stage of it ran.
  pub(crate) fn of(phases: Vec<LevelCompilePhase>) -> Self {
    Self { phases }
  }

  /// Runs `phase` and keeps how long it ran under `name`, the name a profiler's scope shows it by while it runs.
  pub(crate) fn time<T>(&mut self, name: &str, phase: impl FnOnce() -> T) -> T {
    xrf_profiler::scope!("level compile phase", name);

    let started: Instant = Instant::now();
    let value: T = phase();

    self.phases.push(LevelCompilePhase {
      name: name.to_owned(),
      duration: started.elapsed(),
    });

    value
  }

  /// Runs `first` and `second` side by side, neither reading what the other makes, and keeps the phases `first` times
  /// and then those `second` does. Their durations overlap, so a step's phases may add up to more than the step.
  ///
  /// `first` is the longer one: it runs on the calling thread, which takes on any waiting job once done if `second` is
  /// not, and answers only when that job ends.
  pub(crate) fn join<A: Send, B: Send>(
    &mut self,
    first: impl FnOnce(&mut Self) -> A + Send,
    second: impl FnOnce(&mut Self) -> B + Send,
  ) -> (A, B) {
    let (mut first_phases, mut second_phases) = (Self::default(), Self::default());
    let values: (A, B) = parallel::join(|| first(&mut first_phases), || second(&mut second_phases));

    self.extend(first_phases.into_phases());
    self.extend(second_phases.into_phases());
    values
  }

  /// Adds `phases`, the ones a part of the step ran on its own, after those run so far.
  pub(crate) fn extend(&mut self, phases: Vec<LevelCompilePhase>) {
    self.phases.extend(phases);
  }

  /// Every phase run, in order.
  pub(crate) fn into_phases(self) -> Vec<LevelCompilePhase> {
    self.phases
  }
}
