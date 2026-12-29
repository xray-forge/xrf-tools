use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_game_config::{ConfigIssues, ConfigSource};
use xrf_game_contract::{CreatureType, CreatureTypes};
use xrf_game_graph::GraphLevel;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_simulation::SimulationCreature;

use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_spawn::GameSpawn;
use crate::spawn::placement::placement_report::PlacementReport;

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
  /// Creates the start of a new game from `spawn` named `name`, whose objects `definitions` describe and to which they
  /// add their own. Logs its contents, how long its objects took to create, and what of `definitions` does not fit it.
  ///
  /// A saved game (`is_saved`) has a world of its own, so what does not fit stops only a new one.
  ///
  /// # Errors
  ///
  /// Returns an error for a spawn without an actor by its creature definition, with two, or with one on no level of the
  /// spawn's graph. Returns one too for a new game with a placement of `definitions` refused.
  pub fn of_spawn(name: &str, mut spawn: GameSpawn, definitions: &GameDefinitions, is_saved: bool) -> XrfResult<Self> {
    let started: Instant = Instant::now();

    let PlacementReport { left_out, refused } = definitions.placements.place_in(&mut spawn);

    if !is_saved && !refused.is_empty() {
      return Err(XrfError::invalid(refused.join("; ")));
    }

    for line in left_out.iter().chain(&refused) {
      log::warn!("Spawn '{name}': {line}");
    }

    let objects: ObjectRegistry = spawn.create_objects(definitions);
    let created: Duration = started.elapsed();
    let player: ObjectId = Self::find_player(&objects, &definitions.creatures.types, name)?;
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
      "Spawn '{name}' places {} objects, {} on the actor's level '{}', on a graph of {} vertices and {} edges, \
       created in {created:.1?}",
      objects.get_records().len(),
      objects.count_on_level(level.id),
      level.name,
      spawn.graph.len(),
      spawn.graph.count_edges()
    );

    if let Some(undeclared) = spawn.describe_undeclared(definitions) {
      log::warn!("Spawn '{name}': {undeclared}");
    }

    Ok(Self {
      name: name.to_owned(),
      spawn,
      objects,
      player,
      level,
    })
  }

  /// Makes the player a new creature of the entity `actor`, on the place where the spawn has its own. The same entity
  /// leaves it as the spawn placed it.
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

    let mut issues: ConfigIssues = ConfigIssues::default();
    let creature: SimulationCreature = configs
      .get_system()
      .require_section(definitions.entities.get_section(actor), &mut issues)
      .map(|mut section| SimulationCreature::read(&mut section))
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "the player cannot be '{actor}': system.ltx has no section of that name"
        ))
      })?;

    self.objects.set_entity(self.player, actor.clone());
    creature.set_rows(&mut self.objects, self.player, r#type);

    Ok(())
  }

  /// Returns the player among `objects`: the one creature of spawn `name` that is an actor by `creature_types`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the spawn holds no actor or two, since nothing says which of them is played.
  fn find_player(objects: &ObjectRegistry, creature_types: &CreatureTypes, name: &str) -> XrfResult<ObjectId> {
    let mut actors = objects
      .get_creatures()
      .iter()
      .map(|(id, _)| id)
      .filter(|id| creature_types.find(objects, *id) == Some(CreatureType::Actor));
    let player: ObjectId = actors.next().ok_or_else(|| {
      XrfError::invalid(format!(
        "spawn '{name}' holds no actor, so the game has no level to start on"
      ))
    })?;

    if let Some(other) = actors.next() {
      let [first, second]: [&str; 2] =
        [player, other].map(|id| objects.get_records().get(id).map_or("", |record| record.name.as_str()));

      return Err(XrfError::invalid(format!(
        "spawn '{name}' holds two actors, '{first}' and '{second}', so the player is not known"
      )));
    }

    Ok(player)
  }
}
