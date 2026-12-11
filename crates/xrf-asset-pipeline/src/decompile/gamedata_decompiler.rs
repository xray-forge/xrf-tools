use std::collections::BTreeMap;
use std::path::Path;

use xrf_collections::HashSet;
use xrf_error::{XrfError, XrfResult};
use xrf_job::JobScope;
use xrf_job::parallel::prelude::*;
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::decompile::gamedata_decompile_options::GamedataDecompileOptions;
use crate::decompile::gamedata_decompile_result::GamedataDecompileResult;
use crate::decompile::gamedata_seeder::GamedataSeeder;
use crate::decompile::seeded_asset::SeededAsset;
use crate::record::{RawdataFile, RawdataRecord, RawdataSeed, RecordPath};
use crate::rule::{AssetExclusion, AssetRule};
use crate::tree::{AssetListing, AssetTree, AssetTreeWriter, AssetWrite};

/// Decompiles a whole gamedata into the rawdata tree it can be compiled back from.
pub struct GamedataDecompiler;

impl GamedataDecompiler {
  /// [`Self::decompile_opt`] with nothing left out or forced.
  ///
  /// # Errors
  ///
  /// As [`Self::decompile_opt`].
  pub fn decompile(gamedata: &XraySearch, rawdata: &Path) -> XrfResult<GamedataDecompileResult> {
    Self::decompile_opt(gamedata, rawdata, &GamedataDecompileOptions::default())
  }

  /// Decompiles every file `gamedata` reaches into the tree at `rawdata`, a new folder or one an earlier decompile wrote.
  ///
  /// A file an earlier decompile wrote is written again only where nobody changed it since: one edited is refused where
  /// the gamedata now gives something else, and left alone where it does not. What is refused keeps no other file from
  /// being written.
  ///
  /// # Errors
  ///
  /// Returns an error, the tree left as it was, when a source of `gamedata` did not open, the folder holds files no
  /// decompile wrote, a forced path names no file, a file cannot be read or staged, or the job is cancelled.
  pub fn decompile_opt(
    gamedata: &XraySearch,
    rawdata: &Path,
    options: &GamedataDecompileOptions,
  ) -> XrfResult<GamedataDecompileResult> {
    for source in gamedata.list_sources() {
      AssetTree::ensure_apart(source.mount.get_source().get_root_path(), rawdata)?;
    }

    let tree: AssetTree = AssetTree::open_destination(rawdata, RawdataRecord::FILE_NAME)?;
    let previous: RawdataRecord = RawdataRecord::read(rawdata)?.unwrap_or_default();
    let excluded: Vec<AssetExclusion> = options
      .excluded
      .clone()
      .unwrap_or_else(|| previous.seed.excluded.clone());
    let listing: AssetListing = AssetListing::of(gamedata)?;
    let assets: Vec<&XrayAsset> = listing
      .assets
      .iter()
      .filter(|asset| {
        !excluded
          .iter()
          .any(|exclusion| exclusion.matches(asset.get_logical_path()))
      })
      .collect();

    Self::ensure_forced_exist(&options.forced, &assets)?;

    let writer: AssetTreeWriter<'_> = AssetTreeWriter::new(&tree)?;
    let seeder: GamedataSeeder<'_> = GamedataSeeder {
      tree: &tree,
      writer: &writer,
      previous: &previous,
      forced: &options.forced,
    };
    let scope: JobScope = options.job.enter("decompile", Some(assets.len() as u64));
    let seeded: Vec<SeededAsset> = assets
      .par_iter()
      .map(|asset| {
        options.job.check_cancelled()?;

        let path: &XrayLogicalPath = asset.get_logical_path();
        let outcome: SeededAsset = match listing.claim(path) {
          Ok(AssetRule::Kept) => seeder.seed(path, &gamedata.read_asset(asset)?)?,
          Err(refusal) => SeededAsset::Refused(refusal),
        };

        scope.advance();

        Ok(outcome)
      })
      .collect::<XrfResult<_>>()?;

    drop(scope);

    let mut files: BTreeMap<RecordPath, RawdataFile> = BTreeMap::new();
    let mut result: GamedataDecompileResult = GamedataDecompileResult {
      excluded: listing.assets.len() - assets.len(),
      ..GamedataDecompileResult::default()
    };

    for (asset, outcome) in assets.iter().zip(seeded) {
      let path: RecordPath = RecordPath::from(asset.get_logical_path());

      match outcome {
        SeededAsset::Seeded { file, write } => {
          match write {
            AssetWrite::Written => result.written += 1,
            AssetWrite::Unchanged => result.unchanged += 1,
          }

          files.insert(path, file);
          continue;
        }
        SeededAsset::Edited => result.edited.push(asset.get_logical_path().clone()),
        SeededAsset::Refused(refusal) => result.refused.push(refusal),
      }

      // What was seeded stays on record, so the edit is still told from it the next time.
      if let Some(file) = previous.files.get(&path) {
        files.insert(path, *file);
      }
    }

    for (path, file) in &previous.files {
      let logical: XrayLogicalPath = XrayLogicalPath::from(path);

      if !files.contains_key(path) && tree.find(&logical).is_some() {
        files.insert(path.clone(), *file);
        result.orphans.push(logical);
      }
    }

    writer.publish()?;

    RawdataRecord {
      seed: RawdataSeed {
        tool: options.tool.clone(),
        excluded,
      },
      files,
    }
    .write(rawdata)?;

    Ok(result)
  }

  /// Refuses a forced path the gamedata does not give, as a mistyped one would silently force nothing.
  fn ensure_forced_exist(forced: &[XrayLogicalPath], assets: &[&XrayAsset]) -> XrfResult {
    let given: HashSet<&XrayLogicalPath> = assets.iter().map(|asset| asset.get_logical_path()).collect();

    match forced.iter().find(|path| !given.contains(path)) {
      Some(path) => Err(XrfError::not_found(format!(
        "{path} is to be overwritten, but the gamedata gives no such file"
      ))),
      None => Ok(()),
    }
  }
}
