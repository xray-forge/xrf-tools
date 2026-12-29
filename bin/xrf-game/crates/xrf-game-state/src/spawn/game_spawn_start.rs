use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigSource;
use xrf_game_contract::{CreatureType, CreatureTypes};
use xrf_game_graph::GraphLevel;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_simulation::SimulationCreature;

use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_placements::GamePlacements;
use crate::spawn::game_spawn::GameSpawn;

/// Start of a new game: its spawn, the objects placed in it and their registry, the player (the actor placed) and the
/// level the actor stands on.
pub struct GameSpawnStart {
  /// Name of the spawn.
  pub name: String,
  pub spawn: GameSpawn,
  pub placed: GamePlacements,
  pub objects: ObjectRegistry,
  pub(crate) player: ObjectId,
  /// Graph level of the actor's game vertex.
  pub level: GraphLevel,
}

impl GameSpawnStart {
  /// Creates the start of a new game in the levels of `spawn` named `name`, with the objects that `definitions` place
  /// there. Logs its contents, how long its objects took to create, and what `definitions` place on no level of it.
  ///
  /// # Errors
  ///
  /// Returns an error when `definitions` place no actor or two, or a creature without a section in `configs`.
  pub fn of_spawn(
    name: &str,
    spawn: GameSpawn,
    definitions: &GameDefinitions,
    configs: &dyn ConfigSource,
  ) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let placed: GamePlacements = definitions.place(&spawn.graph);

    for line in &placed.left_out {
      log::warn!("Spawn '{name}': {line}");
    }

    let objects: ObjectRegistry = placed.create_objects(definitions, configs)?;
    let created: Duration = started.elapsed();
    let player: ObjectId = Self::find_player(&objects, &definitions.creatures.types, name)?;
    let level: GraphLevel = objects
      .get_level(player)
      .and_then(|id| spawn.graph.get_level(id))
      .cloned()
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "the player stands on no level of the game graph of spawn '{name}'"
        ))
      })?;

    log::info!(
      "Spawn '{name}' places {} objects, {} on the actor's level '{}', and {} patrols, on a graph of {} vertices and {} edges, \
       created in {created:.1?}",
      objects.get_records().len(),
      objects.count_on_level(level.id),
      level.name,
      placed.patrols.len(),
      spawn.graph.len(),
      spawn.graph.count_edges()
    );

    Ok(Self {
      name: name.to_owned(),
      spawn,
      placed,
      objects,
      player,
      level,
    })
  }

  /// Makes the player a new creature of the entity `actor`, on the place of the actor placed. The same entity
  /// leaves it as it was placed.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an entity that is no actor, or without a section in `system.ltx`.
  pub fn set_actor(
    &mut self,
    actor: &EntityName,
    definitions: &GameDefinitions,
    configs: &dyn ConfigSource,
  ) -> XrfResult<()> {
    if self.objects.get_entity(self.player) == Some(actor) {
      return Ok(());
    }

    let r#type: Option<CreatureType> = definitions.creatures.types.get(actor);

    if r#type != Some(CreatureType::Actor) {
      return Err(XrfError::invalid(format!(
        "the player cannot be '{actor}': no entity of that name is a creature of the type 'actor'"
      )));
    }

    let creature: SimulationCreature = definitions.entities.read_creature(actor, configs).ok_or_else(|| {
      XrfError::invalid(format!(
        "the player cannot be '{actor}': system.ltx has no section of that name"
      ))
    })?;

    self.objects.set_entity(self.player, actor.clone());
    creature.set_rows(&mut self.objects, self.player, r#type);

    Ok(())
  }

  /// Returns the player among `objects`, placed in spawn `name`: the one creature that is an actor by `creature_types`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when no actor is placed or two are, since nothing says which of them is played.
  fn find_player(objects: &ObjectRegistry, creature_types: &CreatureTypes, name: &str) -> XrfResult<ObjectId> {
    let mut actors = objects
      .get_creatures()
      .iter()
      .map(|(id, _)| id)
      .filter(|id| creature_types.find(objects, *id) == Some(CreatureType::Actor));
    let player: ObjectId = actors.next().ok_or_else(|| {
      XrfError::invalid(format!(
        "the definitions place no actor on a level of spawn '{name}', so the game has none to start on; 'xrf-game \
         import-xray-definitions' writes the placements of one X-Ray spawn"
      ))
    })?;

    if let Some(other) = actors.next() {
      let [first, second]: [&str; 2] =
        [player, other].map(|id| objects.get_records().get(id).map_or("", |record| record.name.as_str()));

      return Err(XrfError::invalid(format!(
        "the definitions place two actors in spawn '{name}', '{first}' and '{second}', so the player is not known"
      )));
    }

    Ok(player)
  }
}
