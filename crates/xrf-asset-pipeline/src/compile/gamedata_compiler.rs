use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_job::JobScope;
use xrf_job::parallel::prelude::*;
use xrf_vfs::XrayLogicalPath;

use crate::compile::compiled_asset::CompiledAsset;
use crate::compile::gamedata_compile_options::GamedataCompileOptions;
use crate::compile::gamedata_compile_result::GamedataCompileResult;
use crate::record::{BuildFile, BuildRecord, BuildUnit, FileDigest, RawdataRecord, RecordPath};
use crate::rule::AssetRule;
use crate::tree::{AssetTree, AssetTreeWriter, AssetWrite};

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

  /// Compiles every file of the tree at `rawdata` into `gamedata`, a new folder or one an earlier compile wrote, and
  /// writes only the files whose bytes changed. What is refused keeps no other file from being compiled.
  ///
  /// # Errors
  ///
  /// Returns an error, the gamedata left as it was, when `rawdata` is no tree a decompile wrote or one of a later version, the folder holds files
  /// no compile wrote, a file cannot be read or staged, or the job is cancelled.
  pub fn compile_opt(
    rawdata: &Path,
    gamedata: &Path,
    options: &GamedataCompileOptions,
  ) -> XrfResult<GamedataCompileResult> {
    AssetTree::ensure_apart(rawdata, gamedata)?;

    // Nothing of the record is an input: it tells a tree of rawdata, in a form this version knows, from any other folder.
    if RawdataRecord::read(rawdata)?.is_none() {
      return Err(XrfError::not_found(format!(
        "{} holds no {}, so it is no rawdata a decompile wrote",
        format_path(rawdata),
        RawdataRecord::FILE_NAME
      )));
    }

    let source: AssetTree = AssetTree::open(rawdata)?;
    let tree: AssetTree = AssetTree::open_destination(gamedata, BuildRecord::FILE_NAME)?;
    let files: Vec<&XrayLogicalPath> = source.list_files();
    let writer: AssetTreeWriter<'_> = AssetTreeWriter::new(&tree)?;
    let scope: JobScope = options.job.enter("compile", Some(files.len() as u64));
    let compiled: Vec<CompiledAsset> = files
      .par_iter()
      .map(|path| {
        options.job.check_cancelled()?;

        let outcome: CompiledAsset = match source.claim(path) {
          Ok(AssetRule::Kept) => Self::keep(&source, &writer, path)?,
          Err(refusal) => CompiledAsset::Refused(refusal),
        };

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
      // What an earlier compile made of a file now refused is no orphan: the refusal settles it.
      orphans: tree
        .list_files()
        .into_iter()
        .filter(|path| source.find(path).is_none())
        .cloned()
        .collect(),
      ..GamedataCompileResult::default()
    };

    for (path, outcome) in files.into_iter().zip(compiled) {
      match outcome {
        CompiledAsset::Built { rule, unit, write } => {
          match write {
            AssetWrite::Written => result.written += 1,
            AssetWrite::Unchanged => result.unchanged += 1,
          }

          record
            .units
            .insert(format!("{}:{}", rule.as_str(), RecordPath::from(path)), unit);
        }
        CompiledAsset::Refused(refusal) => result.refused.push(refusal),
      }
    }

    writer.publish()?;
    record.write(gamedata)?;

    Ok(result)
  }

  /// Copies the file at `path` as it is.
  fn keep(source: &AssetTree, writer: &AssetTreeWriter<'_>, path: &XrayLogicalPath) -> XrfResult<CompiledAsset> {
    let bytes: Vec<u8> = source
      .read(path)?
      .ok_or_else(|| XrfError::internal(format!("{path} was listed but is not in its tree")))?;
    let file: BuildFile = BuildFile {
      path: RecordPath::from(path),
      sha256: FileDigest::of(&bytes),
    };

    Ok(CompiledAsset::Built {
      rule: AssetRule::Kept,
      write: writer.write(path, &bytes)?,
      unit: BuildUnit {
        version: AssetRule::Kept.get_version(),
        reads: vec![file.clone()],
        writes: vec![file],
      },
    })
  }
}
