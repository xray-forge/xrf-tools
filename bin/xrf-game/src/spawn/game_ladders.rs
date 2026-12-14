use std::collections::BTreeMap;
use std::sync::Arc;

use xrf_game_movement::MovementLadder;
use xrf_math::glam::{Mat3, Vec3};
use xrf_math::{Affine3d, Vector3d};
use xrf_spawn::{AlifeObjectInherited, Shape, SpawnPlacedObjects};

/// Ladders of the spawn's climbable objects by game graph level, read once as a new game starts and handed to each
/// level the game enters. Climbables are always online and never move, so a level's ladders are fixed.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameLadders {
  levels: BTreeMap<u8, Arc<[MovementLadder]>>,
}

impl GameLadders {
  /// Reads the ladder of each climbable object in `placed` on a graph level, from its position, its angles as `setXYZ`
  /// turns them and its first box; a climbable without a box is logged and left out.
  pub(crate) fn of_spawn(placed: &SpawnPlacedObjects) -> Self {
    let mut levels: BTreeMap<u8, Vec<MovementLadder>> = BTreeMap::new();

    for placed in &placed.objects {
      let (AlifeObjectInherited::CseAlifeObjectClimable(climable), Some(level)) =
        (&placed.object.inherited, placed.level)
      else {
        continue;
      };
      let header = &placed.object.header;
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
        // The box's diagonal, as `CClimableObject::net_Spawn` reads its half sizes.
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

  /// Returns the ladders of graph level `level`, none for a level without any or off the graph.
  pub(crate) fn get(&self, level: Option<u8>) -> Arc<[MovementLadder]> {
    level
      .and_then(|level| self.levels.get(&level))
      .map_or_else(|| Arc::from([]), Arc::clone)
  }
}
