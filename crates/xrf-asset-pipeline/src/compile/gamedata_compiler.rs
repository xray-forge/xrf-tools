use std::path::Path;

use xrf_collections::{HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{UnpackedDirectory, format_path};
use xrf_job::JobScope;
use xrf_job::parallel::prelude::*;
use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_plan::CompilePlan;
use crate::compile::compile_unit::CompileUnit;
use crate::compile::compiled_unit::CompiledUnit;
use crate::compile::earlier_build::EarlierBuild;
use crate::compile::game_spawn_compile::GameSpawnCompile;
use crate::compile::gamedata_compile_options::GamedataCompileOptions;
use crate::compile::gamedata_compile_result::GamedataCompileResult;
use crate::compile::gamedata_profile::GamedataProfile;
use crate::compile::level_compile::LevelCompile;
use crate::form::SourceForm;
use crate::level::{LevelPacker, LevelPaths};
use crate::record::{BuildFile, BuildRecord, BuildUnit, FileDigest, RawdataRecord, RecordPath};
use crate::rule::{AssetRefusal, AssetUnit};
use crate::tree::{AssetTally, AssetTree, AssetTreeWriter};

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

  /// Compiles every file of the tree at `rawdata` into `gamedata`, a new directory or one an earlier compile wrote, and
  /// writes only the files whose bytes changed. What is refused keeps no other file from being compiled.
  ///
  /// A file of the gamedata no file of the rawdata gives is an orphan, named, or deleted where `options.clean` asks.
  ///
  /// A `release` compile builds every unit. A `dev` one leaves a unit as the earlier compile built it where its rule
  /// version, every file it read or used and every file it wrote are as that compile recorded them.
  ///
  /// # Errors
  ///
  /// Returns an error, the gamedata left as it was, when `rawdata` is no tree a decompile wrote or one of a later
  /// version, the directory holds files no compile wrote or was compiled with another profile, a file cannot be read or
  /// staged, or the job is cancelled.
  pub fn compile_opt(
    rawdata: &Path,
    gamedata: &Path,
    options: &GamedataCompileOptions,
  ) -> XrfResult<GamedataCompileResult> {
    AssetTree::ensure_apart(rawdata, gamedata)?;

    // Nothing of the record is an input: it tells a tree of rawdata, in a form this version knows, from any other
    // directory.
    if RawdataRecord::read(rawdata)?.is_none() {
      return Err(XrfError::not_found(format!(
        "{} holds no {}, so it is no rawdata a decompile wrote",
        format_path(rawdata),
        RawdataRecord::FILE_NAME
      )));
    }

    let source: AssetTree = AssetTree::open(rawdata)?;
    let tree: AssetTree = AssetTree::open_destination(gamedata, BuildRecord::FILE_NAME)?;
    let earlier: Option<BuildRecord> = BuildRecord::read(gamedata)?;

    Self::ensure_profile(gamedata, earlier.as_ref(), options.profile)?;

    let earlier: EarlierBuild<'_> = EarlierBuild::new(
      earlier.filter(|_| options.profile == GamedataProfile::Dev),
      &source,
      &tree,
    );
    let none: HashMap<RecordPath, FileDigest> = HashMap::default();
    let plan: CompilePlan = CompilePlan::of(&source);
    let writer: AssetTreeWriter<'_> = AssetTreeWriter::new(&tree)?;
    let scope: JobScope = options.job.enter("compile", Some(plan.count() as u64));
    let mut compiled: Vec<CompiledUnit> = plan
      .units
      .par_iter()
      // A model takes a thousand times what a configuration does, so each file is a share of its own.
      .with_max_len(1)
      .map(|unit| {
        options.job.check_cancelled()?;

        let outcome: CompiledUnit = match earlier.find_current(unit, &none, &none)? {
          Some(current) => CompiledUnit::Current(current),
          None => Self::compile_unit(&source, &writer, unit)?,
        };

        scope.advance();

        Ok(outcome)
      })
      .collect::<XrfResult<_>>()?;
    let mut result: GamedataCompileResult = GamedataCompileResult::default();
    let levels: LevelCompile<'_> = LevelCompile {
      source: &source,
      writer: &writer,
      plan: &plan,
      packer: LevelPacker {
        source: &source,
        profile: options.profile,
        dxc: options.dxc.as_deref(),
        job: &options.job,
      },
      digests: compiled.iter().flat_map(Self::list_reads).collect(),
    };

    // One at a time: a level's compile runs on every thread itself, and on the one GPU.
    for level in &plan.levels {
      options.job.check_cancelled()?;
      compiled.push(match earlier.find_current(level, &levels.digests, &none)? {
        Some(current) => CompiledUnit::Current(current),
        None => levels.compile(level, &mut result.incomplete)?,
      });
      scope.advance();
    }

    let spawns: GameSpawnCompile<'_> = GameSpawnCompile {
      source: &source,
      writer: &writer,
      written: compiled.iter().flat_map(Self::list_writes).collect(),
    };

    for spawn in &plan.spawns {
      options.job.check_cancelled()?;
      compiled.push(match earlier.find_current(spawn, &none, &spawns.written)? {
        Some(current) => CompiledUnit::Current(current),
        None => spawns.compile(spawn)?,
      });
      scope.advance();
    }

    drop(scope);

    let mut record: BuildRecord = BuildRecord {
      tool: options.tool.clone(),
      profile: options.profile,
      ..BuildRecord::default()
    };
    // What the tree speaks for: a refused unit too, as the refusal settles what an earlier build of it left.
    let mut spoken: HashSet<XrayLogicalPath> = HashSet::default();
    let mut refused: HashSet<&XrayLogicalPath> = plan.refused.iter().map(|refusal| &refusal.path).collect();

    for (planned, outcome) in plan.list().zip(compiled) {
      match outcome {
        CompiledUnit::Built { record: unit, writes } => {
          let tally: &mut AssetTally = result.rules.entry(planned.unit.rule).or_default();

          for write in writes {
            tally.count(write);
          }

          spoken.extend(unit.writes.iter().map(|file| XrayLogicalPath::from(&file.path)));
          record.units.insert(planned.unit.to_string(), unit);
        }
        CompiledUnit::Current(unit) => {
          result.rules.entry(planned.unit.rule).or_default().current += unit.writes.len();
          spoken.extend(unit.writes.iter().map(|file| XrayLogicalPath::from(&file.path)));
          record.units.insert(planned.unit.to_string(), unit);
        }
        CompiledUnit::Refused(refusal) => {
          refused.insert(&planned.unit.asset);
          result.refused.push(refusal);
        }
      }
    }

    result.orphans = tree
      .list_files()
      .into_iter()
      .filter(|path| {
        !plan.assets.contains(path)
          && !spoken.contains(path)
          && !LevelPaths::find_of_gamedata(path).is_some_and(|level| refused.contains(&level))
      })
      .cloned()
      .collect();
    drop(refused);
    result.refused.extend(plan.refused);
    result.refused.sort_by(|first, second| first.path.cmp(&second.path));

    writer.publish()?;

    if options.clean {
      for orphan in &result.orphans {
        tree.remove(orphan)?;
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

  /// What `compiled` was built from.
  fn list_reads(compiled: &CompiledUnit) -> Vec<(RecordPath, FileDigest)> {
    match compiled {
      CompiledUnit::Built { record, .. } | CompiledUnit::Current(record) => record
        .reads
        .iter()
        .map(|file| (file.path.clone(), file.sha256))
        .collect(),
      CompiledUnit::Refused(_) => Vec::new(),
    }
  }

  /// What `compiled` gave.
  fn list_writes(compiled: &CompiledUnit) -> Vec<(RecordPath, FileDigest)> {
    match compiled {
      CompiledUnit::Built { record, .. } | CompiledUnit::Current(record) => record
        .writes
        .iter()
        .map(|file| (file.path.clone(), file.sha256))
        .collect(),
      CompiledUnit::Refused(_) => Vec::new(),
    }
  }

  /// Reads the files of `planned`, and writes the one they give.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read or staged; what its rule does not compile is refused.
  fn compile_unit(source: &AssetTree, writer: &AssetTreeWriter<'_>, planned: &CompileUnit) -> XrfResult<CompiledUnit> {
    let unit: &AssetUnit = &planned.unit;
    let form: Option<&dyn SourceForm> = unit.rule.get_source_form();
    let path: XrayLogicalPath = match form {
      Some(form) => form.get_directory(&unit.asset)?,
      None => unit.asset.clone(),
    };
    let mut directory: UnpackedDirectory = UnpackedDirectory::new(path.to_host_relative_path());
    let mut reads: Vec<BuildFile> = Vec::with_capacity(planned.files.len());

    for path in &planned.files {
      let bytes: Vec<u8> = source.read_listed(path)?;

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
      writes: vec![writer.write(&unit.asset, &bytes)?],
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
