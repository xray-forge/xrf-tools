use std::ops::Range;
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{LoopRoundTrip, LoopSession};
use xrf_game_save::{SaveFile, SaveHeader};
use xrf_game_state::{GamePauseReason, GameState, GameStateParts};
use xrf_job::parallel::ThreadPool;

use crate::host::game_configs::GameConfigs;
use crate::host::game_host::GameHost;
use crate::save::file::game_save_codec::GameSaveCodec;
use crate::save::file::game_save_context::GameSaveContext;
use crate::save::file::game_save_load::GameSaveLoad;
use crate::save::file::game_save_round_trip::GameSaveRoundTrip;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session_parts::GameSessionParts;
use crate::session::game_session_request::GameSessionRequest;
use crate::session::read::game_session_read::GameSessionRead;
use crate::session::read::game_session_recording::GameSessionRecording;
use crate::session::record::game_recorder::GameRecorder;
use crate::session::record::game_replay::GameReplay;
use crate::session::record::game_replay_session::GameReplaySession;
use crate::session::record::game_replay_verdict::GameReplayVerdictSlot;

/// Session a load opens before the loop steps: the state on its level, with its recording or replay.
pub(crate) struct GameSession {
  /// State of the game, which the loop takes over.
  pub(crate) state: GameState,
  /// Command source and observer of the loop: live and unobserved unless the request records or replays. The starter of
  /// the loop sets its waker.
  pub(crate) loop_session: LoopSession<GameState>,
  /// Requested recording; `None` for a live session.
  pub(crate) recording: Option<GameRecordingRequest>,
  /// Verdict set at the end of a replay; `None` without a replay.
  pub(crate) replay_verdict: Option<GameReplayVerdictSlot>,
  /// Name of the level.
  pub(crate) level: String,
  /// Reader of the levels the game moves to.
  pub(crate) levels: GameLevelLoader,
  /// Context the session's saves are written with.
  pub(crate) save_context: Arc<GameSaveContext>,
  /// Tick the loop starts from: 0 for a new game, else the save's.
  pub(crate) tick: u64,
}

impl GameSession {
  /// Opens the session from `read` and `parts`: creates the state on its level, reading bodies and shells ahead on
  /// `pool`, loads any save, then opens the recording or replay.
  ///
  /// # Errors
  ///
  /// Returns an error when the save or a replay's saved start does not load, the replay's start or rules differ from
  /// its recording, or the game has no record of the player.
  pub(crate) fn open(read: GameSessionRead, parts: GameSessionParts, pool: &Arc<ThreadPool>) -> XrfResult<Self> {
    let GameSessionRead {
      ref request,
      host,
      recording: GameSessionRecording {
        mut replay,
        file: recording,
      },
      spawn_guid,
      start,
      map,
    } = read;
    let GameSessionParts {
      camera,
      visuals,
      physics,
      build,
    } = parts;
    let levels: GameLevelLoader = GameLevelLoader::new(
      Arc::clone(&host),
      Arc::clone(&start.graph),
      Arc::clone(&start.ladders),
      Arc::clone(&start.volumes),
    );
    let mut state: GameState = GameState::of_start(
      start,
      GameStateParts {
        seed: request.game.seed,
        rules: request.game.rules,
        camera,
        mode: request.mode,
        configs: Arc::<GameConfigs>::clone(host.get_configs()),
        materials: host.get_materials(),
        sounds: Arc::<GameHost>::clone(&host),
        visuals,
        physics,
        map,
        pool,
      },
    )?;
    // Read before a save replaces the objects, as the static data is of the player the session starts with.
    let actor: String = state
      .world
      .objects
      .get_entity(state.world.player)
      .map(ToString::to_string)
      .unwrap_or_default();
    let save_context: Arc<GameSaveContext> = Arc::new(GameSaveContext::new(
      request.game.spawn.clone(),
      spawn_guid,
      actor,
      &state.static_data,
      &build,
    ));
    let codec: GameSaveCodec = GameSaveCodec {
      context: Arc::clone(&save_context),
    };
    // A replay of a session started from a save opens from the save its recording kept.
    let replayed_start: Option<SaveFile> = replay
      .as_mut()
      .and_then(GameReplay::take_saved)
      .map(|bytes| SaveFile::decode(&bytes))
      .transpose()?;
    let opened: Option<&SaveFile> = request
      .saved
      .as_ref()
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

    // Checked only at the start, as a later load sets the rules of its own save.
    if let (Some(replay), Some(GameRecordingRequest::Replay { file, .. })) = (&replay, &request.recording) {
      replay.get_header().check_rules(file, state.rules)?;
    }

    let mut recorder: Option<GameRecorder> = recording
      .map(|file| GameRecorder::open(file, codec.clone(), &state))
      .transpose()?;

    // A recording that starts from a save keeps the starting state for its replay.
    if let (Some(recorder), Some(_)) = (&mut recorder, opened) {
      recorder.record_start(tick, &state);
    }

    let spans: Option<Vec<Range<u64>>> = replay.as_ref().map(GameReplay::list_spans);
    let (mut loop_session, replay_verdict) = Self::open_loop_session(request, recorder, replay, &codec)?;

    loop_session.round_trip = Self::create_round_trip(request, spans.as_deref(), codec)?;

    Ok(Self {
      level: state.level.name.clone(),
      state,
      loop_session,
      recording: request.recording.clone(),
      replay_verdict,
      levels,
      save_context,
      tick,
    })
  }

  /// Loads the save `file` into `state` and logs the result. Returns the tick of the save.
  ///
  /// # Errors
  ///
  /// Returns an error when the save does not read or prove, or is of another level than the one its spawn starts on.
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

  /// Creates the loop session of `request`, with the verdict of a replay. `replay` is checked against its digests, and
  /// `recorder` records it again or records a live session. `codec` reads the replay's loads.
  ///
  /// # Errors
  ///
  /// Returns an error for a replay whose commands are out of tick order.
  fn open_loop_session(
    request: &GameSessionRequest,
    recorder: Option<GameRecorder>,
    replay: Option<GameReplay>,
    codec: &GameSaveCodec,
  ) -> XrfResult<(LoopSession<GameState>, Option<GameReplayVerdictSlot>)> {
    let (session, verdict): (LoopSession<GameState>, Option<GameReplayVerdictSlot>) = match (replay, recorder) {
      (Some(replay), recorder) => {
        let GameReplaySession { session, verdict } = replay.into_session(recorder, codec)?;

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

  /// Creates the save-load round trip of a replay with `--save-every` over the tick ranges `spans`, with saves written
  /// by `codec`; `None` for any other session.
  ///
  /// # Errors
  ///
  /// Returns an error when no tick of the replay is a multiple of the period, as nothing would be checked.
  fn create_round_trip(
    request: &GameSessionRequest,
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
}
