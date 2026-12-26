use std::sync::Arc;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_game_animation::AnimationConfig;
use xrf_game_ballistics::BulletMaterials;
use xrf_game_body::{BodyModelCache, SkeletonSource};
use xrf_game_collision::{Obstacles, ShellCache, ShellSource};
use xrf_game_config::{ConfigIssueLog, ConfigIssues};
use xrf_game_movement::{CollisionMaterials, FlyMode, MovementConfig, MovementLadder, MovementModes};
use xrf_game_navigation::{Crowd, NavigationConfig};
use xrf_game_objects::ObjectRegistry;
use xrf_game_sound::{MaterialSoundTable, SoundRangeCache, SoundRangeSource};
use xrf_game_weapons::WeaponConfigs;
use xrf_game_world::{GameWorld, RandomStreams};
use xrf_gamemtl::GameMtlFile;
use xrf_job::parallel::ThreadPool;

use crate::phase::game_channels::GameChannels;
use crate::script::script_callbacks::ScriptCallbacks;
use crate::spawn::config::game_weapon_configs::GameWeaponConfigs;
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
  /// Builds a new game's state from its `start` and `parts`: the firearms timed by the hands, the bodies of online
  /// creatures, the shells of online props and how far every sound its configs and materials name carries read ahead,
  /// and the player stood where the spawn placed it, so the loop's first frame counts the start as every later one
  /// does.
  ///
  /// # Errors
  ///
  /// Returns an internal error when the game holds no record of its player.
  pub fn of_start(start: GameStart, parts: GameStateParts<'_>) -> XrfResult<Self> {
    let GameStateParts {
      seed,
      rules,
      camera,
      mode,
      configs,
      materials,
      sounds,
      visuals,
      physics,
      map,
      pool,
    } = parts;
    let sound_table: MaterialSoundTable =
      MaterialSoundTable::of_materials(materials, MaterialSoundTable::ACTOR_MATERIAL);
    let ladders: Arc<[MovementLadder]> = start.ladders.get(start.graph_level);
    let navigation: NavigationConfig = NavigationConfig {
      locomotion: start.creatures.locomotions,
    };
    let mut weapon_issues: ConfigIssues = ConfigIssues::default();
    let weapons: Arc<WeaponConfigs> = Arc::new(GameWeaponConfigs::read(
      &*configs,
      &start.weapons,
      &*visuals.skeletons,
      &mut weapon_issues,
    ));

    ConfigIssueLog {
      target: module_path!(),
      subject: "Weapon config",
    }
    .log(&weapon_issues);

    let sound_ranges: SoundRangeCache = Self::read_sound_ranges(
      weapons
        .list_sounds()
        .chain(start.items.list_sounds())
        .chain(sound_table.list_sounds()),
      sounds,
      pool,
    );
    let GameLevelVisuals { skeletons, shells } = visuals;
    let body_models: BodyModelCache = Self::read_body_models(&start.objects, skeletons, materials, pool);
    let shells: ShellCache = Self::read_shells(&start.objects, shells, pool);
    let mut state: Self = Self {
      world: GameWorld {
        objects: start.objects,
        player: start.player,
        random: RandomStreams::new(seed),
        stores: GameStores {
          inventory: start.inventory_stores,
          ..GameStores::of_player(start.player, camera, mode)
        },
      },
      progress: GameProgress {
        time: GameTime::new(start.clock),
      },
      rules,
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
        creature_shapes: start.creatures.shapes,
        configs: Some(configs),
        weapons,
        ballistics: start.ballistics,
        bullet_materials: BulletMaterials::of_materials(materials),
        blasts: start.blasts,
        monster_attacks: start.creatures.attacks,
        staggers: start.creatures.staggers,
        health: start.health,
        perception: start.creatures.perceptions,
        attributes: start.attributes,
        effects: start.effects,
        animation: AnimationConfig {
          gaits: Arc::new(start.gaits),
          deaths: Arc::new(start.death_motions),
        },
        graph: start.graph,
        patrols: start.patrols,
        navigation,
        alife: start.alife,
        sound_table: Arc::new(sound_table),
        material_sounds: start.material_sounds,
        death_loot: start.death_loot,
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
        navigation_grid: map.grid,
        crowd: Crowd::default(),
        identity: map.identity,
        ladders,
        entered: 0,
      },
      hooks: start.hooks,
      script_callbacks: ScriptCallbacks::default(),
      channels: GameChannels::default(),
      pool: Some(Arc::clone(pool)),
    };

    // Movement starts at the level's camera; the actor is stood where the spawn placed it before the loop publishes its
    // first frame, so every frame counts the start alike and none is drawn as stood anew.
    if !state.teleport_player() {
      return Err(XrfError::internal(format!(
        "the game holds no record of its player {}",
        state.world.player
      )));
    }

    Ok(state)
  }

  /// The body model cache over the skeletons `skeletons` reads, its bone materials named by `materials`' ids, with the
  /// visual of every creature `objects` holds online read at once on `pool`, so the first steps read none, and later
  /// ones read ahead there.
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

  /// The shell cache over the visuals `visuals` reads, with the visual of every prop `objects` holds online read at
  /// once on `pool`, so the first steps read none, and later ones read ahead there.
  fn read_shells(objects: &ObjectRegistry, visuals: Arc<dyn ShellSource>, pool: &Arc<ThreadPool>) -> ShellCache {
    let started: Instant = Instant::now();
    let mut shells: ShellCache = ShellCache::new(visuals).with_pool(Arc::clone(pool));

    pool.install(|| {
      xrf_profiler::scope!("load shells");
      Obstacles::prefetch(objects, &mut shells);
    });

    log::info!(
      "{} visuals of online props read for their shells, {} giving none, in {:.1?}",
      shells.count_read(),
      shells.count_refused(),
      started.elapsed()
    );

    shells
  }

  /// The cache of how far sounds carry over what `sounds` reads, with every one of `references` read at once on `pool`,
  /// so the steps read only a sound no config or material names.
  fn read_sound_ranges<'a>(
    references: impl Iterator<Item = &'a str> + Send,
    sounds: Arc<dyn SoundRangeSource>,
    pool: &Arc<ThreadPool>,
  ) -> SoundRangeCache {
    let started: Instant = Instant::now();
    let mut sound_ranges: SoundRangeCache = SoundRangeCache::new(sounds);

    pool.install(|| {
      xrf_profiler::scope!("load sound ranges");
      sound_ranges.prefetch(references);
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
