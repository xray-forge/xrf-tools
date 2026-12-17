use std::collections::BTreeMap;

use xrf_error::XrfResult;
use xrf_job::JobHandle;
use xrf_level::{LevelDetailsFile, LevelLightsFile};

use crate::compile::compiler_output::CompilerOutput;
use crate::compile::level_compile_context::LevelCompileContext;
use crate::compile::level_compile_step_output::LevelCompileStepOutput;
use crate::compile::level_compile_step_run::LevelCompileStepRun;
use crate::detail::detail_light_request::DetailLightRequest;
use crate::detail::detail_lighter::DetailLighter;
use crate::detail::detail_lighting::DetailLighting;
use crate::ray::ray_model::RayModel;

/// A compile's details step, xrDO_Light's part: `build.details` lit by [`DetailLighter`] through the ray model
/// ([`RayModel`]) and `build.lights` into `level.details`.
pub(crate) struct DetailStep;

impl DetailStep {
  /// The details as the Build exports them, unlit, which the step reads.
  pub(crate) const SOURCE: &'static str = "build.details";

  /// The step's one output, which a directory's compile refuses to overwrite unless forced.
  pub(crate) const OUTPUT: &'static str = LevelDetailsFile::FILE_NAME;

  /// Lights the level's details on the compile's backend and answers `level.details`.
  ///
  /// # Errors
  ///
  /// Returns an error when an input is unreadable, the shadow materials do not load, the backend cannot trace, or the
  /// job is cancelled.
  pub(crate) fn run(context: &LevelCompileContext<'_>, job: &JobHandle) -> XrfResult<LevelCompileStepOutput> {
    let details: LevelDetailsFile = LevelDetailsFile::read_from_bytes(context.read(Self::SOURCE)?)?;
    let lights: LevelLightsFile = LevelLightsFile::read_from_bytes(context.read(LevelLightsFile::FILE_NAME)?)?;
    let model: RayModel = RayModel::read(context)?;
    let lighting: DetailLighting = DetailLighter::light(
      &DetailLightRequest {
        details: &details,
        scene: model.get_scene(),
        lights: &lights,
        tracing: context.settings.tracing,
      },
      job,
    )?;

    Ok(LevelCompileStepOutput {
      run: LevelCompileStepRun::DetailLighter {
        slots: lighting.counts,
        traced_on: lighting.traced_on,
      },
      files: BTreeMap::from([(
        String::from(Self::OUTPUT),
        CompilerOutput::encode(|writer| lighting.details.write(writer))?,
      )]),
      phases: Vec::new(),
    })
  }
}
