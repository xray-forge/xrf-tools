use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::decompile::decompile_plan::DecompilePlan;
use crate::decompile::decompiled_unit::DecompiledUnit;
use crate::decompile::gamedata_seeder::GamedataSeeder;
use crate::decompile::seeded_gamedata::SeededGamedata;
use crate::decompile::seeded_unit::SeededUnit;
use crate::level::{LevelLibraries, LevelUnpacker, UnpackedLevel};
use crate::rule::{AssetRefusal, AssetUnit};
use crate::spawn::GameSpawnUnpacker;
use crate::tree::AssetListing;

/// Runs a decompile's plan: unpacks each unit by its rule and writes it into the tree.
pub(crate) struct GamedataSeeding<'a> {
  pub(crate) gamedata: &'a XraySearch,
  pub(crate) listing: &'a AssetListing,
  pub(crate) plan: &'a DecompilePlan<'a>,
  pub(crate) seeder: GamedataSeeder<'a>,
  pub(crate) job: &'a JobHandle,
}

impl GamedataSeeding<'_> {
  /// Writes every unit: files in parallel, then the levels, then the game spawns, which are built from the levels.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read or staged, or the job is cancelled.
  pub(crate) fn run(&self) -> XrfResult<SeededGamedata> {
    let scope: JobScope = self.job.enter("decompile", Some(self.plan.count() as u64));
    let mut seeded: SeededGamedata = SeededGamedata::default();

    self.seed_files(&scope, &mut seeded)?;
    self.seed_levels(&scope, &mut seeded)?;
    self.seed_spawns(&scope, &mut seeded)?;

    Ok(seeded)
  }

  fn seed_files(&self, scope: &JobScope, seeded: &mut SeededGamedata) -> XrfResult {
    let units: Vec<SeededUnit> = self
      .plan
      .files
      .par_iter()
      // A model takes about a thousand times as long as a config, so each file is its own task.
      .with_max_len(1)
      .map(|asset| {
        self.job.check_cancelled()?;

        let unit: SeededUnit = match self.find_unit(asset) {
          Ok(unit) => {
            let bytes: Vec<u8> = self.gamedata.read_asset(asset)?;

            self.seeder.seed_any(if self.plan.keeps(&unit.asset) {
              Ok(DecompiledUnit::keep(&unit.asset, bytes, None))
            } else {
              DecompiledUnit::of(unit, bytes)
            })?
          }
          Err(refusal) => SeededUnit::refuse(vec![refusal]),
        };

        scope.advance();

        Ok(unit)
      })
      .collect::<XrfResult<_>>()?;

    for (asset, unit) in self.plan.files.iter().zip(units) {
      seeded.push(asset.get_logical_path(), unit);
    }

    Ok(())
  }

  /// Writes the levels one at a time, since each uses every thread and keeps its whole geometry in memory.
  fn seed_levels(&self, scope: &JobScope, seeded: &mut SeededGamedata) -> XrfResult {
    let libraries: LevelLibraries = LevelLibraries::read(self.gamedata, self.plan)?;
    let unpacker: LevelUnpacker<'_> = LevelUnpacker {
      gamedata: self.gamedata,
      listing: self.listing,
      plan: self.plan,
      libraries: &libraries,
      job: self.job,
    };

    for level in &self.plan.levels {
      self.job.check_cancelled()?;

      let unpacked: UnpackedLevel = unpacker.unpack(level)?;
      let mut units: Vec<SeededUnit> = self.seeder.seed_level(unpacked.units)?;

      units.push(SeededUnit::refuse(unpacked.refused));

      if units.iter().any(|unit| !unit.refused.is_empty()) {
        seeded.refused.insert(level.asset.clone());
        seeded
          .refused
          .extend(level.files.iter().map(|file| file.get_logical_path().clone()));
      }

      seeded.units.extend(units);
      seeded.incomplete.extend(unpacked.incomplete);
      scope.advance();
    }

    Ok(())
  }

  fn seed_spawns(&self, scope: &JobScope, seeded: &mut SeededGamedata) -> XrfResult {
    let unpacker: GameSpawnUnpacker<'_> = GameSpawnUnpacker {
      gamedata: self.gamedata,
      plan: self.plan,
      job: self.job,
    };

    for asset in &self.plan.spawns {
      self.job.check_cancelled()?;
      seeded.push(
        asset.get_logical_path(),
        match self.find_unit(asset) {
          Ok(_) => self.seeder.seed_any(unpacker.unpack(asset)?)?,
          Err(refusal) => SeededUnit::refuse(vec![refusal]),
        },
      );
      scope.advance();
    }

    Ok(())
  }

  /// Finds the unit of the file `asset`, or the reason no rule takes it.
  fn find_unit(&self, asset: &XrayAsset) -> Result<AssetUnit, AssetRefusal> {
    let path: &XrayLogicalPath = asset.get_logical_path();

    match self.listing.find_ambiguity(path) {
      Some(refusal) => Err(refusal.clone()),
      None => AssetUnit::of_gamedata(path),
    }
  }
}
