use std::collections::{BTreeMap, BTreeSet};

use xrf_error::XrfResult;
use xrf_level_rawdata::parts::LevelBreakableConversion;
use xrf_math::Affine3d;
use xrf_object_rawdata::ObjectVerifier;
use xrf_ogf::OgfFile;
use xrf_spawn::LevelSpawnFile;

/// Compares two builds of one level's breakables by where their glass stands in the world. A build fits each part's
/// box anew and cuts the part into fragments at random, so two builds of one glass write their parts in frames of
/// their own, with other bones, and place them otherwise: the bytes differ, and the glass the game draws does not.
pub(super) struct LevelBreakableComparer;

impl LevelBreakableComparer {
  /// Whether the file `name` of a level's directory, `/` between directories, places or draws its breakables: its
  /// spawn, or a part.
  pub(super) fn is_breakable_file(name: &str) -> bool {
    name == LevelSpawnFile::FILE_NAME || LevelBreakableConversion::is_part_path(name)
  }

  /// How the breakables of the level whose files `read` gives by name, `/` between directories, stand to those
  /// `reference` gives: each part its spawn places, placed there, against the reference's part of its path placed where
  /// the reference's spawn places it ([`ObjectVerifier::compare_placed`]).
  ///
  /// # Errors
  ///
  /// Returns an error when a spawn or a part either places does not read.
  pub(super) fn compare(
    read: impl Fn(&str) -> XrfResult<Option<Vec<u8>>>,
    reference: impl Fn(&str) -> XrfResult<Option<Vec<u8>>>,
  ) -> XrfResult<LevelBreakableComparison> {
    let reference_parts: BTreeMap<String, Affine3d> = Self::list_parts(&Self::read_spawn(&reference)?)
      .into_iter()
      .map(|part| (part.path, part.frame))
      .collect();
    let mut comparison: LevelBreakableComparison = LevelBreakableComparison::default();

    for part in Self::list_parts(&Self::read_spawn(&read)?) {
      let reason: Option<String> = match (
        reference_parts.get(&part.path),
        read(&part.path)?,
        reference(&part.path)?,
      ) {
        (None, _, _) => Some(String::from("the reference places no part of its path")),
        (_, None, _) => Some(String::from("its level places it, and holds none")),
        (_, _, None) => Some(String::from("the reference places it, and holds none")),
        (Some(reference_frame), Some(drawn), Some(reference_drawn)) => {
          let differences: Vec<String> = ObjectVerifier::compare_placed(
            &OgfFile::read_from_bytes(drawn)?,
            &part.frame,
            &OgfFile::read_from_bytes(reference_drawn)?,
            reference_frame,
          );

          (!differences.is_empty()).then(|| differences.join("; "))
        }
      };

      if reason.is_none() {
        comparison.entities.insert(part.entity);
      }

      comparison.parts.insert(part.path, reason);
    }

    Ok(comparison)
  }

  /// Which of the parts `names` of a level's directory, `/` between directories, no breakable of the spawn `read`
  /// gives places: parts an earlier Build left behind, which the game never loads.
  ///
  /// # Errors
  ///
  /// Returns an error when the spawn does not read.
  pub(super) fn find_unplaced<'a>(
    read: impl Fn(&str) -> XrfResult<Option<Vec<u8>>>,
    names: impl IntoIterator<Item = &'a str>,
  ) -> XrfResult<Vec<&'a str>> {
    let placed: BTreeSet<String> = Self::list_parts(&Self::read_spawn(&read)?)
      .into_iter()
      .map(|part| part.path)
      .collect();

    Ok(
      names
        .into_iter()
        .filter(|name| LevelBreakableConversion::is_part_path(name) && !placed.contains(*name))
        .collect(),
    )
  }

  /// The level's spawn, empty where it holds none.
  fn read_spawn(read: &impl Fn(&str) -> XrfResult<Option<Vec<u8>>>) -> XrfResult<LevelSpawnFile> {
    read(LevelSpawnFile::FILE_NAME)?.map_or_else(
      || Ok(LevelSpawnFile { objects: Vec::new() }),
      LevelSpawnFile::read_from_bytes,
    )
  }

  /// The parts `spawn` places. An object that does not read as its class places none.
  fn list_parts(spawn: &LevelSpawnFile) -> Vec<PlacedPart> {
    spawn
      .objects
      .iter()
      .filter_map(|object| {
        Some(PlacedPart {
          path: LevelBreakableConversion::get_part_path(&object.read_alife_object().ok()?)?,
          entity: object.name.clone(),
          frame: Affine3d::from_xyz(&object.direction).with_translation(object.position),
        })
      })
      .collect()
  }
}

/// A part a level's spawn places.
struct PlacedPart {
  /// Its path in the level's directory.
  path: String,
  /// The name of the breakable placing it.
  entity: String,
  /// The frame the engine draws it in, `setXYZ` of the breakable's angles at its position.
  frame: Affine3d,
}

/// How one build's breakables on a level stand to another's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct LevelBreakableComparison {
  /// Each part the level's spawn places, by its path in the level's directory, with how its glass stands in the world
  /// from the reference's: none where alike.
  pub(super) parts: BTreeMap<String, Option<String>>,
  /// The names of the breakables placing a part alike.
  pub(super) entities: BTreeSet<String>,
}
