use std::time::Instant;

use xray_spawn::ClsId;
use xrf_error::{XrfError, XrfResult};
use xrf_game_graph::GraphLevel;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::spawn::game_spawn::GameSpawn;

/// Start of a new game as its spawn places it: the spawn, the registry of its objects, the player (the spawn's actor)
/// and the level the actor stands on.
pub struct GameSpawnStart {
  /// Name of the spawn.
  pub name: String,
  pub spawn: GameSpawn,
  pub objects: ObjectRegistry,
  pub(crate) player: ObjectId,
  /// Graph level of the actor's game vertex.
  pub level: GraphLevel,
}

impl GameSpawnStart {
  /// Creates the start of a new game from `spawn` named `name`, logging its contents and the time since `started`, when
  /// reading the spawn began.
  ///
  /// # Errors
  ///
  /// Returns an error for a spawn without an actor, or an actor on no level of the spawn's graph.
  pub fn of_spawn(name: &str, spawn: GameSpawn, started: Instant) -> XrfResult<Self> {
    let objects: ObjectRegistry = ObjectRegistry::of_placements(&spawn.placements);
    let player: ObjectId = Self::find_player(&objects, name)?;
    let level: GraphLevel = objects
      .get_level(player)
      .and_then(|id| spawn.graph.get_level(id))
      .cloned()
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "the actor of spawn '{name}' stands on no level of its game graph"
        ))
      })?;

    log::info!(
      "Spawn '{name}' places {} objects, {} on the actor's level '{}', on a graph of {} vertices and {} edges, read \
       in {:.1?}",
      objects.get_records().len(),
      objects.count_on_level(level.id),
      level.name,
      spawn.graph.len(),
      spawn.graph.count_edges(),
      started.elapsed()
    );

    Ok(Self {
      name: name.to_owned(),
      spawn,
      objects,
      player,
      level,
    })
  }

  /// Returns the player among `objects`: the actor of spawn `name`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the spawn holds no actor.
  fn find_player(objects: &ObjectRegistry, name: &str) -> XrfResult<ObjectId> {
    objects
      .get_records()
      .iter()
      .find(|(_, record)| record.class == ClsId::SActor)
      .map(|(id, _)| id)
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "spawn '{name}' holds no actor, so the game has no level to start on"
        ))
      })
  }
}
