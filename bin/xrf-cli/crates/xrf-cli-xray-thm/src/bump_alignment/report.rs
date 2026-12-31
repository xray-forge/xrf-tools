use serde::Serialize;

use crate::bump_alignment::bump_alignment_set::BumpAlignmentSet;
use crate::bump_alignment::bump_alignment_summary::BumpAlignmentSummary;
use crate::bump_alignment::bump_alignment_survey::BumpAlignmentSurvey;

/// Report of `xray-thm bump-alignment`: a summary, then every set.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BumpAlignmentReport<'a> {
  summary: BumpAlignmentSummary,
  sets: &'a [BumpAlignmentSet],
}

impl<'a> BumpAlignmentReport<'a> {
  pub(crate) fn new(survey: &'a BumpAlignmentSurvey, summary: BumpAlignmentSummary) -> Self {
    Self {
      summary,
      sets: &survey.sets,
    }
  }
}
