use std::collections::BTreeMap;

use xrf_error::{XrfError, XrfResult};
use xrf_job::JobHandle;
use xrf_level::{BuildAimapFile, LevelAiFile, LevelAiGraphVerifier, LevelAiGraphVerifyResult, LevelAiIdentity};
use xrf_report::Status;

use crate::ai::ai_map::AiMap;
use crate::ai::ai_map_compilation::AiMapCompilation;
use crate::ai::ai_map_compiler::AiMapCompiler;
use crate::ai::ai_map_covers::AiMapCovers;
use crate::ai::ai_map_request::AiMapRequest;
use crate::compile::level_compile_context::LevelCompileContext;
use crate::compile::level_compile_phases::LevelCompilePhases;
use crate::compile::level_compile_step_output::LevelCompileStepOutput;
use crate::compile::level_compile_step_run::LevelCompileStepRun;
use crate::ray::ray_model::RayModel;

/// A compile's AI step, xrAI `-f`'s part: `level.ai` compiled from `build.aimap` by [`AiMapCompiler`] and checked as a
/// graph (`LevelAiGraphVerifier`) before it is written; a node linked to itself refuses the map.
pub(crate) struct AiStep;

impl AiStep {
  /// The step's one output, which a directory's compile refuses to overwrite unless forced.
  pub(crate) const OUTPUT: &'static str = LevelAiFile::FILE_NAME;

  /// Compiles the level's AI map and answers it, with what the compile and the graph check found.
  ///
  /// # Errors
  ///
  /// Returns an error when an input is unreadable, the shadow materials cannot be loaded (`ShadowMaterials::load`), the
  /// map does not compile or links a node to itself, the backend cannot trace, or the job is cancelled; no `level.ai`
  /// is written in each case.
  pub(crate) fn run(context: &LevelCompileContext<'_>, job: &JobHandle) -> XrfResult<LevelCompileStepOutput> {
    let mut phases: LevelCompilePhases = LevelCompilePhases::default();
    let aimap: BuildAimapFile = phases.time("input", || {
      BuildAimapFile::read_from_bytes(context.read(BuildAimapFile::FILE_NAME)?)
    })?;
    // The map already there is what a spawn was last built against, so its identity goes before the one asked for.
    let identity: Option<LevelAiIdentity> = Self::read_replaced(context)
      .map(|replaced| replaced.get_identity())
      .or(context.settings.ai_identity);
    let model: Option<RayModel> = match context.settings.ai_covers {
      AiMapCovers::None => None,
      AiMapCovers::Full => Some(phases.time("ray model", || RayModel::read(context))?),
    };
    let compiled: AiMapCompilation = AiMapCompiler::compile(
      AiMapRequest {
        aimap: &aimap,
        covers: context.settings.ai_covers,
        scene: model.as_ref().map(RayModel::get_scene),
        tracing: context.settings.tracing,
        identity,
      },
      job,
    )?;

    phases.extend(compiled.phases);

    let checked: LevelAiGraphVerifyResult = phases.time("graph check", || {
      LevelAiGraphVerifier::verify(&compiled.map.file.header, &compiled.map.nodes, Self::OUTPUT)
    });

    if checked.report.status() == Status::Failed {
      return Err(XrfError::invalid(format!(
        "The compiled AI map fails its graph check, so {} is not written: {}",
        Self::OUTPUT,
        checked
          .report
          .checks()
          .iter()
          .flat_map(|check| check.findings())
          .map(|finding| finding.message())
          .collect::<Vec<&str>>()
          .join("; ")
      )));
    }

    let bytes: Vec<u8> = phases.time("files", || compiled.map.get_bytes())?;

    Ok(LevelCompileStepOutput {
      run: LevelCompileStepRun::AiMapCompiler {
        covers: context.settings.ai_covers,
        traced_on: compiled.traced_on,
        guid: compiled.guid,
        stats: checked.stats.unwrap_or_default(),
        graph: checked.report,
      },
      files: BTreeMap::from([(String::from(Self::OUTPUT), bytes)]),
      phases: phases.into_phases(),
    })
  }

  /// The `level.ai` the step replaces, whose identity it keeps while the graph stands; none where the level holds none,
  /// or where it cannot be read.
  fn read_replaced(context: &LevelCompileContext<'_>) -> Option<AiMap> {
    let bytes: &Vec<u8> = context.files.get(Self::OUTPUT)?;

    AiMap::read_from_bytes(bytes.clone())
      .inspect_err(|error| {
        log::warn!(
          "The level's {} is not read, so the compiled AI map does not keep its identity: {error}",
          Self::OUTPUT
        );
      })
      .ok()
  }
}
