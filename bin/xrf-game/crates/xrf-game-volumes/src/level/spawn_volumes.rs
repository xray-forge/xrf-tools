use std::sync::Arc;

use xrf_collections::{BTreeMap, BTreeSet, HashMap};
use xrf_game_graph::LevelId;
use xrf_game_objects::{Placement, PlacementKey, Placements};
use xrf_math::glam::{Affine3A, Vec3};
use xrf_math::{Affine3d, Vector3d};

use crate::level::level_volume::LevelVolume;
use crate::level::level_volumes::LevelVolumes;
use crate::part::volume_part::VolumePart;
use crate::shape::volume_shape::VolumeShape;

/// Volumes placed in the levels by graph level, read once at a new game's start: those of the spawn, such as its
/// restrictors, smart terrains, anomalies and level changers, and those that definitions add.
///
/// They never move, so a level's volumes are fixed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpawnVolumes {
  levels: BTreeMap<LevelId, Arc<LevelVolumes>>,
  /// Names of the objects they belong to, in lowercase.
  names: BTreeSet<String>,
}

impl SpawnVolumes {
  /// Places the volume in `parts` of each of `placements` on a graph level, by its position and its angles (`setXYZ`).
  /// A box without an inside is logged and left out.
  pub fn of_placements(placements: &Placements, parts: &HashMap<PlacementKey, VolumePart>) -> Self {
    let mut levels: BTreeMap<LevelId, Vec<LevelVolume>> = BTreeMap::new();
    let mut names: BTreeSet<String> = BTreeSet::new();

    for placement in placements.iter() {
      let (Some(level), Some(part)) = (placement.level, parts.get(&placement.key)) else {
        continue;
      };

      if let Some(volume) = Self::place_volume(placement, part) {
        names.insert(placement.name.to_ascii_lowercase());
        levels.entry(level).or_default().push(volume);
      }
    }

    Self {
      levels: levels
        .into_iter()
        .map(|(level, volumes)| (level, Arc::new(LevelVolumes::new(volumes))))
        .collect(),
      names,
    }
  }

  /// Returns the volumes of graph level `level`; none for a level without any or `None`.
  pub fn get(&self, level: Option<LevelId>) -> Arc<LevelVolumes> {
    level
      .and_then(|level| self.levels.get(&level))
      .map_or_else(Arc::default, Arc::clone)
  }

  /// Returns the names of the objects that have a volume on any level, in lowercase.
  pub fn get_names(&self) -> &BTreeSet<String> {
    &self.names
  }

  /// Returns the volume `part` of `placement` as it stands in the level; `None` for one without an inside.
  fn place_volume(placement: &Placement, part: &VolumePart) -> Option<LevelVolume> {
    let turn: Affine3d = Affine3d::from_xyz(&Vector3d::from(placement.direction));
    let convert = |vector: &Vector3d| Vec3::new(vector.x, vector.y, vector.z);
    let transform: Affine3A = Affine3A::from_cols(
      convert(&turn.x_axis).into(),
      convert(&turn.y_axis).into(),
      convert(&turn.z_axis).into(),
      placement.position.into(),
    );
    let mut shapes: Vec<VolumeShape> = Vec::new();

    for shape in &part.shapes {
      match VolumeShape::place(shape, &transform) {
        Some(shape) => shapes.push(shape),
        None => log::warn!("Volume '{}': a box without an inside is left out", placement.name),
      }
    }

    (!shapes.is_empty()).then_some(LevelVolume {
      placement: placement.key.clone(),
      shapes,
    })
  }
}
