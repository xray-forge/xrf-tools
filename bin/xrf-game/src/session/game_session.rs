use std::ops::Range;
use std::sync::Arc;
use std::time::Instant;

use rayon::ThreadPool;
use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::AlifeData;
use xrf_game_animation::AnimationConfig;
use xrf_game_ballistics::BulletMaterials;
use xrf_game_body::{HitBoxCache, SkeletonSource};
use xrf_game_collision::{Obstacles, ShellCache, ShellSource};
use xrf_game_health::CreatureVisualConfigs;
use xrf_game_loop::{LoopRoundTrip, LoopSession};
use xrf_game_movement::{CollisionMaterials, FlyMode, MovementConfig, MovementLadder, MovementModes, Mover};
use xrf_game_navigation::{LocomotionConfig, NavigationConfig};
use xrf_game_objects::ObjectRegistry;
use xrf_game_save::{SaveFile, SaveHeader};
use xrf_game_sound::MaterialSoundTable;
use xrf_game_weapons::WeaponConfigs;
use xrf_game_world::{GameWorld, RandomStreams};
use xrf_gamemtl::GameMtlFile;

use crate::host::game_configs::GameConfigs;
use crate::phase::game_channels::GameChannels;
use crate::record::game_recorder::GameRecorder;
use crate::record::game_replay::GameReplay;
use crate::record::game_replay_session::GameReplaySession;
use crate::record::game_replay_verdict::GameReplayVerdictSlot;
use crate::save::game_save_codec::GameSaveCodec;
use crate::save::game_save_context::GameSaveContext;
use crate::save::game_save_load::GameSaveLoad;
use crate::save::game_save_round_trip::GameSaveRoundTrip;
use crate::script::script_callbacks::ScriptCallbacks;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session_parts::GameSessionParts;
use crate::session::game_session_recording::GameSessionRecording;
use crate::session::game_weapon_configs::GameWeaponConfigs;
use crate::spawn::game_ladders::GameLadders;
use crate::state::game_level_state::GameLevelState;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::time::game_time::GameTime;

/// The simulation's session a load opens before the loop steps: the game state on its level, the loop session that
/// records or replays it, the levels it moves to and what its saves name it by. It knows nothing of the window, the
/// render thread, the world drawn or the loop.
pub struct GameSession {
  /// Game state on the level, taken by the loop.
  pub state: GameState,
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
  /// Opens what `request` asks from `parts`: the new game's state on its level, with bodies and shells read ahead on
  /// `pool`, the save it opens from loaded, and the loop session recording or replaying it.
  ///
  /// # Errors
  ///
  /// Returns an error for a save or a replay's saved start that does not load, a replay that does not start where its
  /// recording did, or a player the game holds no record of.
  pub(crate) fn open(request: &GameLoadRequest, parts: GameSessionParts, pool: &Arc<ThreadPool>) -> XrfResult<Self> {
    let GameSessionParts {
      host,
      start,
      camera,
      skeletons,
      shells,
      physics,
      map,
      build,
      recording: GameSessionRecording {
        mut replay,
        file: recording,
      },
    } = parts;
    let seed: u64 = request.game.get_seed();
    // The level's physics and the player's material sounds both read the game materials.
    let materials: &GameMtlFile = host.get_materials();
    let configs: &GameConfigs = host.get_configs();
    let sound_table: MaterialSoundTable =
      MaterialSoundTable::of_materials(materials, MaterialSoundTable::ACTOR_MATERIAL);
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
    let weapons: Arc<WeaponConfigs> = Arc::new(GameWeaponConfigs::read(configs, &*skeletons));
    let hit_boxes: HitBoxCache = Self::read_hit_boxes(&start.objects, skeletons, materials, pool);
    let shells: ShellCache = Self::read_shells(&start.objects, shells, pool);
    let mut state: GameState = GameState {
      world: GameWorld {
        objects: start.objects,
        player: start.player,
        random: RandomStreams::new(seed),
        stores: GameStores {
          inventory: start.inventory_stores,
          ..GameStores::of_player(start.player, Mover::new(camera, request.mode))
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
        weapons,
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
        name: start.level.clone(),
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

    let save_context: Arc<GameSaveContext> =
      Arc::new(GameSaveContext::new(request.spawn.clone(), &state.static_data, &build));
    let codec: GameSaveCodec = GameSaveCodec {
      context: Arc::clone(&save_context),
    };
    // A replay of a session that started from a save opens from the save its recording kept.
    let replayed_start: Option<SaveFile> = replay
      .as_mut()
      .and_then(GameReplay::take_saved)
      .map(|bytes| SaveFile::decode(&bytes))
      .transpose()?;
    let opened: Option<&SaveFile> = request
      .game
      .get_saved()
      .map(|read| &read.file)
      .or(replayed_start.as_ref());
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

    Ok(Self {
      state,
      loop_session,
      recording: request.recording.clone(),
      replay_verdict,
      level: start.level,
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
