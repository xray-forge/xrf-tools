use std::path::Path;
use std::time::Instant;

use xray_level_compiler::RayTracing;
use xrf_error::XrfResult;
use xrf_job::JobHandle;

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
  /// Counts the units of `rawdata` that are up to date, stale or never built in `gamedata`, as a compile would find
  /// them. Builds and writes nothing. Every unit is unbuilt when nothing was compiled into the gamedata, or it does not
  /// exist.
  ///
  /// # Errors
  ///
  /// Returns an error when no decompile of this or an earlier version wrote `rawdata`, the gamedata has files that no
  /// compile wrote, a file cannot be read, or the job is cancelled.
  pub fn survey(rawdata: &Path, gamedata: &Path, job: &JobHandle) -> XrfResult<GamedataSurvey> {
    let trees: CompileTrees = CompileTrees::open(rawdata, gamedata)?;
    let plan: CompilePlan = CompilePlan::of(&trees.source);
    let mut survey: GamedataSurvey = GamedataSurvey {
      profile: trees.record.as_ref().map(|record| record.profile),
      refused: plan.refused.clone(),
      ..GamedataSurvey::default()
    };

    // Without a record the gamedata is empty or missing, so every unit is unbuilt. The directory is not created.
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
      // Nothing is selected, so no level is packed and the packer only carries the job.
      packer: LevelPacker {
        source: &trees.source,
        profile: record.profile,
        tracing: &RayTracing::on_cpu(),
        job,
      },
      started: Instant::now(),
    };
    let compiled: Vec<SettledUnit<'_>> = run.settle(&mut GamedataCompileResult::default())?;
    // A level settles as consecutive parts but counts once, as its least current part.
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
        // Nothing is built, so only the plan refuses units.
        CompiledUnit::Built { .. } | CompiledUnit::Refused(_) => {}
      });
    }

    Ok(survey)
  }

  /// Returns the rank of `outcome`: 0 for up to date, 1 for stale, 2 for never built.
  fn rank(outcome: &CompiledUnit) -> u8 {
    match outcome {
      CompiledUnit::Stale { record: None, .. } => 2,
      CompiledUnit::Stale { record: Some(_), .. } => 1,
      CompiledUnit::Current(_) | CompiledUnit::Built { .. } | CompiledUnit::Refused(_) => 0,
    }
  }

  /// Applies `apply` to the row of the unit's rule, and to the row of its level when it has one.
  fn count(survey: &mut GamedataSurvey, unit: &AssetUnit, apply: impl Fn(&mut GamedataSurveyRow)) {
    apply(survey.kinds.entry(unit.rule).or_default());

    if let Some(level) = unit.find_level() {
      apply(survey.levels.entry(level.file_name().to_owned()).or_default());
    }
  }
}
