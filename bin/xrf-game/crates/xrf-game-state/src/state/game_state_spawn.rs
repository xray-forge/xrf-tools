use xrf_game_config::{ConfigIssues, ConfigReader};
use xrf_game_contract::CreatureType;
use xrf_game_objects::{EntityName, ObjectId, ObjectPlace};
use xrf_game_simulation::SimulationCreature;
use xrf_math::glam::Vec3;

use crate::state::game_spawn_command::GameSpawnCommand;
use crate::state::game_spawn_error::GameSpawnError;
use crate::state::game_state::GameState;

impl GameState {
  /// Distance in metres from the player to a spawned creature, along the view.
  const SPAWN_AHEAD: f32 = 4.0;

  /// Creates the monster or stalker of `command` online ahead of the player, on the level's ground where it reaches.
  ///
  /// It is named and switched as X-Ray does for an object created by `alife():create`, then completed by
  /// [`Self::make_creature`] at full health. A stalker gets a character and supplies, which come online with it. Its
  /// body is made at the next body step.
  ///
  /// # Errors
  ///
  /// Returns an error, creating nothing, without configs, a player or a free id, and for an entity that is neither a
  /// monster nor a stalker, or whose config section is missing or names no visual.
  pub(crate) fn spawn(&mut self, command: &GameSpawnCommand) -> Result<ObjectId, GameSpawnError> {
    let entity: &EntityName = &command.entity;

    if !matches!(
      self.static_data.creature_types.get(entity),
      Some(CreatureType::Monster | CreatureType::Stalker)
    ) {
      return Err(GameSpawnError::NotCreature { entity: entity.clone() });
    }

    let creature: SimulationCreature = self.read_spawned(entity)?;
    let place: ObjectPlace = self.find_spawn_place()?;
    let id: ObjectId = self
      .world
      .objects
      .create_in_play(entity, place)
      .ok_or(GameSpawnError::NoFreeId)?;

    for issue in self.make_creature(id, &creature) {
      log::warn!("Spawned '{entity}' {id}: {issue}");
    }

    self.world.objects.bring_online(id, self.progress.time.get_tick());

    Ok(id)
  }

  /// Returns the config of a creature of `entity`, from its section of `system.ltx`, which must name a visual.
  fn read_spawned(&self, entity: &EntityName) -> Result<SimulationCreature, GameSpawnError> {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let mut reader: ConfigReader<'_, '_> = self
      .static_data
      .configs
      .as_ref()
      .ok_or(GameSpawnError::NoConfigs)?
      .get_system()
      .require_section(self.static_data.entities.get_section(entity), &mut issues)
      .ok_or_else(|| GameSpawnError::NoSection { entity: entity.clone() })?;
    let creature: SimulationCreature = SimulationCreature::read(&mut reader);

    if creature.visual.is_none() {
      return Err(GameSpawnError::NoVisual { entity: entity.clone() });
    }

    Ok(creature)
  }

  /// Returns the place of a spawned creature: [`Self::SPAWN_AHEAD`] along the player's horizontal view, facing as a
  /// created object does. It is on the navigation mesh, or at the player's height where the mesh does not reach.
  fn find_spawn_place(&self) -> Result<ObjectPlace, GameSpawnError> {
    let standing: ObjectPlace = self
      .world
      .objects
      .get_place(self.world.player)
      .ok_or(GameSpawnError::NoPlayer)?;
    let forward: Vec3 = self
      .get_player_body()
      .map_or(Vec3::Z, |body| body.get_camera().get_forward())
      * Vec3::new(1.0, 0.0, 1.0);
    let ahead: Vec3 = standing.position + forward.normalize_or(Vec3::Z) * Self::SPAWN_AHEAD;

    Ok(ObjectPlace {
      position: self
        .level
        .navigation_mesh
        .as_ref()
        .and_then(|mesh| mesh.find_ground(ahead, 0.0))
        .map_or(ahead, |ground| ground.position),
      direction: Vec3::ZERO,
      ..standing
    })
  }
}
