use std::collections::BTreeMap;
use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::decompile::decompile_plan::DecompilePlan;
use crate::decompile::gamedata_decompile_options::GamedataDecompileOptions;
use crate::decompile::gamedata_decompile_result::GamedataDecompileResult;
use crate::decompile::gamedata_seeder::GamedataSeeder;
use crate::decompile::gamedata_seeding::GamedataSeeding;
use crate::decompile::seeded_gamedata::SeededGamedata;
use crate::record::{RawdataFile, RawdataRecord, RawdataSeed, RecordPath};
use crate::rule::{AssetPattern, AssetUnit};
use crate::tree::{AssetListing, AssetTally, AssetTree, AssetTreeWriter};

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

  /// Decompiles every file `gamedata` reaches into the tree at `rawdata`, a new directory or one an earlier decompile
  /// wrote.
  ///
  /// A file an earlier decompile wrote is written again only where nobody changed it since: one edited is refused where
  /// the gamedata now gives something else, and left alone where it does not. The files of one directory form are
  /// written all or none. What is refused keeps no other file from being written.
  ///
  /// # Errors
  ///
  /// Returns an error, the tree left as it was, when a source of `gamedata` did not open, the directory holds files no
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
    let excluded: Vec<AssetPattern> = options
      .excluded
      .clone()
      .unwrap_or_else(|| previous.seed.excluded.clone());
    let kept: Vec<AssetPattern> = options.kept.clone().unwrap_or_else(|| previous.seed.kept.clone());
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

    let mut result: GamedataDecompileResult = GamedataDecompileResult {
      excluded: listing.assets.len() - assets.len(),
      ..GamedataDecompileResult::default()
    };
    let plan: DecompilePlan<'_> = DecompilePlan::of(assets, &kept);

    Self::ensure_forced_exist(&options.forced, &plan)?;

    let writer: AssetTreeWriter<'_> = AssetTreeWriter::new(&tree)?;
    let seeded: SeededGamedata = GamedataSeeding {
      gamedata,
      listing: &listing,
      plan: &plan,
      seeder: GamedataSeeder {
        tree: &tree,
        writer: &writer,
        previous: &previous,
        forced: &options.forced,
      },
      job: &options.job,
    }
    .run()?;
    let mut files: BTreeMap<RecordPath, RawdataFile> = BTreeMap::new();

    result.incomplete = seeded.incomplete;

    for unit in seeded.units {
      if let Some(rule) = unit.rule {
        let tally: &mut AssetTally = result.rules.entry(rule).or_default();

        for file in unit.files {
          tally.count(file.write);
          files.insert(RecordPath::from(&file.path), file.file);
        }
      }

      result.unconverted.extend(unit.unconverted);
      result.edited.extend(unit.edited);
      result.refused.extend(unit.refused);
    }

    result.sort();

    for (path, file) in &previous.files {
      if files.contains_key(path) {
        continue;
      }

      let logical: XrayLogicalPath = XrayLogicalPath::from(path);
      let is_settled: bool = seeded.refused.contains(&Self::find_asset(&logical)) || result.edited.contains(&logical);

      // What was seeded stays on record, so an edit is still told from it the next time.
      if is_settled || tree.find(&logical).is_some() {
        files.insert(path.clone(), *file);
      }

      if !is_settled && tree.find(&logical).is_some() {
        result.orphans.push(logical);
      }
    }

    writer.publish()?;

    RawdataRecord {
      seed: RawdataSeed {
        tool: options.tool.clone(),
        excluded,
        kept,
      },
      files,
    }
    .write(rawdata)?;

    Ok(result)
  }

  /// The gamedata file the rawdata file at `path` is of.
  fn find_asset(path: &XrayLogicalPath) -> XrayLogicalPath {
    AssetUnit::of_rawdata(path).map_or_else(|refusal| refusal.path, |unit| unit.asset)
  }

  /// Refuses a forced path that names neither a file the gamedata gives nor one of rawdata made of it, as a mistyped
  /// one would silently force nothing.
  fn ensure_forced_exist(forced: &[XrayLogicalPath], plan: &DecompilePlan<'_>) -> XrfResult {
    match forced
      .iter()
      .find(|path| !plan.gives(path) && !plan.gives(&Self::find_asset(path)))
    {
      Some(path) => Err(XrfError::not_found(format!(
        "{path} is to be overwritten, but the gamedata gives no such file"
      ))),
      None => Ok(()),
    }
  }
}
