use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::FileSource;
use xrf_job::{JobHandle, JobScope, JobSpan};
use xrf_level::{BuildCformFile, BuildPrjFile, LevelLightsFile};
use xrf_shaders::ShaderCompilerFile;

use crate::ai::ai_step::AiStep;
use crate::compile::level_compilation::LevelCompilation;
use crate::compile::level_compile_context::LevelCompileContext;
use crate::compile::level_compile_plan::LevelCompilePlan;
use crate::compile::level_compile_report::LevelCompileReport;
use crate::compile::level_compile_settings::LevelCompileSettings;
use crate::compile::level_compile_sources::LevelCompileSources;
use crate::compile::level_compile_step::LevelCompileStep;
use crate::compile::level_compile_step_output::LevelCompileStepOutput;
use crate::compile::level_compile_step_report::LevelCompileStepReport;
use crate::compile::level_compile_step_run::LevelCompileStepRun;
use crate::detail::detail_step::DetailStep;
use crate::geometry::level::geometry_step::GeometryStep;
use crate::geometry::level::geometry_step_run::GeometryStepRun;
use crate::input::compiler_texture::CompilerTexture;
use crate::input::compiler_textures::CompilerTextures;
use crate::light::bake::light_bake::LightBake;
use crate::ray::ray_tracing::RayTracing;

/// Compiles a level from the files `level build` makes, step by step ([`LevelCompileStep`]), in this process: from
/// files in memory ([`Self::compile_sources`]), or from a level's directory into it (`compile`).
///
/// Every step's inputs are checked before any runs, so a missing file stops the compile at once rather than an hour in.
/// The geometry step bakes the light in its own pass where the light step runs; the light step only reports that bake.
pub struct LevelCompiler;

impl LevelCompiler {
  /// What a job reports a compile under: its steps, each named as its detail.
  pub(crate) const PROGRESS_STEPS: &'static str = "steps";

  /// The files the geometry step writes that later steps read, so a compile running it needs none of them given.
  const GEOMETRY_INPUTS: [&'static str; 2] = [BuildCformFile::FILE_NAME, LevelLightsFile::FILE_NAME];

  /// Runs `settings`' steps on the level `sources` holds, and answers the files they write, each touching no
  /// directory: what a step reads beyond the level's files it reads from `sources`' textures, so the files it was
  /// compiled from are known by construction. `on_ray_model` takes `build.cform`'s bytes as soon as the geometry step
  /// makes them, long before it ends, so a compile of the AI map alone may start on them beside this one.
  ///
  /// # Errors
  ///
  /// Returns an error before any step runs when the light step is asked for without the geometry step, a step's input
  /// or `shaders_xrlc.xr` is not given, or a texture lacks its `.thm` where a step reads textures; later, when a step
  /// fails or the job is cancelled.
  pub fn compile_sources(
    sources: LevelCompileSources<'_>,
    settings: &LevelCompileSettings<'_>,
    job: &JobHandle,
    on_ray_model: impl FnMut(&[u8]),
  ) -> XrfResult<LevelCompilation> {
    let plan: LevelCompilePlan = Self::plan(&sources, settings)?;

    Self::run(plan, sources, settings, job, on_ray_model, |_, _| Ok(()))
  }

  /// `steps`, each once in the order a compile runs them; every step when none is given.
  pub(crate) fn get_steps(steps: &[LevelCompileStep]) -> Vec<LevelCompileStep> {
    LevelCompileStep::ALL
      .into_iter()
      .filter(|step| steps.is_empty() || steps.contains(step))
      .collect()
  }

  /// Whether a compile of `steps` writes the file at `path` in the level's directory, `/` between directories, where
  /// the level lights the textures `implicit` by maps of their own.
  pub fn is_output(path: &str, steps: &[LevelCompileStep], implicit: &[String]) -> bool {
    let is_map = |name: &String| {
      GeometryStep::get_implicit_textures(name)
        .iter()
        .any(|map| format!("{}.dds", map.replace('\\', "/")) == path)
    };

    steps.iter().any(|step| match step {
      LevelCompileStep::Geometry => {
        GeometryStep::OUTPUTS.contains(&path)
          || path.starts_with(GeometryStep::LIGHTMAP_FAMILY)
          || implicit.iter().any(is_map)
      }
      LevelCompileStep::Light => false,
      LevelCompileStep::Details => path == DetailStep::OUTPUT,
      LevelCompileStep::Ai => path == AiStep::OUTPUT,
    })
  }

  /// The checks of [`Self::compile_sources`] on `sources`, with `build.prj` read where a step reads it.
  ///
  /// # Errors
  ///
  /// Returns an error where [`Self::compile_sources`] refuses before running a step, or `build.prj` does not read.
  pub(crate) fn plan(
    sources: &LevelCompileSources<'_>,
    settings: &LevelCompileSettings<'_>,
  ) -> XrfResult<LevelCompilePlan> {
    let steps: Vec<LevelCompileStep> = Self::get_steps(settings.steps);

    Self::check_companions(&steps)?;

    for step in &steps {
      for input in step.get_inputs(settings.ai_covers) {
        if !Self::is_written_before(&steps, *step, input) && !sources.files.contains_key(*input) {
          return Err(XrfError::not_found(format!(
            "The {} step needs {input}, which the level {} does not hold",
            step.get_name(),
            sources.level
          )));
        }
      }
    }

    if let Some(step) = steps.iter().find(|step| step.is_reading_library(settings.ai_covers))
      && sources.compiler_shaders.is_none()
    {
      return Err(XrfError::not_found(format!(
        "The {} step needs {}, which is not given",
        step.get_name(),
        ShaderCompilerFile::FILE_NAME
      )));
    }

    let project: Option<BuildPrjFile> = match sources.files.get(BuildPrjFile::FILE_NAME) {
      Some(bytes) if steps.iter().any(|step| step.is_reading_textures(settings.ai_covers)) => {
        Some(BuildPrjFile::read_from_bytes(bytes.clone())?)
      }
      _ => None,
    };

    if let Some(project) = &project {
      Self::check_textures(project, sources.textures)?;
    }

    Ok(LevelCompilePlan { steps, project })
  }

  /// Runs `plan` on the level `sources` holds, handing `build.cform` to `on_ray_model` as [`Self::compile_sources`] does
  /// and each step's files to `on_step` once it has run, and answers every file the steps wrote.
  ///
  /// # Errors
  ///
  /// Returns an error when `shaders_xrlc.xr` does not read, a step fails, `on_step` fails or the job is cancelled.
  pub(crate) fn run(
    plan: LevelCompilePlan,
    sources: LevelCompileSources<'_>,
    settings: &LevelCompileSettings<'_>,
    job: &JobHandle,
    mut on_ray_model: impl FnMut(&[u8]),
    mut on_step: impl FnMut(LevelCompileStep, &BTreeMap<String, Vec<u8>>) -> XrfResult,
  ) -> XrfResult<LevelCompilation> {
    let LevelCompilePlan { steps, project } = plan;
    let LevelCompileSources {
      level,
      mut files,
      compiler_shaders,
      textures,
    } = sources;
    let library: Option<ShaderCompilerFile> = match compiler_shaders {
      Some(bytes) if steps.iter().any(|step| step.is_reading_library(settings.ai_covers)) => {
        Some(ShaderCompilerFile::read_from_bytes(bytes)?)
      }
      _ => None,
    };
    let light: Option<&RayTracing> = steps.contains(&LevelCompileStep::Light).then_some(settings.tracing);
    let scope: JobScope = job.enter(Self::PROGRESS_STEPS, Some(steps.len() as u64));
    let mut reports: Vec<LevelCompileStepReport> = Vec::with_capacity(steps.len());
    let mut written: BTreeSet<String> = BTreeSet::new();
    let mut baked: Option<LightBake> = None;

    for step in &steps {
      job.check_cancelled()?;
      job.set_detail(Some(String::from(step.get_name())));

      let context: LevelCompileContext<'_> = LevelCompileContext {
        files: &files,
        project: project.as_ref(),
        library: library.as_ref(),
        textures,
        settings,
      };

      xrf_profiler::scope!("level compile step", step.get_name());

      let started: Instant = Instant::now();
      let step_job: JobHandle = job.recording_spans();
      let (duration, output, phases): (Duration, LevelCompileStepOutput, Vec<JobSpan>) = match step {
        LevelCompileStep::Geometry => {
          let GeometryStepRun { output, bake } = GeometryStep::run(&context, &step_job, light, &mut on_ray_model)?;
          // The bake ran within the geometry's compile; its time is the light step's.
          let light: Duration = bake.as_ref().map_or(Duration::ZERO, |bake| bake.duration);

          baked = bake;

          (started.elapsed().saturating_sub(light), output, step_job.take_spans())
        }
        LevelCompileStep::Light => {
          let bake: LightBake = baked
            .take()
            .ok_or_else(|| XrfError::internal("The light step ran with no light baked"))?;

          (
            bake.duration,
            LevelCompileStepOutput {
              run: LevelCompileStepRun::LightBaker {
                stats: bake.stats,
                traced_on: bake.traced_on,
              },
              files: BTreeMap::new(),
            },
            bake.phases,
          )
        }
        LevelCompileStep::Details => {
          let output: LevelCompileStepOutput = DetailStep::run(&context, &step_job)?;

          (started.elapsed(), output, step_job.take_spans())
        }
        LevelCompileStep::Ai => {
          let output: LevelCompileStepOutput = AiStep::run(&context, &step_job)?;

          (started.elapsed(), output, step_job.take_spans())
        }
      };

      on_step(*step, &output.files)?;
      written.extend(output.files.keys().cloned());
      files.extend(output.files);
      reports.push(LevelCompileStepReport {
        step: *step,
        duration,
        run: output.run,
        phases,
      });
      scope.advance();
    }

    files.retain(|name, _| written.contains(name));

    Ok(LevelCompilation {
      files,
      report: LevelCompileReport { level, steps: reports },
    })
  }

  /// Whether every step of `steps` runs with the step it needs in the same compile.
  pub(crate) fn check_companions(steps: &[LevelCompileStep]) -> XrfResult {
    match steps.iter().find(|step| {
      step
        .get_companion()
        .is_some_and(|companion| !steps.contains(&companion))
    }) {
      Some(step) => Err(XrfError::invalid(format!(
        "The {} step runs only with the {} step, in the same compile",
        step.get_name(),
        step.get_companion().map_or("", LevelCompileStep::get_name)
      ))),
      None => Ok(()),
    }
  }

  /// Whether a compile of `steps` writes `input` before `step` reads it: what the geometry step leaves for later steps.
  pub(crate) fn is_written_before(steps: &[LevelCompileStep], step: LevelCompileStep, input: &str) -> bool {
    step != LevelCompileStep::Geometry
      && steps.contains(&LevelCompileStep::Geometry)
      && Self::GEOMETRY_INPUTS.contains(&input)
  }

  /// Whether every texture of `project` has the `.thm` the compilers assert on in `textures`.
  pub(crate) fn check_textures(project: &BuildPrjFile, textures: &dyn FileSource) -> XrfResult {
    let mut missing: Vec<String> = Vec::new();

    for name in CompilerTexture::list_names(project) {
      if CompilerTextures::read(textures, &name, "thm")?.is_none() {
        missing.push(name);
      }
    }

    match missing.as_slice() {
      [] => Ok(()),
      [first, ..] => Err(XrfError::not_found(format!(
        "{} of the textures build.prj names have no .thm in {}, which the compilers need, such as {first}",
        missing.len(),
        textures.describe()
      ))),
    }
  }
}
