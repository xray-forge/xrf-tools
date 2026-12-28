use std::sync::Arc;

use xray_spawn::{AlifeObjectInherited, Shape};
use xrf_collections::BTreeMap;
use xrf_game_graph::LevelId;
use xrf_game_movement::MovementLadder;
use xrf_game_objects::Placements;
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
  /// Reads the ladder of each climbable object of `placements` on a graph level, from its position, its angles
  /// (`setXYZ`) and its first box.
  ///
  /// A climbable without a box is logged and left out.
  pub(crate) fn of_placements(placements: &Placements) -> Self {
    let mut levels: BTreeMap<LevelId, Vec<MovementLadder>> = BTreeMap::new();

    for placement in placements.iter() {
      let (AlifeObjectInherited::CseAlifeObjectClimable(climable), Some(level)) =
        (&placement.object.inherited, placement.level)
      else {
        continue;
      };
      let header = &placement.object.header;
      let Some(Shape::Box(shape)) = climable.base.shape.first() else {
        log::warn!("Ladder '{}' left out: its climbable has no box", header.name);
        continue;
      };
      let rotation: Affine3d = Affine3d::from_xyz(&header.direction);
      let vector = |vector: &Vector3d| Vec3::new(vector.x, vector.y, vector.z);

      levels.entry(level).or_default().push(MovementLadder::new(
        vector(&header.position),
        Mat3::from_cols(
          vector(&rotation.x_axis),
          vector(&rotation.y_axis),
          vector(&rotation.z_axis),
        ),
        // Diagonal of the box matrix, as `CClimableObject::net_Spawn` reads the half sizes.
        Vec3::new(shape.x_axis.x, shape.y_axis.y, shape.z_axis.z),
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
