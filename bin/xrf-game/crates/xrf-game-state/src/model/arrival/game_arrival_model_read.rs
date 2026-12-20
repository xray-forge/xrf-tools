use std::sync::Arc;

use xrf_game_graph::{GameGraph, GameVertexId};
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{ObjectRecord, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::model::arrival::game_arrival_model::GameArrivalModel;
use crate::model::arrival::game_arrival_object::GameArrivalObject;
use crate::state::game_state::GameState;

/// Subscribed read of the objects of level `level` that come online once the player jumps there, for the view to
/// warm what draws them: those wearing a visual and held by none within A-Life's online distance of where the jump
/// arrives from the vertex the player stands on, as `GameState`'s entry finds it. Keyed by that vertex, so it is built
/// again only as the player moves to another; what the objects wear never changes while they stay offline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameArrivalModelRead {
  pub level: String,
}

impl LoopModelRead<GameState> for GameArrivalModelRead {
  type Model = GameArrivalModel;
  type Key = Option<GameVertexId>;

  fn find_key(&self, state: &GameState) -> Option<GameVertexId> {
    state.find_departure()
  }

  fn build(&self, state: &GameState) -> GameArrivalModel {
    let graph: &GameGraph = &state.static_data.graph;
    let Some((level, arrival)) = graph.find_level(&self.level).and_then(|level| {
      let arrival: GameVertexId = graph.find_level_arrival(state.find_departure()?, level.id)?;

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
            class: record.class.clone(),
            is_animated: state
              .static_data
              .animation
              .find_gait(&record.class, &record.section)
              .is_some(),
          })
        })
        .collect(),
    }
  }
}
