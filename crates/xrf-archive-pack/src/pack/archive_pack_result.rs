use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::Serialize;
use xrf_job::JobOutcome;

use crate::pack::ArchivePackEntryOutcome;

/// Result of one packing run.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivePackResult {
  /// Closed volumes, in mount order.
  ///
  /// After a forced run that stopped early these are complete files of an incomplete set. After any other unfinished
  /// run the list is empty.
  pub volumes: Vec<PathBuf>,
  /// Every volume path this run created, closed or not.
  ///
  /// Creating a volume replaces whatever stood at its path, so after a forced run that stopped early this names every
  /// file it touched. Any other unfinished run removes its volumes, and the list is empty.
  pub volumes_opened: Vec<PathBuf>,
  /// Whether the run finished or was cancelled between entries.
  ///
  /// A cancelled run leaves the destination as it found it unless it was forced; `volumes_opened` lists what a forced
  /// run leaves.
  pub outcome: JobOutcome,
  pub files_total: usize,
  /// Files left out by the include, exclude, and skip rules.
  pub files_skipped: usize,
  /// Textures among the skipped files that the built-in skip list left out, and that a mod may need.
  pub textures_skipped: usize,
  pub files_stored: usize,
  pub files_compressed: usize,
  /// Files that share an identical earlier payload and take only a descriptor row.
  pub files_aliased: usize,
  /// Total bytes of the selected source files.
  pub size_source: u64,
  /// Total bytes of the closed volumes, headers and descriptor tables included.
  pub size_written: u64,
  /// Time of the whole run, the sum of the three phases below.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// Time spent walking the source tree.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub collect_duration: Duration,
  /// Time spent reading, compressing, and writing the selected entries.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub write_duration: Duration,
  /// Time spent closing the last volume and naming the set.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub finalize_duration: Duration,
  /// Source bytes per second over the whole run, or zero when it took no measurable time.
  pub speed: u64,
}

impl ArchivePackResult {
  /// Counts one entry as compressed, stored or aliased.
  pub(crate) fn record_outcome(&mut self, outcome: ArchivePackEntryOutcome<'_>) {
    match outcome {
      ArchivePackEntryOutcome::Compressed => self.files_compressed += 1,
      ArchivePackEntryOutcome::Stored | ArchivePackEntryOutcome::Reverted | ArchivePackEntryOutcome::Empty => {
        self.files_stored += 1;
      }
      ArchivePackEntryOutcome::Aliased { .. } => self.files_aliased += 1,
    }
  }

  /// Records the durations and speed of a finished run.
  pub(crate) fn measure(&mut self, started_at: Instant, collected_at: Duration, written_at: Duration) {
    self.record(started_at.elapsed(), collected_at, Some(written_at));
  }

  /// Records the durations and speed of a run that stopped between entries.
  pub(crate) fn measure_stopped(&mut self, started_at: Instant, collected_at: Duration) {
    self.record(started_at.elapsed(), collected_at, None);
  }

  /// Records the durations and speed; without `written_at` the finalize phase is zero.
  fn record(&mut self, duration: Duration, collected_at: Duration, written_at: Option<Duration>) {
    let [collecting, writing, finalizing] = Self::split_phases(duration, collected_at, written_at.unwrap_or(duration));

    self.duration = duration;
    self.collect_duration = collecting;
    self.write_duration = writing;
    self.finalize_duration = finalizing;
    self.speed = Self::speed_of(self.size_source, duration);
  }

  /// Returns the durations of the collect, write and finalize phases.
  fn split_phases(duration: Duration, collected_at: Duration, written_at: Duration) -> [Duration; 3] {
    let collected_at: Duration = collected_at.min(duration);
    let written_at: Duration = written_at.clamp(collected_at, duration);

    [collected_at, written_at - collected_at, duration - written_at]
  }

  /// Returns bytes per second, saturating, or zero for a run too fast to time.
  fn speed_of(bytes: u64, duration: Duration) -> u64 {
    let seconds: f64 = duration.as_secs_f64();

    if seconds <= 0.0 {
      return 0;
    }

    // `as` saturates on overflow and truncates the fraction, which is the wanted rounding.
    (bytes as f64 / seconds) as u64
  }
}

#[cfg(test)]
mod tests {
  use std::time::Duration;

  use super::ArchivePackResult;
  use crate::pack::ArchivePackEntryOutcome;

  #[test]
  fn measures_speed_as_source_bytes_per_second() {
    assert_eq!(ArchivePackResult::speed_of(2048, Duration::from_millis(500)), 4096);
    assert_eq!(ArchivePackResult::speed_of(2048, Duration::ZERO), 0);
  }

  #[test]
  fn splits_a_finished_run_into_phases_that_tile_it() {
    let [collecting, writing, finalizing] = ArchivePackResult::split_phases(
      Duration::from_millis(700),
      Duration::from_millis(40),
      Duration::from_millis(660),
    );

    assert_eq!(collecting, Duration::from_millis(40));
    assert_eq!(writing, Duration::from_millis(620));
    assert_eq!(finalizing, Duration::from_millis(40));
    assert_eq!(collecting + writing + finalizing, Duration::from_millis(700));
  }

  #[test]
  fn a_stopped_run_has_no_finalize_phase_at_all() {
    let mut result: ArchivePackResult = ArchivePackResult::default();

    result.record(Duration::from_millis(700), Duration::from_millis(40), None);

    assert_eq!(result.collect_duration, Duration::from_millis(40));
    assert_eq!(result.write_duration, Duration::from_millis(660));

    // Exactly zero: reading the clock a second time for the end would leave a small gap here.
    assert_eq!(result.finalize_duration, Duration::ZERO);
  }

  #[test]
  fn folds_a_stopped_run_into_the_phase_it_reached() {
    // Cancelled inside the walk, so the later marks were never taken.
    let [collecting, writing, finalizing] = ArchivePackResult::split_phases(
      Duration::from_millis(50),
      Duration::from_millis(90),
      Duration::from_millis(90),
    );

    assert_eq!(collecting, Duration::from_millis(50));
    assert_eq!(writing, Duration::ZERO);
    assert_eq!(finalizing, Duration::ZERO);
  }

  #[test]
  fn counts_every_outcome_the_volume_stored_as_stored() {
    let mut result: ArchivePackResult = ArchivePackResult::default();

    for outcome in [
      ArchivePackEntryOutcome::Compressed,
      ArchivePackEntryOutcome::Stored,
      ArchivePackEntryOutcome::Reverted,
      ArchivePackEntryOutcome::Empty,
      ArchivePackEntryOutcome::Aliased {
        source: "configs\\a.ltx",
      },
    ] {
      result.record_outcome(outcome);
    }

    // Stored, reverted and empty entries share one count.
    assert_eq!(result.files_stored, 3);
    assert_eq!(result.files_compressed, 1);
    assert_eq!(result.files_aliased, 1);
  }
}
