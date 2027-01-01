use std::time::{Duration, Instant};

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigSource;
use xrf_game_contract::{CreatureType, CreatureTypes};
use xrf_game_graph::{GraphLevel, LevelId, WorldGraph};
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_simulation::SimulationCreature;

use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_placements::GamePlacements;
use crate::spawn::level::level_contents::LevelContents;

/// Start of a new game: the graph of its world, what its levels contain, the objects placed there and their registry,
/// the player (the actor placed) and the level the game opens on.
pub struct GameWorldStart {
  pub graph: WorldGraph,
  /// Contents of the levels, all of which a new game reads: squads start on patrols of every level.
  pub contents: BTreeMap<LevelId, LevelContents>,
  pub(crate) placed: GamePlacements,
  /// Objects of the opened level alone.
  pub(crate) level_placed: GamePlacements,
  pub objects: ObjectRegistry,
  pub(crate) player: ObjectId,
  /// Level the game opens on.
  pub level: GraphLevel,
}

impl GameWorldStart {
  /// Creates the start of a new game in the world of `graph` and the `contents` of its levels, with the objects that
  /// `definitions` place there. It opens on `level`, or without one on that of the actor. Logs what it holds, how long
  /// its objects took to create, and what `definitions` place on no level of it.
  ///
  /// Only a save that replaces the objects may open on another level than the actor's.
  ///
  /// # Errors
  ///
  /// Returns an error when `definitions` place no actor or two, or a creature without a section in `configs`, or when
  /// the world has no such `level`.
  pub fn place(
    graph: WorldGraph,
    contents: BTreeMap<LevelId, LevelContents>,
    definitions: &GameDefinitions,
    configs: &dyn ConfigSource,
    level: Option<&str>,
  ) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let placed: GamePlacements = definitions.place(&graph);

    for line in &placed.left_out {
      log::warn!("World: {line}");
    }

    let mut objects: ObjectRegistry = placed.create_objects(definitions, configs)?;
    let created: Duration = started.elapsed();
    let player: ObjectId = Self::find_player(&objects, &definitions.creatures.types)?;
    let level: GraphLevel = match level {
      Some(name) => graph
        .find_level(name)
        .ok_or_else(|| XrfError::invalid(format!("the world has no level '{name}' for the game to open on")))?,
      None => objects
        .get_level(player)
        .and_then(|id| graph.get_level(id))
        .ok_or_else(|| XrfError::invalid("the player stands on no level of the world"))?,
    }
    .clone();
    let level_placed: GamePlacements = contents
      .get(&level.id)
      .map(|contents| contents.place(&graph))
      .unwrap_or_default();

    definitions.entities.place_level_objects(&mut objects, &level_placed);

    log::info!(
      "World of {} levels, {} vertices and {} edges, with {} patrols and {} objects, {} on the opened level '{}' ({} \
       only while it is played), created in {created:.1?}",
      graph.get_levels().len(),
      graph.len(),
      graph.count_edges(),
      contents.values().map(|level| level.patrols.len()).sum::<usize>(),
      objects.get_records().len(),
      objects.count_on_level(level.id),
      level.name,
      level_placed.placements.len()
    );

    Ok(Self {
      graph,
      contents,
      placed,
      level_placed,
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

    // The placement's character part is for the actor placed, and `FactionAssignment` would give the new one its
    // faction.
    if let Some(key) = self
      .objects
      .get_records()
      .get(self.player)
      .and_then(|record| record.placement.as_ref())
    {
      self.placed.parts.characters.remove(key);
    }

    self.objects.set_entity(self.player, actor.clone());
    creature.set_rows(&mut self.objects, self.player, r#type);

    Ok(())
  }

  /// Returns the player among `objects`: the one creature that is an actor by `creature_types`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when no actor is placed or two are, since nothing says which of them is played.
  fn find_player(objects: &ObjectRegistry, creature_types: &CreatureTypes) -> XrfResult<ObjectId> {
    let mut actors = objects
      .get_creatures()
      .iter()
      .map(|(id, _)| id)
      .filter(|id| creature_types.find(objects, *id) == Some(CreatureType::Actor));
    let player: ObjectId = actors.next().ok_or_else(|| {
      XrfError::invalid(
        "the definitions place no actor on a level of the world, so the game has none to start on; 'xrf-game \
         import-xray-definitions' writes the levels and placements of one X-Ray spawn",
      )
    })?;

    if let Some(other) = actors.next() {
      let [first, second]: [&str; 2] =
        [player, other].map(|id| objects.get_records().get(id).map_or("", |record| record.name.as_str()));

      return Err(XrfError::invalid(format!(
        "the definitions place two actors, '{first}' and '{second}', so the player is not known"
      )));
    }

    Ok(player)
  }
}
