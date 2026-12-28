use xray_level_rawdata::parts::LevelBreakableConversion;
use xray_object_rawdata::ObjectVerifier;
use xray_ogf::OgfFile;
use xray_spawn::LevelSpawnFile;
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::XrfResult;
use xrf_math::Affine3d;

/// Compares the breakables of two builds of one level by where their glass stands in the world.
///
/// A build fits each part's box anew and cuts the part into fragments at random. Two builds of one glass therefore
/// write different frames, bones and placements, although the game draws the same glass.
pub(super) struct LevelBreakableComparer;

impl LevelBreakableComparer {
  /// Returns whether the file `name` of a level's directory, with `/` separators, is its spawn or a breakable part.
  pub(super) fn is_breakable_file(name: &str) -> bool {
    name == LevelSpawnFile::FILE_NAME || LevelBreakableConversion::is_part_path(name)
  }

  /// Compares the breakables of two levels, whose files `read` and `reference` return by name with `/` separators. Each
  /// part that the spawn places is compared, in its place, with the reference's part of the same path in the place that
  /// the reference's spawn gives it ([`ObjectVerifier::compare_placed`]).
  ///
  /// # Errors
  ///
  /// Returns an error when a spawn, or a part that either spawn places, does not read.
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

  /// Finds the parts among `names`, with `/` separators, that no breakable of the level's spawn places. An earlier
  /// build left them behind, and the game never loads them.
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

  /// Reads the level's spawn; empty when it has none.
  fn read_spawn(read: &impl Fn(&str) -> XrfResult<Option<Vec<u8>>>) -> XrfResult<LevelSpawnFile> {
    read(LevelSpawnFile::FILE_NAME)?.map_or_else(
      || Ok(LevelSpawnFile { objects: Vec::new() }),
      LevelSpawnFile::read_from_bytes,
    )
  }

  /// Lists the parts that `spawn` places. An object that does not read as its class places none.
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

/// Part placed by a level's spawn.
struct PlacedPart {
  /// Path in the level's directory.
  path: String,
  /// Name of the breakable that places it.
  entity: String,
  /// Frame the engine draws it in: `setXYZ` of the breakable's angles, at its position.
  frame: Affine3d,
}

/// Result of comparing the breakables of two builds of a level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct LevelBreakableComparison {
  /// Difference of each part that the level's spawn places, by its path in the level's directory; `None` when its glass
  /// stands alike.
  pub(super) parts: BTreeMap<String, Option<String>>,
  /// Names of the breakables that place a part alike.
  pub(super) entities: BTreeSet<String>,
}
