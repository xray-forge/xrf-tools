use xrf_report::Finding;

/// Findings and counts from resolving the shaders and textures that a level's geometry names.
#[derive(Default)]
pub(crate) struct LevelReferencesOutcome {
  pub(crate) findings: Vec<Finding>,
  pub(crate) checked_count: u32,
  pub(crate) invalid_count: u32,
}
