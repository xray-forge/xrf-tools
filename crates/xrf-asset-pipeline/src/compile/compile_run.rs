use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use xrf_collections::{HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::UnpackedDirectory;
use xrf_job::parallel::prelude::*;
use xrf_job::parallel::{broadcast, join};
use xrf_job::{JobHandle, JobScope};
use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_plan::CompilePlan;
use crate::compile::compile_unit::CompileUnit;
use crate::compile::compiled_unit::CompiledUnit;
use crate::compile::game_spawn_compile::GameSpawnCompile;
use crate::compile::gamedata_compile_result::GamedataCompileResult;
use crate::compile::incremental_compile::IncrementalCompile;
use crate::compile::level_compile::LevelCompile;
use crate::compile::level_part_timing::LevelPartTiming;
use crate::compile::recorded_unit::RecordedUnit;
use crate::compile::settled_level::SettledLevel;
use crate::compile::settled_unit::SettledUnit;
use crate::form::SourceForm;
use crate::level::{LevelPacker, LevelPaths};
use crate::record::{BuildFile, BuildUnit, FileDigest, RecordPath};
use crate::rule::{AssetRefusal, AssetUnit};
use crate::tree::{AssetTree, AssetTreeWriter};

/// One pass over the units of a plan. `incremental` decides whether a unit is built, up to date or stale, and `writer`
/// stages the files. `packer` packs the levels under its own job.
pub(crate) struct CompileRun<'a> {
  pub(crate) source: &'a AssetTree,
  pub(crate) plan: &'a CompilePlan,
  pub(crate) incremental: IncrementalCompile<'a>,
  pub(crate) writer: AssetTreeWriter<'a>,
  pub(crate) packer: LevelPacker<'a>,
  /// Start of the compile, from which the timings of level parts count.
  pub(crate) started: Instant,
}

impl<'a> CompileRun<'a> {
  /// Maximum number of levels compiled at once when the CPU traces their rays.
  const LEVEL_LANES: usize = 2;

  /// Settles every unit of the plan, in the order of [`CompilePlan::list`], with each level settled as its parts.
  ///
  /// Files and levels compile at the same time, as no level reads what a file unit writes. The game spawns follow, as
  /// they are built from the levels. What a level's build left out, and the timing of each part, are added to `result`.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read or staged, or the job is cancelled.
  pub(crate) fn settle(&self, result: &mut GamedataCompileResult) -> XrfResult<Vec<SettledUnit<'a>>> {
    let job: &JobHandle = self.packer.job;
    let scope: JobScope = job.enter("compile", Some(self.plan.count() as u64));
    let (files, levels) = join(
      || {
        xrf_profiler::scope!("compile files");
        self.settle_files(&scope)
      },
      || {
        xrf_profiler::scope!("compile levels");
        self.settle_levels(&scope)
      },
    );
    let mut compiled: Vec<SettledUnit<'a>> = files?;

    for level in levels? {
      compiled.extend(level.units);
      result.incomplete.extend(level.incomplete);
      result.timings.level_parts.extend(level.timings);
    }

    result
      .timings
      .level_parts
      .sort_by_key(|timing: &LevelPartTiming| timing.start);

    let spawns: GameSpawnCompile<'_> = GameSpawnCompile {
      source: self.source,
      writer: &self.writer,
      written: compiled
        .iter()
        .flat_map(|settled| Self::list_writes(&settled.outcome))
        .collect(),
    };

    for spawn in &self.plan.spawns {
      job.check_cancelled()?;
      xrf_profiler::scope!("compile spawn", spawn.unit.asset.as_str());

      let started: Instant = Instant::now();
      let outcome: CompiledUnit = self
        .incremental
        .settle(&RecordedUnit::from(spawn), &spawns.written, || spawns.compile(spawn))?;

      compiled.push(SettledUnit::of(spawn, outcome, started.elapsed()));
      scope.advance();
    }

    Ok(compiled)
  }

  /// Settles each file unit, in the plan's order.
  fn settle_files(&self, scope: &JobScope) -> XrfResult<Vec<SettledUnit<'a>>> {
    let none: HashMap<RecordPath, FileDigest> = HashMap::default();

    self
      .plan
      .units
      .par_iter()
      // A model takes about a thousand times as long as a config, so each file is its own task.
      .with_max_len(1)
      .map(|unit| {
        self.packer.job.check_cancelled()?;

        let started: Instant = Instant::now();
        let outcome: CompiledUnit = self
          .incremental
          .settle(&RecordedUnit::from(unit), &none, || self.compile_unit(unit))?;

        scope.advance();

        Ok(SettledUnit::of(unit, outcome, started.elapsed()))
      })
      .collect()
  }

  /// Settles each level, in the plan's order, in [`Self::get_lanes`] lanes. An error stops its lane, and the others
  /// finish the level they are on.
  fn settle_levels(&self, scope: &JobScope) -> XrfResult<Vec<SettledLevel<'a>>> {
    let compile: LevelCompile<'_> = LevelCompile {
      source: self.source,
      writer: &self.writer,
      plan: self.plan,
      packer: self.packer,
      incremental: &self.incremental,
      started: self.started,
    };
    let levels: &'a [CompileUnit] = &self.plan.levels;

    Self::settle_in_lanes(levels.len(), self.get_lanes(), |index| {
      self.packer.job.check_cancelled()?;

      let level: XrfResult<SettledLevel<'a>> = compile.settle(&levels[index]);

      scope.advance();

      level
    })
  }

  /// Calls `settle` for each index below `count` and returns the results in order. Each of `lanes` lanes takes the next
  /// free index. After the first error no lane takes another index, and the error is returned once the running ones
  /// end.
  ///
  /// A lane is a broadcast job on one of the pool's first `lanes` workers, or on all of a smaller pool. A worker runs
  /// only its own broadcast job, so a lane waiting on nested work never starts another lane, which would stall it until
  /// that lane ended.
  pub(crate) fn settle_in_lanes<T: Send>(
    count: usize,
    lanes: usize,
    settle: impl Fn(usize) -> XrfResult<T> + Sync,
  ) -> XrfResult<Vec<T>> {
    let next: AtomicUsize = AtomicUsize::new(0);
    let failed: AtomicBool = AtomicBool::new(false);
    let settled: Vec<Mutex<Option<XrfResult<T>>>> = (0..count).map(|_| Mutex::new(None)).collect();

    broadcast(|context| {
      if context.index() >= lanes {
        return;
      }

      while !failed.load(Ordering::Acquire) {
        let index: usize = next.fetch_add(1, Ordering::Relaxed);

        if index >= count {
          break;
        }

        let outcome: XrfResult<T> = settle(index);

        if outcome.is_err() {
          failed.store(true, Ordering::Release);
        }

        *settled[index].lock().unwrap_or_else(PoisonError::into_inner) = Some(outcome);
      }
    });

    // Indices are taken in order, so an untaken one always comes after the first error.
    let mut done: Vec<T> = Vec::with_capacity(count);

    for slot in settled {
      match slot.into_inner().unwrap_or_else(PoisonError::into_inner) {
        Some(outcome) => done.push(outcome?),
        None => break,
      }
    }

    match done.len() == count {
      true => Ok(done),
      false => Err(XrfError::internal("The lanes stopped before every index was settled")),
    }
  }

  /// Returns the number of levels compiled at once. On the CPU it is two: one level leaves some threads idle, and each
  /// level keeps its scene in memory. On a GPU it is one, since two bakes would share the GPU and its memory.
  fn get_lanes(&self) -> usize {
    match self.plan.levels.len() < 2 || self.packer.tracing.is_on_gpu() {
      true => 1,
      false => Self::LEVEL_LANES,
    }
  }

  /// Lists the gamedata files that no unit of the plan gives, from the settled units in `compiled`. Files that an
  /// earlier build of a refused or stale unit wrote are not orphans.
  pub(crate) fn list_orphans(&self, compiled: &[SettledUnit<'_>]) -> Vec<XrayLogicalPath> {
    let mut spoken: HashSet<XrayLogicalPath> = HashSet::default();
    let mut unsettled: HashSet<&XrayLogicalPath> = self.plan.refused.iter().map(|refusal| &refusal.path).collect();

    for settled in compiled {
      if matches!(settled.outcome, CompiledUnit::Stale { .. } | CompiledUnit::Refused(_)) {
        unsettled.insert(&settled.unit.asset);
      }

      spoken.extend(
        Self::list_writes(&settled.outcome)
          .iter()
          .map(|(path, _)| XrayLogicalPath::from(path)),
      );
    }

    self
      .incremental
      .gamedata
      .list_files()
      .into_iter()
      .filter(|path| {
        !self.plan.assets.contains(path)
          && !spoken.contains(path)
          && !LevelPaths::find_of_gamedata(path).is_some_and(|level| unsettled.contains(&level))
      })
      .cloned()
      .collect()
  }

  /// Lists the files `compiled` gave the gamedata; for a stale unit, the files of its last build.
  fn list_writes(compiled: &CompiledUnit) -> Vec<(RecordPath, FileDigest)> {
    compiled.find_record().map_or_else(Vec::new, |record| {
      record
        .writes
        .iter()
        .map(|file| (file.path.clone(), file.digest))
        .collect()
    })
  }

  /// Compiles the files of `planned` into one file and writes it. A unit its rule cannot compile is refused.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read or staged.
  fn compile_unit(&self, planned: &CompileUnit) -> XrfResult<CompiledUnit> {
    let unit: &AssetUnit = &planned.unit;
    let form: Option<&dyn SourceForm> = unit.rule.get_source_form();
    let path: XrayLogicalPath = match form {
      Some(form) => form.get_directory(&unit.asset)?,
      None => unit.asset.clone(),
    };
    let mut directory: UnpackedDirectory = UnpackedDirectory::new(path.to_host_relative_path());
    let mut reads: Vec<BuildFile> = Vec::with_capacity(planned.files.len());

    for path in &planned.files {
      let bytes: Vec<u8> = self.source.read_listed(path)?;

      reads.push(BuildFile {
        path: RecordPath::from(path),
        digest: FileDigest::of(&bytes),
      });
      directory.insert(path.file_name(), bytes);
    }

    let bytes: Vec<u8> = match form {
      Some(form) => match form.pack(&unit.asset, &directory) {
        Ok(bytes) => bytes,
        Err(error) => {
          return Ok(CompiledUnit::Refused(AssetRefusal::new(&unit.asset, error.to_string())));
        }
      },
      None => directory
        .into_files()
        .into_values()
        .next()
        .ok_or_else(|| XrfError::internal(format!("{unit} was planned with no file")))?,
    };

    Ok(CompiledUnit::Built {
      writes: vec![self.writer.write(&unit.asset, &bytes)?],
      record: BuildUnit {
        version: unit.rule.get_version(),
        reads,
        uses: Vec::new(),
        writes: vec![BuildFile {
          path: RecordPath::from(&unit.asset),
          digest: FileDigest::of(&bytes),
        }],
        gives: Vec::new(),
      },
    })
  }
}
