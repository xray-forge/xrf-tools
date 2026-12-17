use std::path::Path;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_level_compiler::{RayBackend, RayTracing};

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
  /// [`Self::compile_opt`] naming no tool.
  ///
  /// # Errors
  ///
  /// As [`Self::compile_opt`].
  pub fn compile(rawdata: &Path, gamedata: &Path) -> XrfResult<GamedataCompileResult> {
    Self::compile_opt(rawdata, gamedata, &GamedataCompileOptions::default())
  }

  /// Compiles the tree at `rawdata` into `gamedata`, a new directory or one an earlier compile wrote, and writes only
  /// the files whose bytes changed. What is refused keeps no other file from being compiled.
  ///
  /// `options.targets` choose the units built, every one where they name none: one left out stays as the last compile
  /// built it, or is named stale where anything it was built from or gave changed since. A `release` compile builds
  /// every unit chosen; a `dev` one leaves a unit chosen as the last compile built it where nothing changed. A compile
  /// that only checks builds none and writes nothing.
  ///
  /// A file of the gamedata no file of the rawdata gives is an orphan, named, or deleted where `options.clean` asks.
  ///
  /// # Errors
  ///
  /// Returns an error, the gamedata left as it was, when `rawdata` is no tree a decompile wrote or one of a later
  /// version, the directory holds files no compile wrote or was compiled with another profile, a target names no level
  /// of the tree, a compile that only checks finds nothing compiled, a file cannot be read or staged, or the job is
  /// cancelled.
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
      // A check traces nothing, so it starts no GPU.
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
      // A level's parts are timed as its parts, and a unit left stale did nothing to time.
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
        CompiledUnit::Refused(refusal) => {
          result.refused.push(refusal);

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

  /// Refuses a gamedata whose `earlier` record says it was compiled with another profile than `profile`, as levels lit
  /// two ways would stand in one tree.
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
