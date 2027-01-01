use std::path::Path;
use std::time::Instant;

use xray_level_compiler::{RayBackend, RayTracing};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::compile::compile_plan::CompilePlan;
use crate::compile::compile_run::CompileRun;
use crate::compile::compile_selection::CompileSelection;
use crate::compile::compile_trees::CompileTrees;
use crate::compile::compiled_unit::CompiledUnit;
use crate::compile::gamedata_compile_options::GamedataCompileOptions;
use crate::compile::gamedata_compile_result::GamedataCompileResult;
use crate::compile::gamedata_profile::GamedataProfile;
use crate::compile::incremental_compile::IncrementalCompile;
use crate::compile::settled_unit::SettledUnit;
use crate::level::LevelPacker;
use crate::record::{BuildRecord, BuildUnit};
use crate::rule::AssetRule;
use crate::tree::{AssetTally, AssetTreeWriter, AssetWrite};

/// Compiles a whole rawdata tree into the gamedata the game loads.
pub struct GamedataCompiler;

impl GamedataCompiler {
  /// Compiles by [`Self::compile_opt`] with the default options, which name no tool.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::compile_opt`].
  pub fn compile(rawdata: &Path, gamedata: &Path) -> XrfResult<GamedataCompileResult> {
    Self::compile_opt(rawdata, gamedata, &GamedataCompileOptions::default())
  }

  /// Compiles the tree at `rawdata` into `gamedata`, a new directory or one that an earlier compile wrote. Only files
  /// whose bytes changed are written, and a refused file does not stop the others.
  ///
  /// `options.targets` select the units to build, all of them when none is named. A `release` compile builds every
  /// selected unit, and a `dev` compile leaves one that is up to date. A unit not selected stays as it is, and is
  /// reported as stale when anything it was built from or gave has changed. A compile that only checks builds and
  /// writes nothing.
  ///
  /// A gamedata file that no rawdata file gives is an orphan: reported, or deleted with `options.clean`.
  ///
  /// # Errors
  ///
  /// Returns an error, leaving the gamedata as it was, in any of these cases:
  ///
  /// - No decompile of this or an earlier version wrote `rawdata`.
  /// - `gamedata` has files that no compile wrote, or was compiled with another profile.
  /// - A target names a level that the tree does not have.
  /// - A compile that only checks finds nothing compiled.
  /// - A file cannot be read or staged, or the job is cancelled.
  pub fn compile_opt(
    rawdata: &Path,
    gamedata: &Path,
    options: &GamedataCompileOptions,
  ) -> XrfResult<GamedataCompileResult> {
    let started: Instant = Instant::now();
    let trees: CompileTrees = CompileTrees::open(rawdata, gamedata)?;

    Self::ensure_profile(gamedata, trees.record.as_ref(), options.profile)?;

    if options.check && trees.record.is_none() {
      return Err(XrfError::not_found(format!(
        "{} holds no {}, so nothing was compiled into it",
        format_path(gamedata),
        BuildRecord::FILE_NAME
      )));
    }

    let plan: CompilePlan = CompilePlan::of(&trees.source);
    let tracing: RayTracing = match options.check {
      // A check traces nothing, so it must not start a GPU.
      true => RayTracing::on_cpu(),
      false => RayTracing::new(RayBackend::Auto, options.dxc.clone(), None),
    };
    let run: CompileRun<'_> = CompileRun {
      source: &trees.source,
      plan: &plan,
      incremental: IncrementalCompile {
        record: trees.record.as_ref(),
        source: &trees.source,
        gamedata: &trees.gamedata,
        selection: match options.check {
          true => CompileSelection::nothing(),
          false => CompileSelection::of(&plan, &trees.source, &options.targets)?,
        },
        reuse: options.profile == GamedataProfile::Dev,
      },
      writer: AssetTreeWriter::new(&trees.gamedata)?,
      packer: LevelPacker {
        source: &trees.source,
        profile: options.profile,
        tracing: &tracing,
        job: &options.job,
      },
      started,
    };
    let mut result: GamedataCompileResult = GamedataCompileResult::default();
    let compiled: Vec<SettledUnit<'_>> = run.settle(&mut result)?;
    let mut record: BuildRecord = BuildRecord {
      tool: options.tool.clone(),
      profile: options.profile,
      ..BuildRecord::default()
    };

    result.orphans = run.list_orphans(&compiled);

    for SettledUnit {
      unit: planned,
      key,
      outcome,
      duration,
    } in compiled
    {
      // Levels are timed by part, and a stale unit did no work.
      if planned.rule != AssetRule::Level && !matches!(outcome, CompiledUnit::Stale { .. }) {
        result
          .timings
          .rules
          .entry(planned.rule)
          .or_default()
          .count(&planned.asset, duration);
      }

      let unit: BuildUnit = match outcome {
        CompiledUnit::Built { record: unit, writes } => {
          let tally: &mut AssetTally = result.rules.entry(planned.rule).or_default();

          if planned.rule == AssetRule::GameSpawn
            && writes.contains(&AssetWrite::Written)
            && trees.gamedata.find(&planned.asset).is_some()
          {
            result.replaced_spawns.push(planned.asset.clone());
          }

          for write in writes {
            tally.count(write);
          }

          unit
        }
        CompiledUnit::Current(unit) => {
          result.rules.entry(planned.rule).or_default().current += unit.writes.len();

          unit
        }
        CompiledUnit::Stale { finding, record: unit } => {
          result.stale.push(finding);

          match unit {
            Some(unit) => unit,
            None => continue,
          }
        }
        CompiledUnit::Refused(error) => {
          result.refused.push(error.into());

          continue;
        }
      };

      record.units.insert(key, unit);
    }

    result.refused.extend(plan.refused.iter().cloned());
    result.refused.sort_by(|first, second| first.path.cmp(&second.path));

    if options.check {
      return Ok(result);
    }

    run.writer.publish()?;

    if options.clean {
      for orphan in &result.orphans {
        trees.gamedata.remove(orphan)?;
      }

      result.removed = std::mem::take(&mut result.orphans);
    }

    record.write(gamedata)?;

    Ok(result)
  }

  /// Refuses a gamedata whose `earlier` record names another profile, since one tree would then mix two kinds of level
  /// light.
  fn ensure_profile(gamedata: &Path, earlier: Option<&BuildRecord>, profile: GamedataProfile) -> XrfResult {
    match earlier {
      Some(record) if record.profile != profile => Err(XrfError::invalid(format!(
        "{} was compiled with the profile {}; compile {} into another directory",
        format_path(gamedata),
        record.profile.as_str(),
        profile.as_str()
      ))),
      _ => Ok(()),
    }
  }
}
