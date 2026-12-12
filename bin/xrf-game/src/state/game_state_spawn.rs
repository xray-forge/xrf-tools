use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader, ConfigSource};
use xrf_game_navigation::NavigationLocation;
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_game_simulation::SimulationCreature;
use xrf_math::glam::Vec3;
use xrf_spawn::{AlifeClass, ClsId};

use crate::host::game_configs::GameConfigs;
use crate::state::game_spawn_command::GameSpawnCommand;
use crate::state::game_spawn_error::GameSpawnError;
use crate::state::game_state::GameState;

impl GameState {
  /// How far ahead of the player's view a spawned creature stands, in metres.
  const SPAWN_AHEAD: f32 = 4.0;

  /// Creates the monster or stalker `command` names online ahead of the player, on the AI map's ground where it
  /// reaches, as `alife():create` creates one: named and switched as X-Ray names and switches a created object, then
  /// made as every creature is ([`Self::make_creature`]): at full health in its section's visual, a stalker with a
  /// specific character and its supplies, which come online with it. Its body comes at the next body step.
  ///
  /// # Errors
  ///
  /// Returns why nothing was created: no configs, a section without a known monster or stalker class or a visual, no
  /// player or no free id.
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
    let objects: &mut ObjectRegistry = &mut self.world.objects;
    let id: ObjectId = objects
      .create(
        ObjectRecord {
          section: String::from(section),
          name: String::new(),
          class,
          position: place.position,
          direction: Vec3::ZERO,
          game_vertex: place.game_vertex,
          level_vertex: place.level_vertex,
          story_id: None,
          spawn_id: ObjectRecord::NO_SPAWN_ID,
          switching: ObjectSwitching::of_class(alife_class, ObjectSwitching::CREATED_FLAGS),
        },
        place.level,
      )
      .ok_or(GameSpawnError::NoFreeId)?;

    objects.set_name(id, ObjectRecord::name_created(section, id));

    for issue in self.make_creature(id, &creature) {
      log::warn!("Spawned [{section}] {id}: {issue}");
    }

    self.world.objects.bring_online(id, self.progress.time.get_tick());

    Ok(id)
  }

  /// The class `system.ltx` gives `section` and what it makes a creature with, which must name a visual.
  fn read_spawned(&self, section: &str) -> Result<(ClsId, SimulationCreature), GameSpawnError> {
    let configs: &GameConfigs = self.static_data.configs.as_deref().ok_or(GameSpawnError::NoConfigs)?;
    let system: &ConfigFile = configs.get_system();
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

  /// Where a spawned monster stands: [`Self::SPAWN_AHEAD`] along the player's view in the level's plane, on the AI
  /// map's ground where it reaches, else at the player's height on its vertices.
  fn find_spawn_place(&self) -> Result<ObjectPlace, GameSpawnError> {
    let standing: ObjectPlace = self
      .world
      .objects
      .get_place(self.world.player)
      .ok_or(GameSpawnError::NoPlayer)?;
    let forward: Vec3 = self
      .get_player_mover()
      .map_or(Vec3::Z, |mover| mover.get_camera().get_forward())
      * Vec3::new(1.0, 0.0, 1.0);
    let ahead: Vec3 = standing.position + forward.normalize_or(Vec3::Z) * Self::SPAWN_AHEAD;
    let ground: Option<NavigationLocation> = self
      .level
      .navigation_grid
      .as_ref()
      .and_then(|grid| grid.project_point(ahead, standing.level_vertex));

    Ok(match ground {
      Some(ground) => ObjectPlace {
        position: ground.position,
        level_vertex: Some(ground.level_vertex),
        ..standing
      },
      None => ObjectPlace {
        position: ahead,
        ..standing
      },
    })
  }
}
