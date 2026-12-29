use std::sync::Arc;

use xrf_collections::{BTreeMap, HashMap};
use xrf_game_graph::LevelId;
use xrf_game_movement::{LadderPart, MovementLadder};
use xrf_game_objects::{PlacementKey, Placements};
use xrf_math::glam::{Mat3, Vec3};
use xrf_math::{Affine3d, Vector3d};

/// Ladders of the placed climbable objects by graph level, read once at a new game's start.
///
/// Climbables are always online and never move, so a level's ladders are fixed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameLadders {
  levels: BTreeMap<LevelId, Arc<[MovementLadder]>>,
}

impl GameLadders {
  /// Places the ladder in `parts` of each of `placements` on a graph level, by its position and its angles (`setXYZ`).
  pub(crate) fn of_placements(placements: &Placements, parts: &HashMap<PlacementKey, LadderPart>) -> Self {
    let mut levels: BTreeMap<LevelId, Vec<MovementLadder>> = BTreeMap::new();

    for placement in placements.iter() {
      let (Some(level), Some(part)) = (placement.level, parts.get(&placement.key)) else {
        continue;
      };
      let rotation: Affine3d = Affine3d::from_xyz(&Vector3d::from(placement.direction));
      let vector = |vector: &Vector3d| Vec3::new(vector.x, vector.y, vector.z);

      levels.entry(level).or_default().push(MovementLadder::new(
        placement.key.clone(),
        placement.position,
        Mat3::from_cols(
          vector(&rotation.x_axis),
          vector(&rotation.y_axis),
          vector(&rotation.z_axis),
        ),
        part.size / 2.0,
      ));
    }

    Self {
      levels: levels
        .into_iter()
        .map(|(level, ladders)| (level, Arc::from(ladders)))
        .collect(),
    }
  }

  /// Returns the ladders of graph level `level`; empty for a level without any or `None`.
  pub fn get(&self, level: Option<LevelId>) -> Arc<[MovementLadder]> {
    level
      .and_then(|level| self.levels.get(&level))
      .map_or_else(|| Arc::from([]), Arc::clone)
  }
}
