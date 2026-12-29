use std::sync::Arc;

use xrf_game_graph::{GraphVertexId, WorldGraph};
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{ObjectRecord, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::model::arrival::game_arrival_model::GameArrivalModel;
use crate::model::arrival::game_arrival_object::GameArrivalObject;
use crate::state::game_state::GameState;

/// Subscribed read of the objects of `level` that come online once the player jumps there, so the view can warm them.
///
/// It lists unheld objects with a visual within A-Life's online distance of the arrival point. Those of the level alone
/// are not among them, as they are made only when it is entered. The key is the graph
/// vertex the player stands on; the objects' visuals cannot change while they stay offline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameArrivalModelRead {
  pub level: String,
}

impl LoopModelRead<GameState> for GameArrivalModelRead {
  type Model = GameArrivalModel;
  type Key = Option<GraphVertexId>;

  fn find_key(&self, state: &GameState) -> Option<GraphVertexId> {
    state.find_departure()
  }

  fn build(&self, state: &GameState) -> GameArrivalModel {
    let graph: &WorldGraph = &state.static_data.graph;
    let Some((level, arrival)) = graph.find_level(&self.level).and_then(|level| {
      let arrival: GraphVertexId = graph.find_level_arrival(state.find_departure()?, level.id)?;

      Some((level.id, graph.get_vertex(arrival)?))
    }) else {
      return GameArrivalModel::default();
    };
    let objects: &ObjectRegistry = &state.world.objects;
    let center: Vec3 = arrival.level_point;
    let reach: f32 = state.static_data.alife.get_online_distance();

    GameArrivalModel {
      objects: objects
        .get_level_objects(level)
        .filter(|id| objects.get_parent(*id).is_none())
        .filter_map(|id| {
          let record: &ObjectRecord = objects.get_records().get(id)?;

          if record.position.distance_squared(center) > reach * reach {
            return None;
          }

          Some(GameArrivalObject {
            id,
            visual: Arc::clone(&objects.get_visuals().get(id)?.name),
            creature_type: state.find_creature_type(id),
            is_animated: state.static_data.animation.gaits.get(&record.entity).is_some(),
          })
        })
        .collect(),
    }
  }
}
