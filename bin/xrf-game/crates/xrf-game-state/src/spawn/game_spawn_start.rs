use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_game_graph::GameGraphLevel;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_spawn::ClsId;

use crate::spawn::game_spawn::GameSpawn;

/// New game's start as its spawn places it, read before the level: the spawn, its objects in the registry, the player
/// (the spawn's actor) and the level the actor stands on, which the load opens, as X-Ray's `start` takes the level from
/// the actor.
pub struct GameSpawnStart {
  /// Name of the spawn the start is of.
  pub(crate) name: String,
  pub spawn: GameSpawn,
  pub objects: ObjectRegistry,
  pub(crate) player: ObjectId,
  /// Game graph level of the actor's game vertex.
  pub level: GameGraphLevel,
}

impl GameSpawnStart {
  /// Creates the start `spawn`, read as `name`, gives a new game, and logs what it holds and how long that took since
  /// `started`, when the spawn's reading began.
  ///
  /// # Errors
  ///
  /// Returns an error for a spawn without an actor, or an actor on no level of the spawn's graph.
  pub fn of_spawn(name: &str, spawn: GameSpawn, started: Instant) -> XrfResult<Self> {
    let objects: ObjectRegistry = ObjectRegistry::of_spawn(&spawn.placed);
    let player: ObjectId = Self::find_player(&objects, name)?;
    let level: GameGraphLevel = objects
      .get_level(player)
      .and_then(|id| spawn.graph.get_levels().iter().find(|level| level.id == id))
      .cloned()
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "the actor of spawn '{name}' stands on no level of its game graph"
        ))
      })?;

    log::info!(
      "Spawn '{name}' holds {} of its {} objects, {} on the actor's level '{}', {} skipped, on a graph of {} vertices \
       and {} edges, read in {:.1?}",
      objects.get_records().len(),
      spawn.placed.total,
      objects.count_on_level(level.id),
      level.name,
      spawn.placed.skipped.len(),
      spawn.graph.len(),
      spawn.graph.count_edges(),
      started.elapsed()
    );

    for skipped in spawn.placed.skipped.iter().take(5) {
      log::warn!("Spawn object {} skipped: {}", skipped.index, skipped.reason);
    }

    Ok(Self {
      name: name.to_owned(),
      spawn,
      objects,
      player,
      level,
    })
  }

  /// Finds the player object in spawn `name`'s `objects`: its actor, as X-Ray spawns it for a new game.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the spawn holds no actor, which leaves the game no level to start on.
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
