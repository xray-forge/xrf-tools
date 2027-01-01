use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

use crate::decompile::decompiled_file::DecompiledFile;
use crate::decompile::decompiled_unit::DecompiledUnit;
use crate::decompile::seeded_file::SeededFile;
use crate::decompile::seeded_unit::SeededUnit;
use crate::level::LevelPaths;
use crate::record::{FileDigest, RawdataFile, RawdataRecord, RecordPath};
use crate::rule::{AssetError, AssetFinding, AssetRule, AssetUnit};
use crate::spawn::GameSpawnRecipe;
use crate::tree::{AssetTree, AssetTreeWriter, AssetWrite};

/// Writes decompiled units into a tree that may have been edited since an earlier decompile.
pub(crate) struct GamedataSeeder<'a> {
  pub(crate) tree: &'a AssetTree,
  pub(crate) writer: &'a AssetTreeWriter<'a>,
  /// Record of the earlier decompile.
  pub(crate) previous: &'a RawdataRecord,
  /// Files to overwrite even if edited, each by its own path or its unit's.
  pub(crate) forced: &'a [XrayLogicalPath],
}

impl GamedataSeeder<'_> {
  /// Writes a unit by [`Self::seed`], or reports the error it came with.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::seed`].
  pub(crate) fn seed_any(&self, decompiled: Result<DecompiledUnit, AssetError>) -> XrfResult<SeededUnit> {
    match decompiled {
      Ok(decompiled) => self.seed(decompiled),
      Err(error) => Ok(SeededUnit::refuse(vec![error.into()])),
    }
  }

  /// Writes each unit of one level by [`Self::seed`], or none when the tree has the level in its other form.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::seed`].
  pub(crate) fn seed_level(&self, units: Vec<DecompiledUnit>) -> XrfResult<Vec<SeededUnit>> {
    if let Some(finding) = units.iter().find_map(|unit| self.refuse_other_form(unit)) {
      return Ok(vec![SeededUnit::refuse(vec![finding])]);
    }

    units.into_iter().map(|unit| self.seed(unit)).collect()
  }

  /// Writes the files of `decompiled` when none was edited since it was last written, or when they are forced. They are
  /// written all or none, so a directory never mixes an edit with the gamedata's version.
  ///
  /// # Errors
  ///
  /// Returns an error when an existing file cannot be read, or a new one staged.
  pub(crate) fn seed(&self, decompiled: DecompiledUnit) -> XrfResult<SeededUnit> {
    if let Some(finding) = self.refuse_other_form(&decompiled) {
      return Ok(SeededUnit::refuse(vec![finding]));
    }

    let mut seeded: SeededUnit = SeededUnit {
      rule: Some(decompiled.unit.rule),
      unconverted: decompiled.unconverted,
      ..SeededUnit::default()
    };
    let mut stale: Vec<(&DecompiledFile, RawdataFile)> = Vec::new();
    let mut edited: Vec<AssetFinding> = Vec::new();
    let is_unit_forced: bool = self.forced.contains(&decompiled.unit.asset);
    let mut is_changed: bool = false;

    for file in &decompiled.files {
      let given: RawdataFile = RawdataFile {
        seeded: FileDigest::of(&file.bytes),
      };
      let current: Option<FileDigest> = self.tree.read(&file.path)?.map(|current| FileDigest::of(&current));
      let previous: Option<FileDigest> = self
        .previous
        .files
        .get(&RecordPath::from(&file.path))
        .map(|previous| previous.seeded);

      if current == Some(given.seeded) {
        seeded.files.push(SeededFile {
          path: file.path.clone(),
          file: given,
          write: AssetWrite::Unchanged,
        });
      } else if is_unit_forced || current == previous || self.forced.contains(&file.path) {
        stale.push((file, given));
        is_changed = true;
      } else {
        is_changed |= previous != Some(given.seeded);
        edited.push(AssetFinding::new(
          &file.path,
          match (previous, current) {
            (None, _) => "the tree holds another file there, which no decompile wrote",
            (Some(_), Some(_)) => "it was edited since it was decompiled, and the gamedata changed too",
            (Some(_), None) => "it was deleted since it was decompiled, and the gamedata changed too",
          },
        ));
      }
    }

    if is_changed && !edited.is_empty() {
      return Ok(SeededUnit::refuse(edited));
    }

    for (file, given) in stale {
      seeded.files.push(SeededFile {
        path: file.path.clone(),
        file: given,
        write: self.writer.write(&file.path, &file.bytes)?,
      });
    }

    seeded.edited = edited.into_iter().map(|file| file.path).collect();

    Ok(seeded)
  }

  /// Returns the reason to write nothing when the tree has the unit in its other form, as it is or as sources, because
  /// a compile could not tell which to use.
  fn refuse_other_form(&self, decompiled: &DecompiledUnit) -> Option<AssetFinding> {
    let path: &XrayLogicalPath = &decompiled.unit.asset;

    if decompiled.unit.rule == AssetRule::Level {
      let file: XrayLogicalPath = LevelPaths::get_level_file(path).ok()?;

      self.tree.find(&file).map(|_| {
        AssetFinding::new(
          path,
          format!("the tree holds {file} as it is, and the level is now decompiled into its scene; delete the level there first"),
        )
      })
    } else if let Some(source) = self.find_other_spawn(&decompiled.unit) {
      Some(AssetFinding::new(
        path,
        format!(
          "the tree holds its other source {source}, which it is no longer decompiled into; delete that there first"
        ),
      ))
    } else if decompiled.unit.rule.get_source_form().is_some() || decompiled.unit.rule == AssetRule::GameSpawn {
      self.tree.find(path).map(|_| {
        AssetFinding::new(
          path,
          "the tree holds it as it is, and it is now decompiled into its sources; delete the file there first",
        )
      })
    } else if decompiled.unit.rule == AssetRule::Kept {
      self.tree.find_source(path).map(|source| {
        AssetFinding::new(
          path,
          format!("the tree holds its source {source}, and it is now kept as it is; delete the source there first"),
        )
      })
    } else {
      None
    }
  }

  /// Finds the first file of a game spawn's other form in the tree: its recipe when `unit` is its objects, and the
  /// reverse.
  fn find_other_spawn(&self, unit: &AssetUnit) -> Option<&XrayLogicalPath> {
    let is_recipe: bool = match unit.rule {
      AssetRule::GameSpawn => false,
      AssetRule::Spawn => true,
      _ => return None,
    };

    self.tree.list_files().into_iter().find(|file| {
      file.parent().as_ref() == Some(&unit.asset) && GameSpawnRecipe::find_asset(file).is_some() == is_recipe
    })
  }
}
