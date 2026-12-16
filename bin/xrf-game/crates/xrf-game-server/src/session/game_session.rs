use std::ops::Range;
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{LoopRoundTrip, LoopSession};
use xrf_game_movement::Mover;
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
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session_parts::GameSessionParts;
use crate::session::read::game_session_read::GameSessionRead;
use crate::session::read::game_session_recording::GameSessionRecording;
use crate::session::record::game_recorder::GameRecorder;
use crate::session::record::game_replay::GameReplay;
use crate::session::record::game_replay_session::GameReplaySession;
use crate::session::record::game_replay_verdict::GameReplayVerdictSlot;

/// The simulation's session a load opens before the loop steps: the game state on its level, the loop session that
/// records or replays it, the levels it moves to and what its saves name it by. It knows nothing of the window, the
/// render thread, the world drawn or the loop.
pub(crate) struct GameSession {
  /// Game state on the level, taken by the loop.
  pub(crate) state: GameState,
  /// Loop command source and watcher: live and unwatched unless the request records or replays. The loop starter sets
  /// whom it wakes.
  pub(crate) loop_session: LoopSession<GameState>,
  /// Requested recording, so presentation can name the file; `None` for a live session.
  pub(crate) recording: Option<GameRecordingRequest>,
  /// Verdict a replay's check sets at the recording's end; `None` without a replay.
  pub(crate) replay_verdict: Option<GameReplayVerdictSlot>,
  /// Level name from the request.
  pub(crate) level: String,
  /// Reads the levels the game moves to.
  pub(crate) levels: GameLevelLoader,
  /// What the session's saves name the game by.
  pub(crate) save_context: Arc<GameSaveContext>,
  /// The tick the loop steps on from: 0 for a new game, a save's own tick for a saved one.
  pub(crate) tick: u64,
}

impl GameSession {
  /// Opens what `read`'s request asks from `read` and `parts`: the new game's state on its level, with bodies and
  /// shells read ahead on `pool`, the save it opens from loaded, and the loop session recording or replaying it.
  ///
  /// # Errors
  ///
  /// Returns an error for a save or a replay's saved start that does not load, a replay that does not start where its
  /// recording did or by the rules its header names, or a player the game holds no record of.
  pub(crate) fn open(read: GameSessionRead, parts: GameSessionParts, pool: &Arc<ThreadPool>) -> XrfResult<Self> {
    let GameSessionRead {
      ref request,
      host,
      recording: GameSessionRecording {
        mut replay,
        file: recording,
      },
      start,
      physics,
      map,
    } = read;
    let GameSessionParts { camera, visuals, build } = parts;
    let levels: GameLevelLoader = GameLevelLoader::new(
      Arc::clone(&host),
      Arc::clone(&start.graph),
      Arc::clone(&start.ladders),
      Arc::clone(pool),
    );
    let mut state: GameState = GameState::of_start(
      start,
      GameStateParts {
        seed: request.game.get_seed(),
        rules: request.game.get_start_rules(),
        mover: Mover::new(camera, request.mode),
        configs: Arc::<GameConfigs>::clone(host.get_configs()),
        materials: host.get_materials(),
        sounds: Arc::<GameHost>::clone(&host),
        visuals,
        physics,
        map,
        pool,
      },
    )?;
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

    // Once, at the replay's start: a later load puts its own save's rules in place, as a load in play does.
    if let (Some(replay), Some(GameRecordingRequest::Replay { file, .. })) = (&replay, &request.recording) {
      replay.get_header().check_rules(file, state.rules)?;
    }

    let mut recorder: Option<GameRecorder> = recording
      .map(|file| GameRecorder::open(file, codec.clone(), &state))
      .transpose()?;

    // A recording of a session from a save keeps the state it started from, for its replay to open from.
    if let (Some(recorder), Some(_)) = (&mut recorder, opened) {
      recorder.record_start(tick, &state);
    }

    let spans: Option<Vec<Range<u64>>> = replay.as_ref().map(GameReplay::list_spans);
    let (mut loop_session, replay_verdict) = Self::open_loop_session(request, recorder, replay, &levels, &codec)?;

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
}
