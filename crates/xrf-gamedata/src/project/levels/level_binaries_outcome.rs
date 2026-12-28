use xray_level::LevelShadersChunk;
use xrf_report::Finding;

/// Findings from the binary level files, and the shader table for the reference rules.
#[derive(Default)]
pub(crate) struct LevelBinariesOutcome {
  pub(crate) findings: Vec<Finding>,
  pub(crate) shaders: Option<LevelShadersChunk>,
}
