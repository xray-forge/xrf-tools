use xrf_game_contract::MovementHeading;
use xrf_game_graph::{GraphVertex, GraphVertexId, LevelId, WorldGraph};
use xrf_game_movement::Knockdowns;
use xrf_game_objects::{ObjectId, ObjectPlace, TeleportCause};
use xrf_math::glam::Vec3;

use crate::spawn::game_placements::GamePlacements;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::state::level::game_level_entry::GameLevelEntry;
use crate::state::level::game_level_error::GameLevelError;

impl GameState {
  /// Heading of the player on entering a level: zero angles, as in X-Ray's `jump_to_level`. A presented game turns its
  /// control rotation to it, because no mouse input does.
  pub const ARRIVAL_HEADING: MovementHeading = MovementHeading { yaw: 0.0, pitch: 0.0 };

  /// Returns the game vertex a jump to another level departs from: the player's own, or else the nearest on its level.
  /// `None` while the player is off the graph.
  pub(crate) fn find_departure(&self) -> Option<GraphVertexId> {
    let place: ObjectPlace = self.world.objects.get_place(self.world.player)?;

    place.game_vertex.or_else(|| {
      self
        .static_data
        .graph
        .find_nearest_on_level(place.level?, place.position)
    })
  }

  /// Enters the level of `entry` and places the player where X-Ray's `jump_to_level` does.
  ///
  /// The player stands at the level point of the vertex `WorldGraph::find_level_arrival` finds from its present one,
  /// facing `ARRIVAL_HEADING`. The caches switch to the entry's visuals. Only the player and what it holds stay online
  /// until A-Life's sweep in the same step. Objects that exist only on the left level are released, and those of
  /// the entered one placed.
  ///
  /// # Errors
  ///
  /// Returns an error and keeps the played level when either level is not on the graph or the graph finds no arrival.
  pub(crate) fn enter_level(&mut self, entry: GameLevelEntry) -> Result<(), GameLevelError> {
    let GameLevelEntry { mut level, visuals } = entry;
    let name: String = level.name.clone();
    let target: LevelId = level
      .graph_level
      .ok_or_else(|| GameLevelError::LevelOffGraph { level: name.clone() })?;
    let graph: &WorldGraph = &self.static_data.graph;
    let departure: GraphVertexId = self.find_departure().ok_or(GameLevelError::PlayerOffGraph)?;
    let (arrival, vertex): (GraphVertexId, &GraphVertex) = graph
      .find_level_arrival(departure, target)
      .and_then(|arrival| Some((arrival, graph.get_vertex(arrival)?)))
      .ok_or(GameLevelError::ArrivalNotFound { level: name.clone() })?;
    let place: ObjectPlace = ObjectPlace {
      position: vertex.level_point,
      direction: Vec3::ZERO,
      level: Some(target),
      game_vertex: Some(arrival),
    };

    log::info!(
      "Game moves to level '{name}', {} ms of game time in",
      self.progress.time.get_elapsed()
    );

    level.entered = self.level.entered + 1;
    self.level = level;
    self.caches.enter_level(visuals);
    // All other objects go offline here, because the sweep checks only the entered level.
    self.world.objects.take_offline_except(self.world.player);
    self.world.objects.release_level_objects();

    let placed: GamePlacements = self.level.contents.place(&self.static_data.graph);

    self
      .static_data
      .entities
      .place_level_objects(&mut self.world.objects, &placed);
    self.caches.custom_data_mut().enter_level(&placed.placements);
    self.world.stores.enter_level();
    self.reset_view();

    let tick: u64 = self.progress.time.get_tick();
    let player: ObjectId = self.world.player;

    let GameStores {
      movers,
      character_bodies,
      knockdowns,
      ..
    } = &mut self.world.stores;

    if let Some(mut mover) = movers.get_mut(player, tick) {
      Knockdowns::end(knockdowns, &mut mover, player);
    }

    if let Some(mut body) = character_bodies.get_mut(player, tick) {
      body.enter_level(&self.static_data.movement, place.position, Self::ARRIVAL_HEADING);
    }

    if let Some(mut intent) = self.world.stores.intents.get_mut(player, tick) {
      intent.heading = Self::ARRIVAL_HEADING;
    }

    // A game without a record of its player faults at its next step, which must write it.
    self
      .world
      .objects
      .teleport_to(self.world.player, place, TeleportCause::LevelStart);

    Ok(())
  }
}
