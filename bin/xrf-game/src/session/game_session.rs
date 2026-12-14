use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use rayon::ThreadPool;
use xrf_build_info::build_info;
use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::AlifeData;
use xrf_game_animation::AnimationConfig;
use xrf_game_ballistics::BulletMaterials;
use xrf_game_body::{HitBoxCache, SkeletonSource};
use xrf_game_collision::{Obstacles, ShellCache, ShellSource};
use xrf_game_config::ConfigSource;
use xrf_game_health::CreatureVisualConfigs;
use xrf_game_loop::{LoopRoundTrip, LoopSession};
use xrf_game_movement::{CollisionMaterials, FlyMode, MovementConfig, MovementLadder, MovementModes, Mover};
use xrf_game_navigation::{LocomotionConfig, NavigationConfig};
use xrf_game_objects::ObjectRegistry;
use xrf_game_save::{SaveFile, SaveHeader, SaveRead};
use xrf_game_sound::MaterialSoundTable;
use xrf_game_weapons::WeaponConfigs;
use xrf_game_world::{GameWorld, RandomStreams};
use xrf_gamemtl::GameMtlFile;
use xrf_level_source::{LevelEnvironment, LevelRenderSource};
use xrf_physics::PhysicsWorld;
use xrf_world::WorldLevelSource;

use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::input::game_controls::GameControls;
use crate::level::game_level::GameLevel;
use crate::level::game_visual_source::GameVisualSource;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_presentation_start::GamePresentationStart;
use crate::phase::game_channels::GameChannels;
use crate::record::game_recorder::GameRecorder;
use crate::record::game_recording_file::GameRecordingFile;
use crate::record::game_recording_header::GameRecordingHeader;
use crate::record::game_replay::GameReplay;
use crate::record::game_replay_session::GameReplaySession;
use crate::record::game_replay_verdict::GameReplayVerdictSlot;
use crate::save::game_save_codec::GameSaveCodec;
use crate::save::game_save_context::GameSaveContext;
use crate::save::game_save_load::GameSaveLoad;
use crate::save::game_save_round_trip::GameSaveRoundTrip;
use crate::script::script_callbacks::ScriptCallbacks;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_level_map::GameLevelMap;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_weapon_configs::GameWeaponConfigs;
use crate::sound::game_sound_cues::GameSoundCues;
use crate::spawn::game_ladders::GameLadders;
use crate::spawn::game_spawn_start::GameSpawnStart;
use crate::spawn::game_start::GameStart;
use crate::state::game_level_state::GameLevelState;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::time::game_time::GameTime;
use crate::view::camera_effects::game_camera_effects_config::GameCameraEffectsConfig;
use crate::visual::game_hands::GameHands;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::visual::game_player_hud::GamePlayerHud;

/// Everything a load opens before the loop steps, with the run's host (tree, configs, materials, audio server): the
/// world level source and the game state. It knows nothing of the window, render thread or loop.
pub struct GameSession {
  pub host: Arc<GameHost>,
  /// Level source for the world.
  pub source: Arc<dyn WorldLevelSource>,
  /// Level environment for weather presentation; `None` when it does not read.
  pub environment: Option<Arc<LevelEnvironment>>,
  /// Game state on the level, taken by the loop.
  pub state: GameState,
  /// Plays the sounds the loop chose.
  pub sound_cues: GameSoundCues,
  /// Camera effects over the actor's drawn view.
  pub(crate) camera_effects: GameCameraEffectsConfig,
  /// The HUD's crosshair.
  pub(crate) crosshair: GameCrosshairConfig,
  /// Tree controls, under the player bindings.
  pub controls: GameControls,
  /// Looks of online objects, used by presentation to place them in the level.
  pub object_visuals: Arc<GameObjectVisuals>,
  /// The player's first-person hands and weapon, drawn by presentation.
  pub(crate) player_hud: Arc<GamePlayerHud>,
  /// Loop command source and watcher: live and unwatched unless the request records or replays. The loop starter sets
  /// whom it wakes.
  pub loop_session: LoopSession<GameState>,
  /// Requested recording, so presentation can name the file; `None` for a live session.
  pub recording: Option<GameRecordingRequest>,
  /// Verdict a replay's check sets at the recording's end; `None` without a replay.
  pub replay_verdict: Option<GameReplayVerdictSlot>,
  /// Level name from the request.
  pub level: String,
  /// Reads the levels the game moves to.
  pub levels: GameLevelLoader,
  /// What the session's saves name the game by.
  pub(crate) save_context: Arc<GameSaveContext>,
  /// The tick the loop steps on from: 0 for a new game, a save's own tick for a saved one.
  pub tick: u64,
}

impl GameSession {
  /// Opens what `request` asks from `spawn` with the run's `host`: the actor's level, the new game, level physics and
  /// navigation grid, read in parallel on `pool` with each stage reported to `progress`.
  ///
  /// # Errors
  ///
  /// Returns an error for a recording that cannot be written or does not read, or an unreadable level, config or
  /// collision.
  pub(crate) fn open(
    request: &GameLoadRequest,
    host: Arc<GameHost>,
    spawn: GameSpawnStart,
    pool: &Arc<ThreadPool>,
    progress: &GameLoadProgress,
  ) -> XrfResult<Self> {
    let (seed, saved): (u64, Option<Arc<SaveRead>>) = match &request.game {
      GameLoadSource::New { seed } => (*seed, None),
      GameLoadSource::Saved { name: _, read } => {
        if let Some(GameRecordingRequest::Replay { .. }) = &request.recording {
          return Err(XrfError::unsupported(
            "a replay starts as its recording did, not from a save",
          ));
        }

        (read.file.header.seed, Some(Arc::clone(read)))
      }
    };
    // Kept apart from the spawn, which the new game's read takes.
    let level_name: &str = &spawn.level.name.clone();
    let started: Instant = Instant::now();
    // First, so a recording that cannot be written or does not read, or a replay of another spawn, stops the load before
    // the level is read; the replay before the recorder, so one that does not read leaves no new file.
    let (mut replay, record): (Option<GameReplay>, Option<&PathBuf>) = match &request.recording {
      Some(GameRecordingRequest::Record(file)) => (None, Some(file)),
      Some(GameRecordingRequest::Replay { file, record, .. }) => (Some(GameReplay::read(file)?), record.as_ref()),
      None => (None, None),
    };

    if let Some(replay) = &replay {
      replay.get_header().check_spawn(spawn.spawn.guid)?;
    }

    let recording: Option<GameRecordingFile> = record
      .map(|file| GameRecordingFile::create(file, &GameRecordingHeader::of(request, seed, spawn.spawn.guid)))
      .transpose()?;

    if saved.is_none() {
      log::info!("New game seed {seed}; start {} {seed} starts the same game", spawn.name);
    }

    let tree: &GameFileSystem = host.get_file_system();
    // The level's physics and the player's material sounds both read the game materials.
    let materials: &GameMtlFile = host.get_materials();
    let configs: &GameConfigs = host.get_configs();
    // The level, the new game and the level's physics read different files and share nothing until the state is put
    // together, so each reads on the pool at once.
    let mut level: Option<XrfResult<GameLevel>> = None;
    let mut start: Option<XrfResult<GameStart>> = None;
    let mut presentation: Option<GamePresentationStart> = None;
    let mut physics: Option<XrfResult<PhysicsWorld>> = None;
    let mut map: Option<XrfResult<GameLevelMap>> = None;

    pool.scope(|scope| {
      scope.spawn(|_| {
        level = Some(progress.run(GameLoadStage::Level, || {
          xrf_profiler::scope!("load level");
          GameLevel::open(tree, level_name, pool)
        }));
      });
      scope.spawn(|_| {
        start = Some(progress.run(GameLoadStage::Game, || {
          xrf_profiler::scope!("load new game");
          // Presentation's first, from the spawn as it placed its objects, before the game's start picks them.
          let read: GamePresentationStart = GamePresentationStart::read(configs, &spawn)?;
          let game: GameStart = GameStart::read(tree, configs, spawn, seed)?;

          log::info!(
            "{} objects wear a visual, {} spawn-placed ones marked beyond their class, {} traders of {} specific \
             characters",
            game.objects.get_visuals().len(),
            read.object_visuals.count_marks(),
            game.objects.get_traders().len(),
            game.objects.get_used_characters().len()
          );
          presentation = Some(read);

          Ok(game)
        }));
      });
      scope.spawn(|_| {
        physics = Some(progress.run(GameLoadStage::Physics, || {
          xrf_profiler::scope!("load physics");
          GameLevelLoader::read_physics(tree, level_name, materials)
        }));
      });
      // Read well inside the collision's time, so it reports under no stage of its own.
      scope.spawn(|_| {
        xrf_profiler::scope!("load navigation grid");
        map = Some(GameLevelLoader::read_map(tree, level_name));
      });
    });

    let unread = || XrfError::internal("a part of the level was not read");
    let level: GameLevel = level.ok_or_else(unread)??;
    let start: GameStart = start.ok_or_else(unread)??;
    let presentation: GamePresentationStart = presentation.ok_or_else(unread)?;
    let physics: PhysicsWorld = physics.ok_or_else(unread)??;
    let map: GameLevelMap = map.ok_or_else(unread)??;
    let source: Arc<dyn WorldLevelSource> = Arc::new(pool.install(|| {
      xrf_profiler::scope!("load level source");
      LevelRenderSource::new(
        Arc::clone(level.get_snapshot()),
        Arc::clone(tree.get_host()),
        host.get_audio().clone(),
      )
    }));
    let sound_table: MaterialSoundTable =
      MaterialSoundTable::of_materials(materials, MaterialSoundTable::ACTOR_MATERIAL);
    let camera_effects: GameCameraEffectsConfig = GameCameraEffectsConfig::read(tree, presentation.head_bob)?;
    let data: &AlifeData = &start.alife.data;
    let locomotion: Arc<LocomotionConfig> = Arc::new(start.locomotion);
    let all_ladders: Arc<GameLadders> = Arc::new(start.ladders);
    let ladders: Arc<[MovementLadder]> = all_ladders.get(start.graph_level);
    let levels: GameLevelLoader = GameLevelLoader::new(Arc::clone(&host), Arc::clone(&data.graph), all_ladders);
    let navigation: NavigationConfig = NavigationConfig {
      locomotion,
      patrols: Arc::clone(&data.patrols),
      graph: Arc::clone(&data.graph),
    };
    // Bodies, props' shells and the hands' motions read visuals through this first level's source for the whole game.
    let visuals: Arc<GameVisualSource> = Arc::new(GameVisualSource {
      source: Arc::clone(&source),
    });
    let skeletons: Arc<dyn SkeletonSource> = Arc::<GameVisualSource>::clone(&visuals);
    let weapons: Arc<WeaponConfigs> = Arc::new(GameWeaponConfigs::read(configs, &*skeletons));
    let hit_boxes: HitBoxCache = Self::read_hit_boxes(&start.objects, skeletons, materials, pool);
    let shells: ShellCache = Self::read_shells(&start.objects, visuals, pool);
    let hands: GameHands = GameHands::of_system(configs.get_system());
    let player_hud: Arc<GamePlayerHud> = Arc::new(GamePlayerHud::new(Arc::clone(&weapons), hands));
    let mut state: GameState = GameState {
      world: GameWorld {
        objects: start.objects,
        player: start.player,
        random: RandomStreams::new(seed),
        stores: GameStores {
          inventory: start.inventory_stores,
          ..GameStores::of_player(start.player, Mover::new(level.get_start_camera(), request.mode))
        },
      },
      progress: GameProgress {
        time: GameTime::new(start.clock),
      },
      static_data: GameStaticData {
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
        hit_boxes,
        shells,
        creature_shapes: start.creature_shapes,
        configs: Some(Arc::clone(host.get_configs())),
        weapons: Arc::clone(&weapons),
        ballistics: start.ballistics,
        bullet_materials: BulletMaterials::of_materials(materials),
        health: start.health,
        health_visuals: CreatureVisualConfigs::default(),
        attributes: start.attributes,
        effects: start.effects,
        animation: AnimationConfig {
          gaits: Arc::new(start.gaits),
          deaths: Arc::new(start.death_motions),
        },
        navigation,
        alife: start.alife,
        sound_table: Arc::new(sound_table),
        material_sounds: start.material_sounds,
        death_loot: start.death_loot,
        body_release: start.body_release,
        custom_data: start.custom_data,
        characters: start.characters,
        engine: start.engine,
      },
      level: GameLevelState {
        name: level_name.to_owned(),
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

    let save_context: Arc<GameSaveContext> = Arc::new(GameSaveContext::new(
      request.spawn.clone(),
      &state.static_data,
      &build_info!(),
    ));
    let codec: GameSaveCodec = GameSaveCodec {
      context: Arc::clone(&save_context),
    };
    // A replay of a session that started from a save opens from the save its recording kept.
    let replayed_start: Option<SaveFile> = replay
      .as_mut()
      .and_then(GameReplay::take_saved)
      .map(|bytes| SaveFile::decode(&bytes))
      .transpose()?;
    let opened: Option<&SaveFile> = saved.as_ref().map(|read| &read.file).or(replayed_start.as_ref());
    let tick: u64 = match opened {
      None => 0,
      Some(file) => Self::load_saved(&mut state, file, &save_context)?,
    };

    if let Some(replay) = &replay
      && tick != replay.get_start()
    {
      return Err(XrfError::invalid(format!(
        "the recording starts at tick {} from a save of tick {tick}",
        replay.get_start()
      )));
    }

    let mut recorder: Option<GameRecorder> = recording.map(|file| GameRecorder::new(file, codec.clone()));

    // A recording of a session from a save keeps the state it started from, for its replay to open from.
    if let (Some(recorder), Some(_)) = (&mut recorder, opened) {
      recorder.record_start(tick, &state);
    }

    let spans: Option<Vec<Range<u64>>> = replay.as_ref().map(GameReplay::list_spans);
    let (mut loop_session, replay_verdict) = Self::open_loop_session(request, recorder, replay, &levels, &codec)?;

    loop_session.round_trip = Self::create_round_trip(request, spans.as_deref(), codec)?;

    log::info!("Level '{level_name}' opened in {:.1?}", started.elapsed());

    Ok(Self {
      host,
      environment: level.get_environment().cloned(),
      source,
      state,
      sound_cues: presentation.sound_cues,
      camera_effects,
      crosshair: presentation.crosshair,
      controls: presentation.controls,
      object_visuals: Arc::new(presentation.object_visuals),
      player_hud,
      loop_session,
      recording: request.recording.clone(),
      replay_verdict,
      level: level_name.to_owned(),
      levels,
      save_context,
      tick,
    })
  }

  /// Loads the save `file` into the new game's `state` on the level it opened, logging what the load says of it, and
  /// returns the tick it was saved at, which the loop steps on from.
  ///
  /// # Errors
  ///
  /// Returns an error when the save does not load: its body does not read or prove, or it stands on another level
  /// than the one its spawn starts on, which loads only once saves travel between levels.
  fn load_saved(state: &mut GameState, file: &SaveFile, context: &GameSaveContext) -> XrfResult<u64> {
    let header: &SaveHeader = &file.header;
    let load: GameSaveLoad = GameSaveLoad::apply(state, header, &file.body, context)?;

    for difference in &load.differences {
      log::warn!("{difference}");
    }

    for note in &load.notes {
      log::warn!("{note}");
    }

    log::info!(
      "Save loaded at tick {}, its digest {:?}",
      header.moment.tick,
      load.proof
    );

    Ok(header.moment.tick)
  }

  /// Creates the loop session `request` asks for, with a replay's verdict: `replay` checked against its digests with
  /// each level it enters built by `levels`, recorded again by `recorder` when given; live and recorded by `recorder`;
  /// or live and unwatched. The replay takes its loads as `codec` reads them. It starts under the
  /// developer pause and fast-forwards its replay when the request says so.
  ///
  /// # Errors
  ///
  /// Returns an error for a level the replay enters that does not build.
  fn open_loop_session(
    request: &GameLoadRequest,
    recorder: Option<GameRecorder>,
    replay: Option<GameReplay>,
    levels: &GameLevelLoader,
    codec: &GameSaveCodec,
  ) -> XrfResult<(LoopSession<GameState>, Option<GameReplayVerdictSlot>)> {
    let (session, verdict): (LoopSession<GameState>, Option<GameReplayVerdictSlot>) = match (replay, recorder) {
      (Some(replay), recorder) => {
        let GameReplaySession { session, verdict } = replay.into_session(|name| levels.load(name), recorder, codec)?;

        (session, Some(verdict))
      }
      (None, Some(recorder)) => (
        LoopSession {
          observer: Some(Box::new(recorder)),
          ..LoopSession::default()
        },
        None,
      ),
      (None, None) => (LoopSession::default(), None),
    };

    Ok((
      LoopSession {
        paused_by: request.is_paused.then_some(GamePauseReason::DEVELOPER),
        is_fast_forward: matches!(
          request.recording,
          Some(GameRecordingRequest::Replay {
            is_fast_forward: true,
            ..
          })
        ),
        ..session
      },
      verdict,
    ))
  }

  /// Creates the save-load round trip of a replay `request` saving every so many ticks (`--save-every`) over the replay
  /// whose parts step over `spans`, saving as `codec` does; `None` for any other session.
  ///
  /// # Errors
  ///
  /// Returns an error for a replay that steps no tick the period divides, whose round trips would check nothing.
  fn create_round_trip(
    request: &GameLoadRequest,
    spans: Option<&[Range<u64>]>,
    codec: GameSaveCodec,
  ) -> XrfResult<Option<Box<dyn LoopRoundTrip<GameState>>>> {
    let (
      Some(GameRecordingRequest::Replay {
        file,
        save_every: Some(every),
        ..
      }),
      Some(spans),
    ) = (&request.recording, spans)
    else {
      return Ok(None);
    };
    let round_trip: GameSaveRoundTrip = GameSaveRoundTrip::new(*every, spans, codec, file.clone());

    if round_trip.count() == 0 {
      return Err(XrfError::invalid(format!(
        "the replay steps no tick {every} divides before it ends: its saves loaded back would check nothing"
      )));
    }

    log::info!(
      "The replay saves and loads its state back every {every} ticks to its end, {} times",
      round_trip.count()
    );

    Ok(Some(Box::new(round_trip)))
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
