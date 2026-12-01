use std::sync::Arc;
use std::time::Instant;

use xrf_audio::{AudioServer, AudioVolumes};
use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopPace, LoopRefusal, LoopStatus, LoopStepper};
use xrf_game_movement::{MovementEvent, MovementHeading};
use xrf_game_platform::PlatformEvent;
use xrf_game_settings::{GameInputSettings, GameSettings};
use xrf_world::{WorldFedCamera, WorldSoundCue, WorldSoundCues};

use crate::console::lent::game_console_game::GameConsoleGame;
use crate::console::lent::game_console_music::GameConsoleMusic;
use crate::console::lent::game_console_weather::GameConsoleWeather;
use crate::host::game_host::GameHost;
use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_bindings::GameBindings;
use crate::input::game_controls::GameControls;
use crate::look::game_object_feed::GameObjectFeed;
use crate::look::game_object_looks::GameObjectLooks;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::render::game_view::GameView;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session::GameSession;
use crate::sound::game_footsteps::GameFootsteps;
use crate::state::game_command::GameCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_frame::GameFrame;
use crate::state::game_state::GameState;
use crate::state::game_view_feed::GameViewFeed;
use crate::view::game_followed::GameFollowed;
use crate::view::game_viewpoint::GameViewpoint;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_names::GameWeatherNames;

/// A game the main thread runs: its loop stepping the state, the weather presentation plays on its level, the keys that
/// drive it (its tree's controls with the player's bindings over them), what its events play (the player's footsteps)
/// and keep (A-Life's history), and the host the run keeps for the levels after this one.
pub(crate) struct GameRunning {
  game_loop: GameLoop<GameState>,
  /// The weather the level shown plays: presentation's, not the loop's.
  weather: GameWeather,
  footsteps: GameFootsteps,
  /// Where the game's one-off sounds play in the level shown, without the world; none where the view shows no level.
  cues: Option<WorldSoundCues>,
  /// The tree's own controls, which the player's bindings are laid over.
  controls: GameControls,
  bindings: GameBindings,
  /// Kept for the run: the next level the game moves to is opened through it, and the developer panels read its audio.
  host: GameHost,
  /// What the view follows, which the render thread's feed draws and its footsteps are placed by.
  viewpoint: Arc<GameViewpoint>,
  /// How each object stands drawn, shared with the world's object feed: what the developer's tools read to tell an
  /// object drawn from one that is not.
  looks: Arc<GameObjectLooks>,
  /// The level shown, as the load named it: what a screenshot is named and marked by.
  level: String,
  /// The seed the game was made with, kept as it starts so presentation reads it without asking the loop.
  seed: u64,
  /// The recording the session was started to write or to replay, none for a live one: presentation's to say, never
  /// the loop's.
  recording: Option<GameRecordingRequest>,
  /// What A-Life told, kept from the events played: presentation's, gone with the running game.
  alife_history: GameAlifeHistory,
}

impl GameRunning {
  /// Starts the loop over `session`'s state, from now, and shows its level in `view` through what `viewpoint` follows,
  /// the actor's look starting where the state's player faces; its keys bound with the input `settings` lay over the
  /// tree's, its sound at their volumes, set before the level is first heard.
  ///
  /// # Errors
  ///
  /// Returns why the loop's thread cannot be started.
  pub(crate) fn start(
    session: GameSession,
    view: &GameView,
    viewpoint: &Arc<GameViewpoint>,
    settings: &GameSettings,
  ) -> XrfResult<Self> {
    let GameSession {
      host,
      source,
      environment,
      state,
      footsteps,
      controls,
      looks,
      loop_session,
      recording,
      level,
    } = session;
    let seed: u64 = state.progress.seed;
    let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

    viewpoint.get_look().face(state.movement.get_heading());

    let game_loop: GameLoop<GameState> =
      GameLoop::start(LoopStepper::new(clock.get_step(), state), clock, loop_session)?;

    let cues: Option<WorldSoundCues> = view.show(
      source,
      Arc::new(GameViewFeed::new(
        Arc::clone(game_loop.get_feed()),
        Arc::clone(viewpoint),
        WorldFedCamera::default(),
      )),
      Arc::new(GameObjectFeed::new(
        Arc::clone(game_loop.get_feed()),
        Arc::clone(&looks),
      )),
    );
    let names: GameWeatherNames = environment.as_deref().map(GameWeatherNames::read).unwrap_or_default();
    let mut weather: GameWeather = GameWeather::new(names);

    // The level's weather from its first frame on, so the game's day is seen; a request made now plays once the world
    // has read the level's weather.
    weather.start(view);

    let running: Self = Self {
      game_loop,
      weather,
      footsteps,
      cues,
      bindings: GameBindings::new(&controls, &settings.input),
      controls,
      host,
      viewpoint: Arc::clone(viewpoint),
      looks,
      level,
      seed,
      recording,
      alife_history: GameAlifeHistory::default(),
    };

    // Nothing of the level is heard until it stands ready, seconds after it is shown.
    running.set_volumes(&settings.audio.volumes);

    Ok(running)
  }

  /// What a platform event asks by the keys bound, none for one no binding reads.
  pub(crate) fn read_input(&self, event: &PlatformEvent) -> Option<GameBindingPress> {
    self.bindings.read(event)
  }

  /// The level shown, as the load named it.
  pub(crate) fn get_level(&self) -> &str {
    &self.level
  }

  /// The seed the game was made with, which every random draw is keyed by.
  pub(crate) fn get_seed(&self) -> u64 {
    self.seed
  }

  /// The recording the session was started to write or to replay, none for a live one.
  pub(crate) fn get_recording(&self) -> Option<&GameRecordingRequest> {
    self.recording.as_ref()
  }

  /// Plays the level's sound at `volumes` from the audio's next block: as the game starts, and as they change.
  pub(crate) fn set_volumes(&self, volumes: &AudioVolumes) {
    self.get_audio().set_gains(volumes.get_gains());
  }

  /// Binds the keys again with `input`'s over the tree's controls, as the player's bindings changed.
  pub(crate) fn rebind(&mut self, input: &GameInputSettings) {
    self.bindings = GameBindings::new(&self.controls, input);
  }

  /// The loop's latest frame, none before its first.
  pub(crate) fn get_latest(&self) -> Option<Arc<LoopFrame<GameFrame>>> {
    self.game_loop.get_feed().get_latest()
  }

  /// How the loop moves: ticking, held still, or stepping.
  pub(crate) fn get_pace(&self) -> LoopPace {
    self.game_loop.get_feed().get_pace()
  }

  /// Where the session being replayed faces the player, for the look to follow; none once the replay ended, and for
  /// a game that replays nothing, whose look is the player's own.
  pub(crate) fn get_replayed_heading(&self) -> Option<MovementHeading> {
    if !self.game_loop.is_replaying() {
      return None;
    }

    self.get_latest().map(|frame| frame.state.camera.get_heading())
  }

  /// Sends a command to the loop, answering why it is not taken where it is not: a replay lets it go until its end, or
  /// the loop stopped (`GameLoop::send`).
  ///
  /// # Errors
  ///
  /// Returns why the loop does not take it; the command is dropped.
  pub(crate) fn send(&self, command: GameCommand) -> Result<(), LoopRefusal> {
    self.game_loop.send(command)
  }

  /// The loop stepping the game: read between two of its ticks by the control endpoint and the developer panels.
  pub(crate) fn get_loop(&self) -> &GameLoop<GameState> {
    &self.game_loop
  }

  /// The audio server the level shown plays through, which the run's host keeps.
  pub(crate) fn get_audio(&self) -> &AudioServer {
    &self.host.get_audio().server
  }

  /// How each object stands drawn: presentation's table, which the world's object feed draws by.
  pub(crate) fn get_looks(&self) -> &GameObjectLooks {
    &self.looks
  }

  /// The weather the level shown plays, as presentation last asked it.
  pub(crate) fn get_weather(&self) -> &GameWeather {
    &self.weather
  }

  /// What A-Life told since the game began, its last events as play took them.
  pub(crate) fn get_alife_history(&self) -> &GameAlifeHistory {
    &self.alife_history
  }

  /// What a console line is lent of the running game: its loop, its weather with `view`, where it plays, the level's
  /// music through `view`, `view`'s recent frame times, what the view follows, and A-Life's history.
  pub(crate) fn lend_console<'a>(&'a mut self, view: &'a GameView) -> GameConsoleGame<'a> {
    GameConsoleGame {
      game_loop: &self.game_loop,
      alife_history: &self.alife_history,
      weather: GameConsoleWeather {
        weather: &mut self.weather,
        view,
      },
      music: GameConsoleMusic { view },
      frame_times: view.get_frame_times(),
      viewpoint: &self.viewpoint,
    }
  }

  /// Whether the loop still steps.
  ///
  /// # Errors
  ///
  /// Returns why it stopped: the fault a step met, or the thread's end.
  pub(crate) fn check(&self) -> XrfResult<()> {
    match self.game_loop.get_feed().get_status() {
      LoopStatus::Running => Ok(()),
      LoopStatus::Faulted { tick, message } => Err(XrfError::new_unexpected_error(format!(
        "the game loop faulted at tick {tick}: {message}"
      ))),
      LoopStatus::Stopped => Err(XrfError::new_unexpected_error("the game loop stopped")),
    }
  }

  // todo: pause the level's emitters while the game loop is paused, as X-Ray's pause_emitters does: footsteps stop with
  // the ticks, but ambient, weather sound and music play on through a pause.
  /// Plays what the loop's steps told since last taken, in order: each footstep's sound queued for the level's sound,
  /// from the listener while it stands at the actor's eyes, else at the actor's feet in the level; each of A-Life's
  /// events kept in its history with the tick that told it. An object switching changes nothing drawn here: the world's
  /// object feed draws the online objects from the frame's poses.
  pub(crate) fn play_events(&mut self) {
    let is_actor_heard: bool = self.viewpoint.get_followed() == GameFollowed::Actor;

    for told in self.game_loop.get_events().take() {
      match told.event {
        GameEvent::Movement(MovementEvent::Step(step)) => {
          let sound: Option<WorldSoundCue> = if is_actor_heard {
            self.footsteps.hear(&step)
          } else {
            self.footsteps.hear_at_feet(&step)
          };

          if let Some(sound) = sound
            && let Some(cues) = &mut self.cues
          {
            cues.play(sound);
          }
        }
        GameEvent::Alife(event) => self.alife_history.keep(told.tick, event),
      }
    }
  }
}
