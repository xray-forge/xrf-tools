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

/// One pass over a plan's units, each built, left up to date or named stale as `incremental` decides, every file it
/// writes staged in `writer`, its levels packed by `packer` under the packer's job.
pub(crate) struct CompileRun<'a> {
  pub(crate) source: &'a AssetTree,
  pub(crate) plan: &'a CompilePlan,
  pub(crate) incremental: IncrementalCompile<'a>,
  pub(crate) writer: AssetTreeWriter<'a>,
  pub(crate) packer: LevelPacker<'a>,
  /// When the compile started, which the timings of its levels' parts count from.
  pub(crate) started: Instant,
}

impl<'a> CompileRun<'a> {
  /// The most levels compiling at once where the CPU traces their rays.
  const LEVEL_LANES: usize = 2;

  /// What became of each unit of the plan, in the order of [`CompilePlan::list`] but for each level, which settles as
  /// its parts. The files and the levels compile at once, as no level reads what a file unit writes; the spawns follow,
  /// as each is built from its levels. What a level's build left out of it is added to `result`'s incomplete, and when
  /// each level's part settled to its timings.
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

  /// What became of each file unit, in the plan's order.
  fn settle_files(&self, scope: &JobScope) -> XrfResult<Vec<SettledUnit<'a>>> {
    let none: HashMap<RecordPath, FileDigest> = HashMap::default();

    self
      .plan
      .units
      .par_iter()
      // A model takes a thousand times what a configuration does, so each file is a share of its own.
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

  /// What became of each level, in the plan's order, compiled in [`Self::get_lanes`] lanes that each take the next
  /// level not yet started. A lane's error stops it; the others finish the level they are on.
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

  /// `settle` of each index below `count`, in order, called from `lanes` lanes at once that each take the next index
  /// not yet taken. The first error stops every lane from taking another, and is returned once those running end.
  ///
  /// Each lane is the broadcast job of one worker of the pool, the first `lanes` of them, or all where the pool has
  /// fewer. A worker takes only its own broadcast job, so a lane never runs inside another while that one waits on its
  /// nested work, as a lane taken from a worker's queue could, leaving the first stalled until the second ran out.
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

    // Indices are taken in order, so one never taken follows an error, and the first error comes before it.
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

  /// How many levels compile at once: one level leaves some threads idle, and a second fills them. Each holds its scene
  /// in memory, so no more than two; and one where a GPU traces the rays, as two lights would share that GPU and its
  /// memory.
  fn get_lanes(&self) -> usize {
    match self.plan.levels.len() < 2 || self.packer.get_tracing().find_gpu().is_some() {
      true => 1,
      false => Self::LEVEL_LANES,
    }
  }

  /// The files of the gamedata no unit of the plan speaks for, `compiled` being what became of each. A unit refused or
  /// stale speaks for what an earlier build of it left too: the refusal settles it, or it is still the unit's own.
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

  /// What `compiled` gave the gamedata, a stale unit what it gave last.
  fn list_writes(compiled: &CompiledUnit) -> Vec<(RecordPath, FileDigest)> {
    compiled.find_record().map_or_else(Vec::new, |record| {
      record
        .writes
        .iter()
        .map(|file| (file.path.clone(), file.sha256))
        .collect()
    })
  }

  /// Reads the files of `planned`, and writes the one they give.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read or staged; what its rule does not compile is refused.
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
        sha256: FileDigest::of(&bytes),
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
          sha256: FileDigest::of(&bytes),
        }],
        gives: Vec::new(),
      },
    })
  }
}
