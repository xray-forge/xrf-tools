use xrf_report::Status;

use crate::repack::OmfRepackOutcome;

/// Counts of round-trip outcomes.
#[derive(Default)]
pub(crate) struct OmfRepackStatistics {
  checked: u32,
  failed: u32,
  malformed: u32,
  mismatched: u32,
}

impl OmfRepackStatistics {
  /// Counts one round trip.
  pub(crate) fn register(&mut self, outcome: OmfRepackOutcome) {
    self.checked += 1;

    match outcome {
      OmfRepackOutcome::Identical => {}
      OmfRepackOutcome::Mismatched => self.mismatched += 1,
      OmfRepackOutcome::Malformed => self.malformed += 1,
      OmfRepackOutcome::Failed => self.failed += 1,
    }
  }

  /// Returns the number of files checked so far.
  pub(crate) fn checked(&self) -> u32 {
    self.checked
  }

  /// Returns the number of files that were read but did not parse.
  pub(crate) fn malformed(&self) -> u32 {
    self.malformed
  }

  /// Returns the number of files and directories that could not be read.
  pub(crate) fn failed(&self) -> u32 {
    self.failed
  }

  /// Returns the number of files judged defective, malformed or mismatched.
  pub(crate) fn judged_defective(&self) -> u32 {
    self.malformed + self.mismatched
  }

  /// Returns the number of files that serialized back into identical bytes.
  pub(crate) fn identical(&self) -> u32 {
    self.checked - self.judged_defective() - self.failed
  }

  /// Returns the status of the check: skipped when nothing was checked, an error when a file could not be read, failed
  /// when one was judged defective.
  pub(crate) fn status(&self) -> Status {
    if self.checked == 0 {
      Status::Skipped
    } else if self.failed > 0 {
      Status::Error
    } else {
      Status::from_is_valid(self.judged_defective() == 0)
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_report::Status;

  use crate::repack::{OmfRepackOutcome, OmfRepackStatistics};

  #[test]
  fn empty_statistics_are_skipped() {
    let statistics: OmfRepackStatistics = OmfRepackStatistics::default();

    assert_eq!(statistics.checked(), 0);
    assert_eq!(statistics.identical(), 0);
    assert_eq!(statistics.status(), Status::Skipped);
  }

  #[test]
  fn statistics_count_identical_outcomes() {
    let mut statistics: OmfRepackStatistics = OmfRepackStatistics::default();

    statistics.register(OmfRepackOutcome::Identical);
    statistics.register(OmfRepackOutcome::Identical);

    assert_eq!(statistics.checked(), 2);
    assert_eq!(statistics.identical(), 2);
    assert_eq!(statistics.status(), Status::Passed);
  }

  #[test]
  fn statistics_judge_malformed_and_mismatched_files_alike() {
    let mut statistics: OmfRepackStatistics = OmfRepackStatistics::default();

    statistics.register(OmfRepackOutcome::Identical);
    statistics.register(OmfRepackOutcome::Mismatched);
    statistics.register(OmfRepackOutcome::Malformed);

    assert_eq!(statistics.judged_defective(), 2);
    assert_eq!(statistics.identical(), 1);
    assert_eq!(statistics.status(), Status::Failed);
  }

  #[test]
  fn statistics_answer_an_error_where_a_file_was_not_read() {
    let mut statistics: OmfRepackStatistics = OmfRepackStatistics::default();

    statistics.register(OmfRepackOutcome::Mismatched);
    statistics.register(OmfRepackOutcome::Failed);

    assert_eq!(statistics.failed(), 1);
    assert_eq!(statistics.identical(), 0);
    assert_eq!(statistics.status(), Status::Error);
  }
}
