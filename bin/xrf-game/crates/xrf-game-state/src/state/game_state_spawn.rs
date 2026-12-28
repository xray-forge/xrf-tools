use xray_spawn::{AlifeClass, ClsId};
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_game_navigation::NavigationLocation;
use xrf_game_objects::{ObjectId, ObjectPlace};
use xrf_game_simulation::SimulationCreature;
use xrf_math::glam::Vec3;

use crate::state::game_spawn_command::GameSpawnCommand;
use crate::state::game_spawn_error::GameSpawnError;
use crate::state::game_state::GameState;

impl GameState {
  /// Distance in metres from the player to a spawned creature, along the view.
  const SPAWN_AHEAD: f32 = 4.0;

  /// Creates the monster or stalker of `command` online ahead of the player, on the AI map's ground where it reaches.
  ///
  /// It is named and switched as X-Ray does for an object created by `alife():create`, then completed by
  /// [`Self::make_creature`] at full health. A stalker gets a character and supplies, which come online with it. Its
  /// body is made at the next body step.
  ///
  /// # Errors
  ///
  /// Returns an error, creating nothing, without configs, a player or a free id, and for a section without a visual or
  /// a known monster or stalker class.
  pub(crate) fn spawn(&mut self, command: &GameSpawnCommand) -> Result<ObjectId, GameSpawnError> {
    let section: &str = &command.section;
    let (class, creature): (ClsId, SimulationCreature) = self.read_spawned(section)?;
    let alife_class: AlifeClass = AlifeClass::from_cls_id(&class);

    if !matches!(
      alife_class,
      AlifeClass::SeMonster | AlifeClass::ClearSkySeMonster | AlifeClass::SeStalker
    ) {
      return Err(GameSpawnError::NotCreature {
        section: String::from(section),
      });
    }

    let place: ObjectPlace = self.find_spawn_place()?;
    let id: ObjectId = self
      .world
      .objects
      .create_in_play(section, &class, place)
      .ok_or(GameSpawnError::NoFreeId)?;

    for issue in self.make_creature(id, &creature) {
      log::warn!("Spawned [{section}] {id}: {issue}");
    }

    self.world.objects.bring_online(id, self.progress.time.get_tick());

    Ok(id)
  }

  /// Returns the class of `section` in `system.ltx` and its creature config, which must name a visual.
  fn read_spawned(&self, section: &str) -> Result<(ClsId, SimulationCreature), GameSpawnError> {
    let system: &ConfigFile = self
      .static_data
      .configs
      .as_ref()
      .ok_or(GameSpawnError::NoConfigs)?
      .get_system();
    let mut issues: ConfigIssues = ConfigIssues::default();
    let no_class = || GameSpawnError::NoClass {
      section: String::from(section),
    };
    let mut reader: ConfigReader<'_, '_> = system.require_section(section, &mut issues).ok_or_else(no_class)?;
    let class: ClsId = reader
      .read::<String>("class")
      .and_then(|class| ClsId::from_class_name(&class))
      .ok_or_else(no_class)?;
    let creature: SimulationCreature = SimulationCreature::read(&mut reader);

    if creature.visual.is_none() {
      return Err(GameSpawnError::NoVisual {
        section: String::from(section),
      });
    }

    Ok((class, creature))
  }

  /// Returns the place of a spawned creature: [`Self::SPAWN_AHEAD`] along the player's horizontal view, facing as a
  /// created object does. It is on the AI map's ground, or at the player's height and vertices where the map does not
  /// reach.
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
    let ground: Option<NavigationLocation> = self
      .level
      .navigation_grid
      .as_ref()
      .and_then(|grid| grid.project_point(ahead, standing.level_vertex));

    let (position, level_vertex): (Vec3, Option<u32>) = match ground {
      Some(ground) => (ground.position, Some(ground.level_vertex)),
      None => (ahead, standing.level_vertex),
    };

    Ok(ObjectPlace {
      position,
      direction: Vec3::ZERO,
      level_vertex,
      ..standing
    })
  }
}
