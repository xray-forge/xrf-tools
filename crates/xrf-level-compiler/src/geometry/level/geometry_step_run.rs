use crate::compile::level_compile_step_output::LevelCompileStepOutput;
use crate::light::bake::light_bake::LightBake;

/// Result of [`GeometryStep::run`](crate::geometry::level::geometry_step::GeometryStep::run): its report and files, and
/// the bake for the light step's report, `None` for neutral light.
pub(crate) struct GeometryStepRun {
  pub(crate) output: LevelCompileStepOutput,
  pub(crate) bake: Option<LightBake>,
}
