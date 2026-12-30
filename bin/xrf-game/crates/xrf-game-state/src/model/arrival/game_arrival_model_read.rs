use std::sync::Arc;

use xrf_game_graph::{GraphVertexId, WorldGraph};
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_math::glam::Vec3;

use crate::model::arrival::game_arrival_model::GameArrivalModel;
use crate::model::arrival::game_arrival_object::GameArrivalObject;
use crate::spawn::placement::placement_definitions::PlacementDefinitions;
use crate::state::game_state::GameState;

/// Subscribed read of the objects of `level` that come online once the player jumps there, so the view can warm them.
///
/// It lists unheld objects with a visual or a light that A-Life's first sweep there brings online: those near the
/// arrival point, and those that never go offline. The key is the graph vertex the player stands on; the objects'
/// visuals cannot change while they stay offline.
#[derive(Clone, Debug, PartialEq)]
pub struct GameArrivalModelRead {
  pub level: String,
  /// Objects of the level alone, which the state makes only when it is entered.
  pub placements: Arc<PlacementDefinitions>,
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
    let reach: f32 = state.static_data.alife.get_online_distance();
    let comes_online = |switching: ObjectSwitching, position: Vec3| match switching {
      ObjectSwitching::AlwaysOnline => true,
      ObjectSwitching::AlwaysOffline => false,
      ObjectSwitching::ByDistance | ObjectSwitching::Group => {
        position.distance_squared(arrival.level_point) <= reach * reach
      }
    };

    GameArrivalModel {
      objects: objects
        .get_level_objects(level)
        .filter(|id| objects.get_parent(*id).is_none())
        .filter_map(|id| Some((id, objects.get_records().get(id)?)))
        .filter(|(id, record)| comes_online(record.switching, record.position) || !objects.may_go_offline(*id))
        .map(|(id, record): (ObjectId, &ObjectRecord)| GameArrivalObject {
          visual: objects.get_visuals().get(id).map(|visual| Arc::clone(&visual.name)),
          light: state.find_light(record),
          creature_type: state.find_creature_type(id),
          is_animated: state.static_data.animation.gaits.get(&record.entity).is_some()
            || state.static_data.items.has_appearance(&record.entity),
        })
        .filter(GameArrivalObject::is_visible)
        .chain(
          self
            .placements
            .list_arrivals(&state.static_data.entities, &state.static_data.items)
            .filter(|(switching, position, _)| comes_online(*switching, *position))
            .map(|(_, _, object)| object),
        )
        .collect(),
    }
  }
}
