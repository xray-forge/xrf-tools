use std::collections::BTreeMap;

use xrf_math::glam::Vec3;
use xrf_spawn::SpawnPatrolsChunk;

use crate::id::game_vertex_id::GameVertexId;
use crate::patrol::game_patrol_point::GamePatrolPoint;

/// Spawn patrol paths by name (`CPatrolPathStorage`), such as story squad spawn points
/// (`patrol(spawn_point):point(0)`). Links are not kept, since nothing offline walks patrols yet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GamePatrols {
  patrols: BTreeMap<String, Vec<GamePatrolPoint>>,
}

impl GamePatrols {
  /// Reads the patrols from the spawn's patrols chunk.
  pub fn of_spawn(chunk: &SpawnPatrolsChunk) -> Self {
    Self {
      patrols: chunk
        .patrols
        .iter()
        .map(|patrol| {
          let points: Vec<GamePatrolPoint> = patrol
            .points
            .iter()
            .map(|point| GamePatrolPoint {
              name: point.name.clone(),
              position: Vec3::new(point.position.x, point.position.y, point.position.z),
              level_vertex: point.level_vertex_id,
              game_vertex: GameVertexId(point.game_vertex_id),
            })
            .collect();

          (patrol.name.clone(), points)
        })
        .collect(),
    }
  }

  /// Returns the patrol count.
  pub fn len(&self) -> usize {
    self.patrols.len()
  }

  pub fn is_empty(&self) -> bool {
    self.patrols.is_empty()
  }

  /// Returns patrol `name`'s points in order; `None` when missing.
  pub fn get(&self, name: &str) -> Option<&[GamePatrolPoint]> {
    self.patrols.get(name).map(Vec::as_slice)
  }
}
