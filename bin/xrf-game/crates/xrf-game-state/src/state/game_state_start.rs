use std::sync::Arc;
use std::time::Instant;

use xray_gamemtl::GameMtlFile;
use xrf_error::{XrfError, XrfResult};
use xrf_game_animation::AnimationConfig;
use xrf_game_ballistics::BulletMaterials;
use xrf_game_body::{BodyModelCache, SkeletonSource};
use xrf_game_collision::{Obstacles, ShellCache, ShellSource};
use xrf_game_config::{ConfigIssueLog, ConfigIssues};
use xrf_game_contract::MovementHeading;
use xrf_game_movement::{CollisionMaterials, FlyMode, MovementCamera, MovementConfig, MovementModes, WalkStance};
use xrf_game_navigation::{Crowd, NavigationConfig};
use xrf_game_objects::{ObjectPlace, ObjectRegistry};
use xrf_game_script::{LogicTimers, LogicTrace, RuleStates, ScriptCallbacks, WorldStateMachines};
use xrf_game_sound::{MaterialSoundTable, SoundRangeCache, SoundRangeSource};
use xrf_game_volumes::VolumeIndex;
use xrf_game_weapons::WeaponConfigs;
use xrf_game_world::{GameWorld, RandomStreams};
use xrf_job::parallel::ThreadPool;
use xrf_math::glam::Vec3;

use crate::difficulty::difficulty_values::DifficultyValues;
use crate::phase::game_channels::GameChannels;
use crate::spawn::config::game_weapon_configs::GameWeaponConfigs;
use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::game_start::GameStart;
use crate::state::game_caches::GameCaches;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::state::game_state_parts::GameStateParts;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::state::level::game_level_state::GameLevelState;
use crate::state::level::game_level_visuals::GameLevelVisuals;
use crate::time::game_time::GameTime;

impl GameState {
  /// Builds the state of a new game from its `start` and `parts`.
  ///
  /// It times the firearms by the hands' motions and reads ahead the bodies of online creatures, the shells of online
  /// props and the range of every sound its configs and materials name. The player stands where its placement put it,
  /// so the loop's first frame already counts that start.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a difficulty, a preset or a value of one in the rules that the definitions do not
  /// take, or an internal error when the game has no record of its player.
  pub fn of_start(start: GameStart, parts: GameStateParts<'_>) -> XrfResult<Self> {
    let GameStateParts {
      seed,
      mut rules,
      mode,
      configs,
      materials,
      sounds,
      visuals,
      physics,
      map,
      pool,
    } = parts;

    let camera: MovementCamera = Self::find_start_camera(&start)?;

    start.difficulties.complete(&mut rules.difficulties);

    let difficulty: DifficultyValues = start
      .difficulties
      .join(&rules.difficulties, start.facts.get_definition_names())
      .map_err(|error| XrfError::invalid(format!("the game cannot start: {error}")))?;
    let sound_table: MaterialSoundTable =
      MaterialSoundTable::of_materials(materials, MaterialSoundTable::ACTOR_MATERIAL);
    let volumes: VolumeIndex = VolumeIndex::new(start.volumes);
    let navigation: NavigationConfig = NavigationConfig {
      locomotion: start.creatures.locomotions,
    };
    let mut weapon_issues: ConfigIssues = ConfigIssues::default();
    // The hands' clips are in many files, read in parallel only on a pool. So are the definitions of all models, when
    // nothing has read them before.
    let weapons: Arc<WeaponConfigs> = Arc::new(pool.install(|| {
      xrf_profiler::scope!("load weapons");
      GameWeaponConfigs::read(
        &*configs,
        &start.weapons,
        start.entities.get_object_section(&start.objects, start.player),
        &*visuals.skeletons,
        &mut weapon_issues,
      )
    }));

    ConfigIssueLog {
      target: module_path!(),
      subject: "Weapon config",
    }
    .log(&weapon_issues);

    let sound_ranges: SoundRangeCache = Self::read_sound_ranges(
      weapons
        .list_sounds()
        .chain(start.items.list_sounds())
        .chain(start.explosions.list_sounds()),
      sound_table.list_sounds(),
      sounds,
      pool,
    );
    let GameLevelVisuals { skeletons, shells } = visuals;
    let body_models: BodyModelCache = Self::read_body_models(&start.objects, skeletons, materials, pool);
    let shells: ShellCache = Self::read_shells(&start.objects, &start.entities, shells, pool);
    let mut state: Self = Self {
      world: GameWorld {
        objects: start.objects,
        player: start.player,
        random: RandomStreams::new(seed),
        stores: GameStores {
          inventory: start.inventory_stores,
          factions: start.factions,
          ..GameStores::of_player(start.player, camera, mode)
        },
      },
      progress: GameProgress {
        time: GameTime::new(start.clock),
        facts: start.world_facts,
        world_rules: RuleStates::default(),
        state_machines: WorldStateMachines::default(),
        transfers: Vec::new(),
        life_changes: Vec::new(),
        emitted_events: Vec::new(),
      },
      rules,
      difficulty,
      static_data: Arc::new(GameStaticData {
        movement: MovementConfig {
          modes: MovementModes {
            fly: FlyMode::default(),
            walk: start.player_config.walk,
          },
          materials: CollisionMaterials::of_materials(materials),
        },
        stamina: start.player_config.stamina,
        metabolism: start.player_config.metabolism,
        inventory: start.inventory,
        items: start.items,
        creature_types: start.creatures.types,
        creature_species: start.creatures.species,
        creature_shapes: start.creatures.shapes,
        entities: start.entities,
        lights: start.lights,
        configs: Some(configs),
        weapons,
        ballistics: start.ballistics,
        bullet_materials: BulletMaterials::of_materials(materials),
        explosions: start.explosions,
        projectiles: start.projectiles,
        monster_attacks: start.creatures.attacks,
        staggers: start.creatures.staggers,
        health: start.health,
        perception: start.creatures.perceptions,
        attributes: start.attributes,
        effects: start.effects,
        facts: start.facts,
        events: start.events,
        world_rules: start.world_rules,
        state_machines: start.state_machines,
        animation: AnimationConfig {
          gaits: Arc::new(start.gaits),
          deaths: Arc::new(start.death_motions),
        },
        graph: start.graph,
        navigation,
        alife: start.alife,
        sound_table: Arc::new(sound_table),
        material_sounds: start.material_sounds,
        death_loot: start.death_loot,
        loot_counts: start.loot_counts,
        body_zones: start.body_zones,
        damage_types: start.damage_types,
        relations: start.relations,
        difficulties: start.difficulties,
        body_release: start.body_release,
        characters: start.characters,
        engine: start.engine,
      }),
      caches: GameCaches::new(body_models, shells, sound_ranges, start.custom_data),
      level: GameLevelState {
        name: start.level,
        physics,
        obstacles: Obstacles::default(),
        graph_level: start.graph_level,
        navigation_mesh: map.mesh,
        crowd: Crowd::default(),
        identity: map.identity,
        contents: start.contents,
        volumes,
        entered: 0,
      },
      hooks: start.hooks,
      script_callbacks: ScriptCallbacks::default(),
      logic_timers: LogicTimers::default(),
      logic_trace: LogicTrace::default(),
      channels: GameChannels::default(),
      pool: Some(Arc::clone(pool)),
    };

    state.world.objects.forget_creation();

    Ok(state)
  }

  /// Returns the eye of the player standing where `start` places it, level and facing as the placement does.
  ///
  /// # Errors
  ///
  /// Returns an internal error when the start has no record of its player.
  fn find_start_camera(start: &GameStart) -> XrfResult<MovementCamera> {
    let place: ObjectPlace = start
      .objects
      .get_place(start.player)
      .ok_or_else(|| XrfError::internal(format!("the game holds no record of its player {}", start.player)))?;
    let eye: f32 = start.player_config.walk.get_eye_height(WalkStance::Standing);

    Ok(MovementCamera::facing(
      place.position + Vec3::Y * eye,
      MovementHeading::of_angles(place.direction),
    ))
  }

  /// Creates the body model cache over `skeletons`, with bone materials named by the ids in `materials`. Visuals of
  /// online creatures are read at once on `pool`, and later ones are read ahead there.
  fn read_body_models(
    objects: &ObjectRegistry,
    skeletons: Arc<dyn SkeletonSource>,
    materials: &GameMtlFile,
    pool: &Arc<ThreadPool>,
  ) -> BodyModelCache {
    let started: Instant = Instant::now();
    let mut body_models: BodyModelCache = BodyModelCache::new(
      skeletons,
      materials
        .materials
        .iter()
        .filter_map(|material| Some((material.name.clone(), u16::try_from(material.id).ok()?)))
        .collect(),
    )
    .with_pool(Arc::clone(pool));
    let visuals: Vec<&str> = objects
      .get_online()
      .iter()
      .filter(|(id, _)| objects.get_creatures().get(*id).is_some())
      .filter_map(|(id, _)| Some(&*objects.get_visuals().get(id)?.name))
      .collect();

    pool.install(|| {
      xrf_profiler::scope!("load body models");
      body_models.prefetch(visuals);
    });

    let (read, unread): (usize, usize) = body_models.count();

    log::info!(
      "{read} visuals of online creatures read for their bodies, {unread} unread, in {:.1?}",
      started.elapsed()
    );

    body_models
  }

  /// Creates the shell cache over `visuals`. Visuals of online props are read at once on `pool`, and later ones are
  /// read ahead there.
  fn read_shells(
    objects: &ObjectRegistry,
    entities: &GameEntities,
    visuals: Arc<dyn ShellSource>,
    pool: &Arc<ThreadPool>,
  ) -> ShellCache {
    let started: Instant = Instant::now();
    let mut shells: ShellCache = ShellCache::new(visuals).with_pool(Arc::clone(pool));

    pool.install(|| {
      xrf_profiler::scope!("load shells");
      Obstacles::prefetch(objects, entities.get_solids(), &mut shells);
    });

    log::info!(
      "{} visuals of online props read for their shells, {} giving none, in {:.1?}",
      shells.count_read(),
      shells.count_refused(),
      started.elapsed()
    );

    shells
  }

  /// Creates the cache of sound ranges over `sounds`, with the definitions `names` and the recordings at `paths` read
  /// at once on `pool`. Steps then read only sounds that a script names.
  fn read_sound_ranges<'a>(
    names: impl Iterator<Item = &'a str> + Send,
    paths: impl Iterator<Item = &'a str> + Send,
    sounds: Arc<dyn SoundRangeSource>,
    pool: &Arc<ThreadPool>,
  ) -> SoundRangeCache {
    let started: Instant = Instant::now();
    let mut sound_ranges: SoundRangeCache = SoundRangeCache::new(sounds);

    pool.install(|| {
      xrf_profiler::scope!("load sound ranges");
      sound_ranges.prefetch(names, paths);
    });

    log::info!(
      "{} sounds read for how far creatures hear them, {} not reading, in {:.1?}",
      sound_ranges.count_read(),
      sound_ranges.count_refused(),
      started.elapsed()
    );

    sound_ranges
  }
}
