use std::path::Path;
use std::time::Instant;

use xrf_error::XrfResult;
use xrf_job::JobHandle;
use xrf_level_compiler::RayTracing;

use crate::compile::compile_plan::CompilePlan;
use crate::compile::compile_run::CompileRun;
use crate::compile::compile_selection::CompileSelection;
use crate::compile::compile_trees::CompileTrees;
use crate::compile::compiled_unit::CompiledUnit;
use crate::compile::gamedata_compile_result::GamedataCompileResult;
use crate::compile::gamedata_compiler::GamedataCompiler;
use crate::compile::gamedata_survey::GamedataSurvey;
use crate::compile::gamedata_survey_row::GamedataSurveyRow;
use crate::compile::incremental_compile::IncrementalCompile;
use crate::compile::settled_unit::SettledUnit;
use crate::level::LevelPacker;
use crate::rule::AssetUnit;
use crate::tree::AssetTreeWriter;

impl GamedataCompiler {
  /// How each unit of the tree at `rawdata` stands against the gamedata at `gamedata`, as a compile would find it,
  /// building and writing nothing: up to date, stale, or never built. A gamedata nothing was compiled into, or none yet,
  /// has every unit unbuilt.
  ///
  /// # Errors
  ///
  /// Returns an error when `rawdata` is no tree a decompile wrote or one of a later version, the directory holds files
  /// no compile wrote, a file cannot be read, or the job is cancelled.
  pub fn survey(rawdata: &Path, gamedata: &Path, job: &JobHandle) -> XrfResult<GamedataSurvey> {
    let trees: CompileTrees = CompileTrees::open(rawdata, gamedata)?;
    let plan: CompilePlan = CompilePlan::of(&trees.source);
    let mut survey: GamedataSurvey = GamedataSurvey {
      profile: trees.record.as_ref().map(|record| record.profile),
      refused: plan.refused.clone(),
      ..GamedataSurvey::default()
    };

    // A gamedata with no record is empty or not there yet, so its every unit is unbuilt; its directory is not made.
    let Some(record) = &trees.record else {
      for planned in plan.list() {
        Self::count(&mut survey, &planned.unit, |row| row.unbuilt += 1);
      }

      return Ok(survey);
    };
    let run: CompileRun<'_> = CompileRun {
      source: &trees.source,
      plan: &plan,
      incremental: IncrementalCompile {
        record: Some(record),
        source: &trees.source,
        gamedata: &trees.gamedata,
        selection: CompileSelection::nothing(),
        reuse: true,
      },
      writer: AssetTreeWriter::new(&trees.gamedata)?,
      // Nothing is selected, so no level is packed: the packer only carries the job.
      packer: LevelPacker {
        source: &trees.source,
        profile: record.profile,
        tracing: &RayTracing::on_cpu(),
        job,
      },
      started: Instant::now(),
    };
    let compiled: Vec<SettledUnit<'_>> = run.settle(&mut GamedataCompileResult::default())?;
    // A level settles as its parts, one after another; it counts once, as its least current part stands.
    let mut units: Vec<(&AssetUnit, &CompiledUnit)> = Vec::with_capacity(compiled.len());

    survey.orphans = run.list_orphans(&compiled);

    for settled in &compiled {
      match units.last_mut() {
        Some((unit, outcome)) if *unit == settled.unit => {
          if Self::rank(&settled.outcome) > Self::rank(outcome) {
            *outcome = &settled.outcome;
          }
        }
        _ => units.push((settled.unit, &settled.outcome)),
      }
    }

    for (unit, outcome) in units {
      Self::count(&mut survey, unit, |row| match outcome {
        CompiledUnit::Current(_) => row.current += 1,
        CompiledUnit::Stale { record: None, .. } => row.unbuilt += 1,
        CompiledUnit::Stale { finding, .. } => {
          row.stale += 1;
          row.first_stale.get_or_insert_with(|| finding.clone());
        }
        // Nothing is built, so nothing is refused but what the plan refused.
        CompiledUnit::Built { .. } | CompiledUnit::Refused(_) => {}
      });
    }

    Ok(survey)
  }

  /// How far from current `outcome` stands: up to date, stale, never built.
  fn rank(outcome: &CompiledUnit) -> u8 {
    match outcome {
      CompiledUnit::Stale { record: None, .. } => 2,
      CompiledUnit::Stale { record: Some(_), .. } => 1,
      CompiledUnit::Current(_) | CompiledUnit::Built { .. } | CompiledUnit::Refused(_) => 0,
    }
  }

  /// Counts `unit` by `apply` in the row of its rule, and in that of its level where it has one.
  fn count(survey: &mut GamedataSurvey, unit: &AssetUnit, apply: impl Fn(&mut GamedataSurveyRow)) {
    apply(survey.kinds.entry(unit.rule).or_default());

    if let Some(level) = unit.find_level() {
      apply(survey.levels.entry(level.file_name().to_owned()).or_default());
    }
  }
}
