use crate::finding::LtxFinding;

/// Findings of verifying one resolved entry point, with counts of what was checked.
///
/// [`crate::LtxProjectVerifyResult`] adds these up over a run.
#[derive(Debug, Default)]
pub struct LtxEntryVerification {
  pub findings: Vec<LtxFinding>,
  pub checked_fields: usize,
  pub checked_sections: usize,
  pub invalid_sections: usize,
  pub skipped_sections: usize,
  pub total_sections: usize,
  pub valid_sections: usize,
}
