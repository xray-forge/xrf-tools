use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{UnpackedDirectory, format_path};
use xrf_job::JobScope;
use xrf_job::parallel::prelude::*;
use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_plan::CompilePlan;
use crate::compile::compile_unit::CompileUnit;
use crate::compile::compiled_unit::CompiledUnit;
use crate::compile::gamedata_compile_options::GamedataCompileOptions;
use crate::compile::gamedata_compile_result::GamedataCompileResult;
use crate::form::SourceForm;
use crate::record::{BuildFile, BuildRecord, BuildUnit, FileDigest, RawdataRecord, RecordPath};
use crate::rule::{AssetRefusal, AssetUnit};
use crate::tree::{AssetTree, AssetTreeWriter};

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
  /// # Errors
  ///
  /// Returns an error, the gamedata left as it was, when `rawdata` is no tree a decompile wrote or one of a later
  /// version, the directory holds files no compile wrote, a file cannot be read or staged, or the job is cancelled.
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
    let plan: CompilePlan = CompilePlan::of(&source);
    let writer: AssetTreeWriter<'_> = AssetTreeWriter::new(&tree)?;
    let scope: JobScope = options.job.enter("compile", Some(plan.units.len() as u64));
    let compiled: Vec<CompiledUnit> = plan
      .units
      .par_iter()
      // A model takes a thousand times what a configuration does, so each file is a share of its own.
      .with_max_len(1)
      .map(|unit| {
        options.job.check_cancelled()?;

        let outcome: CompiledUnit = Self::compile_unit(&source, &writer, unit)?;

        scope.advance();

        Ok(outcome)
      })
      .collect::<XrfResult<_>>()?;

    drop(scope);

    let mut record: BuildRecord = BuildRecord {
      tool: options.tool.clone(),
      ..BuildRecord::default()
    };
    let mut result: GamedataCompileResult = GamedataCompileResult {
      refused: plan.refused,
      orphans: tree
        .list_files()
        .into_iter()
        .filter(|path| !plan.assets.contains(path))
        .cloned()
        .collect(),
      ..GamedataCompileResult::default()
    };

    for (planned, outcome) in plan.units.iter().zip(compiled) {
      match outcome {
        CompiledUnit::Built { record: unit, write } => {
          result.rules.entry(planned.unit.rule).or_default().count(write);
          record.units.insert(planned.unit.to_string(), unit);
        }
        CompiledUnit::Refused(refusal) => result.refused.push(refusal),
      }
    }

    result.refused.sort_by(|first, second| first.path.cmp(&second.path));

    writer.publish()?;
    record.write(gamedata)?;

    Ok(result)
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
      let bytes: Vec<u8> = source
        .read(path)?
        .ok_or_else(|| XrfError::internal(format!("{path} was listed but is not in its tree")))?;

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
      write: writer.write(&unit.asset, &bytes)?,
      record: BuildUnit {
        version: unit.rule.get_version(),
        reads,
        writes: vec![BuildFile {
          path: RecordPath::from(&unit.asset),
          sha256: FileDigest::of(&bytes),
        }],
      },
    })
  }
}
