use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_job::JobHandle;
use xrf_level::{BuildAimapFile, LevelAiFile, LevelAiGraphVerifier, LevelAiGraphVerifyResult, LevelAiIdentity};
use xrf_report::Status;

use crate::ai::ai_map::AiMap;
use crate::ai::ai_map_compilation::AiMapCompilation;
use crate::ai::ai_map_compiler::AiMapCompiler;
use crate::ai::ai_map_covers::AiMapCovers;
use crate::ai::ai_map_request::AiMapRequest;
use crate::compile::compiler_output::CompilerOutput;
use crate::compile::level_compile_request::LevelCompileRequest;
use crate::compile::level_compile_step_run::LevelCompileStepRun;
use crate::ray::ray_model::RayModel;

/// A compile's AI step, xrAI `-f`'s part: `level.ai` compiled from `build.aimap` by [`AiMapCompiler`] and checked as a
/// graph (`LevelAiGraphVerifier`) before it is written; a node linked to itself refuses the map.
pub(crate) struct AiStep;

impl AiStep {
  /// The step's one output, which it refuses to overwrite unless the request is forced.
  pub(crate) const OUTPUT: &'static str = LevelAiFile::FILE_NAME;

  /// Compiles the request's level's AI map and writes it, answering what the compile and the graph check found.
  ///
  /// # Errors
  ///
  /// Returns an error when an input is unreadable, the shadow materials cannot be loaded (`ShadowMaterials::load`), the
  /// map does not compile or links a node to itself, the backend cannot trace, the job is cancelled, or `level.ai` is
  /// not written; the file is left as it was in each case.
  pub(crate) fn run(request: &LevelCompileRequest, job: &JobHandle) -> XrfResult<LevelCompileStepRun> {
    let level: &Path = &request.level;
    let output: PathBuf = level.join(Self::OUTPUT);
    let aimap: BuildAimapFile = BuildAimapFile::read_from_path(&level.join(BuildAimapFile::FILE_NAME))?;
    // The map already there is what a spawn was last built against, so its identity goes before the one asked for.
    let identity: Option<LevelAiIdentity> = Self::read_replaced(&output)
      .map(|replaced| replaced.get_identity())
      .or(request.ai_identity);
    let model: Option<RayModel> = match request.ai_covers {
      AiMapCovers::None => None,
      AiMapCovers::Full => Some(RayModel::read(request)?),
    };
    let compiled: AiMapCompilation = AiMapCompiler::compile(
      AiMapRequest {
        aimap: &aimap,
        covers: request.ai_covers,
        scene: model.as_ref().map(RayModel::get_scene),
        tracing: request.get_tracing(),
        identity,
      },
      job,
    )?;
    let checked: LevelAiGraphVerifyResult = LevelAiGraphVerifier::verify(
      &compiled.map.file.header,
      &compiled.map.nodes,
      &format_path(&output).to_string(),
    );

    if checked.report.status() == Status::Failed {
      return Err(XrfError::invalid(format!(
        "The compiled AI map fails its graph check, so {} is left as it was: {}",
        format_path(&output),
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

    CompilerOutput::write(&output, &compiled.map.get_bytes()?)?;

    Ok(LevelCompileStepRun::AiMapCompiler {
      covers: request.ai_covers,
      gpu: compiled.gpu,
      guid: compiled.guid,
      stats: checked.stats.unwrap_or_default(),
      graph: checked.report,
    })
  }

  /// The `level.ai` the step replaces, whose identity it keeps while the graph stands; none where there is none, or
  /// where it cannot be read.
  fn read_replaced(path: &Path) -> Option<AiMap> {
    if !path.is_file() {
      return None;
    }

    AiMap::read_from_path(path)
      .inspect_err(|error| {
        log::warn!(
          "{} is not read, so the compiled AI map does not keep its identity: {error}",
          format_path(path)
        );
      })
      .ok()
  }
}
