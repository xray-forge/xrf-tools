use std::sync::Arc;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_game_animation::AnimationConfig;
use xrf_game_ballistics::BulletMaterials;
use xrf_game_body::{HitBoxCache, SkeletonSource};
use xrf_game_collision::{Obstacles, ShellCache, ShellSource};
use xrf_game_health::CreatureVisualConfigs;
use xrf_game_movement::{CollisionMaterials, FlyMode, MovementConfig, MovementLadder, MovementModes};
use xrf_game_navigation::NavigationConfig;
use xrf_game_objects::ObjectRegistry;
use xrf_game_sound::MaterialSoundTable;
use xrf_game_weapons::WeaponConfigs;
use xrf_game_world::{GameWorld, RandomStreams};
use xrf_gamemtl::GameMtlFile;
use xrf_job::parallel::ThreadPool;

use crate::host::game_configs::GameConfigs;
use crate::phase::game_channels::GameChannels;
use crate::script::script_callbacks::ScriptCallbacks;
use crate::session::game_weapon_configs::GameWeaponConfigs;
use crate::spawn::game_start::GameStart;
use crate::state::game_caches::GameCaches;
use crate::state::game_level_state::GameLevelState;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::state::game_state_parts::GameStateParts;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::time::game_time::GameTime;

impl GameState {
  /// Builds a new game's state from its `start` and `parts`: the firearms timed by the hands, the bodies of online
  /// creatures and the shells of online props read ahead, and the player stood where the spawn placed it, so the loop's
  /// first frame counts the start as every later one does.
  ///
  /// # Errors
  ///
  /// Returns an internal error when the game holds no record of its player.
  pub(crate) fn of_start(start: GameStart, parts: GameStateParts<'_>) -> XrfResult<Self> {
    let GameStateParts {
      seed,
      mover,
      host,
      skeletons,
      shells,
      physics,
      map,
      pool,
    } = parts;
    // The level's physics and the player's material sounds both read the game materials.
    let materials: &GameMtlFile = host.get_materials();
    let configs: &GameConfigs = host.get_configs();
    let sound_table: MaterialSoundTable =
      MaterialSoundTable::of_materials(materials, MaterialSoundTable::ACTOR_MATERIAL);
    let ladders: Arc<[MovementLadder]> = start.ladders.get(start.graph_level);
    let navigation: NavigationConfig = NavigationConfig {
      locomotion: Arc::new(start.locomotion),
    };
    let weapons: Arc<WeaponConfigs> = Arc::new(GameWeaponConfigs::read(configs, &*skeletons));
    let hit_boxes: HitBoxCache = Self::read_hit_boxes(&start.objects, skeletons, materials, pool);
    let shells: ShellCache = Self::read_shells(&start.objects, shells, pool);
    let mut state: Self = Self {
      world: GameWorld {
        objects: start.objects,
        player: start.player,
        random: RandomStreams::new(seed),
        stores: GameStores {
          inventory: start.inventory_stores,
          ..GameStores::of_player(start.player, mover)
        },
      },
      progress: GameProgress {
        time: GameTime::new(start.clock),
      },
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
        creature_shapes: start.creature_shapes,
        configs: Some(Arc::clone(host.get_configs())),
        weapons,
        ballistics: start.ballistics,
        bullet_materials: BulletMaterials::of_materials(materials),
        health: start.health,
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
      caches: GameCaches {
        hit_boxes,
        shells,
        health_visuals: CreatureVisualConfigs::default(),
        custom_data: start.custom_data,
      },
      level: GameLevelState {
        name: start.level,
        physics,
        obstacles: Obstacles::default(),
        graph_level: start.graph_level,
        navigation_grid: map.grid,
        identity: map.identity,
        ladders,
        entered: 0,
      },
      hooks: start.hooks,
      script_callbacks: ScriptCallbacks::default(),
      use_asks: Vec::new(),
      channels: GameChannels::default(),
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

  /// The hitbox cache over the skeletons `skeletons` reads, its bone materials named by `materials`' ids, with the
  /// visual of every creature `objects` holds online read at once on `pool`, so the first steps read none, and later
  /// ones read ahead there.
  fn read_hit_boxes(
    objects: &ObjectRegistry,
    skeletons: Arc<dyn SkeletonSource>,
    materials: &GameMtlFile,
    pool: &Arc<ThreadPool>,
  ) -> HitBoxCache {
    let started: Instant = Instant::now();
    let mut hit_boxes: HitBoxCache = HitBoxCache::new(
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
      xrf_profiler::scope!("load hit boxes");
      hit_boxes.prefetch(visuals);
    });

    let (read, unread): (usize, usize) = hit_boxes.count();

    log::info!(
      "{read} visuals of online creatures read for their bodies, {unread} unread, in {:.1?}",
      started.elapsed()
    );

    hit_boxes
  }

  /// The shell cache over the visuals `visuals` reads, with the visual of every prop `objects` holds online read at once
  /// on `pool`, so the first steps read none, and later ones read ahead there.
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
}
