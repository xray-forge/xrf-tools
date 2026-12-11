use xrf_collections::{HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::UnpackedDirectory;
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope};
use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_plan::CompilePlan;
use crate::compile::compile_unit::CompileUnit;
use crate::compile::compiled_unit::CompiledUnit;
use crate::compile::game_spawn_compile::GameSpawnCompile;
use crate::compile::incremental_compile::IncrementalCompile;
use crate::compile::level_compile::LevelCompile;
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
}

impl CompileRun<'_> {
  /// What became of each unit of the plan, in the order of [`CompilePlan::list`]: the files, then the levels, then the
  /// spawns built from them. What a level's build left out of it is added to `incomplete`.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read or staged, or the job is cancelled.
  pub(crate) fn settle(&self, incomplete: &mut Vec<AssetRefusal>) -> XrfResult<Vec<CompiledUnit>> {
    let none: HashMap<RecordPath, FileDigest> = HashMap::default();
    let job: &JobHandle = self.packer.job;
    let scope: JobScope = job.enter("compile", Some(self.plan.count() as u64));
    let mut compiled: Vec<CompiledUnit> = self
      .plan
      .units
      .par_iter()
      // A model takes a thousand times what a configuration does, so each file is a share of its own.
      .with_max_len(1)
      .map(|unit| {
        job.check_cancelled()?;

        let outcome: CompiledUnit = self
          .incremental
          .settle(unit, &none, &none, || self.compile_unit(unit))?;

        scope.advance();

        Ok(outcome)
      })
      .collect::<XrfResult<_>>()?;
    let levels: LevelCompile<'_> = LevelCompile {
      source: self.source,
      writer: &self.writer,
      plan: self.plan,
      packer: self.packer,
      digests: compiled.iter().flat_map(Self::list_reads).collect(),
    };

    // One at a time: a level's compile runs on every thread itself, and on the one GPU.
    for level in &self.plan.levels {
      job.check_cancelled()?;
      compiled.push(
        self
          .incremental
          .settle(level, &levels.digests, &none, || levels.compile(level, incomplete))?,
      );
      scope.advance();
    }

    let spawns: GameSpawnCompile<'_> = GameSpawnCompile {
      source: self.source,
      writer: &self.writer,
      written: compiled.iter().flat_map(Self::list_writes).collect(),
    };

    for spawn in &self.plan.spawns {
      job.check_cancelled()?;
      compiled.push(
        self
          .incremental
          .settle(spawn, &none, &spawns.written, || spawns.compile(spawn))?,
      );
      scope.advance();
    }

    Ok(compiled)
  }

  /// The files of the gamedata no unit of the plan speaks for, `compiled` being what became of each. A unit refused or
  /// stale speaks for what an earlier build of it left too: the refusal settles it, or it is still the unit's own.
  pub(crate) fn list_orphans(&self, compiled: &[CompiledUnit]) -> Vec<XrayLogicalPath> {
    let mut spoken: HashSet<XrayLogicalPath> = HashSet::default();
    let mut unsettled: HashSet<&XrayLogicalPath> = self.plan.refused.iter().map(|refusal| &refusal.path).collect();

    for (planned, outcome) in self.plan.list().zip(compiled) {
      if matches!(outcome, CompiledUnit::Stale { .. } | CompiledUnit::Refused(_)) {
        unsettled.insert(&planned.unit.asset);
      }

      spoken.extend(
        Self::list_writes(outcome)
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

  /// What `compiled` was built from.
  fn list_reads(compiled: &CompiledUnit) -> Vec<(RecordPath, FileDigest)> {
    match compiled {
      CompiledUnit::Built { record, .. } | CompiledUnit::Current(record) => record
        .reads
        .iter()
        .map(|file| (file.path.clone(), file.sha256))
        .collect(),
      // A stale unit's record names what it was built from then, not what the tree holds now.
      CompiledUnit::Stale { .. } | CompiledUnit::Refused(_) => Vec::new(),
    }
  }

  /// What `compiled` gave, a stale unit what it gave last.
  fn list_writes(compiled: &CompiledUnit) -> Vec<(RecordPath, FileDigest)> {
    match compiled {
      CompiledUnit::Built { record, .. }
      | CompiledUnit::Current(record)
      | CompiledUnit::Stale {
        record: Some(record), ..
      } => record
        .writes
        .iter()
        .map(|file| (file.path.clone(), file.sha256))
        .collect(),
      CompiledUnit::Stale { record: None, .. } | CompiledUnit::Refused(_) => Vec::new(),
    }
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
      },
    })
  }
}
