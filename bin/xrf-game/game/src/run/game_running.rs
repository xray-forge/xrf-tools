use std::sync::Arc;
use std::time::Instant;

use xrf_audio::{AudioServer, AudioVolumes};
use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{GameLoop, LoopClock, LoopError, LoopFrame, LoopPace, LoopStatus, LoopStepper};
use xrf_game_movement::{MovementEvent, MovementHeading};
use xrf_game_platform::PlatformEvent;
use xrf_game_settings::{GameInputSettings, GameSettings};
use xrf_world::{WorldHostCamera, WorldOneShotSound, WorldOneShotSounds};

use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::host::game_host::GameHost;
use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_bindings::GameBindings;
use crate::input::game_controls::GameControls;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::render::game_view::GameView;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session::GameSession;
use crate::sound::game_footsteps::GameFootsteps;
use crate::state::game_command::GameCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_frame::GameFrame;
use crate::state::game_state::GameState;
use crate::state::game_view_provider::GameViewProvider;
use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_view_target::GameViewTarget;
use crate::visual::game_object_provider::GameObjectProvider;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_names::GameWeatherNames;

/// Running game on the main thread: the loop, level weather, key bindings (tree controls with player bindings over
/// them), event playback (footsteps) and history (A-Life), and the host kept for later levels.
pub(crate) struct GameRunning {
  game_loop: GameLoop<GameState>,
  /// Weather of the shown level, owned by presentation, not the loop.
  weather: GameWeather,
  footsteps: GameFootsteps,
  /// One-off sound target in the shown level, without the world; `None` when the view shows no level.
  one_shots: Option<WorldOneShotSounds>,
  /// Tree controls, under the player bindings.
  controls: GameControls,
  bindings: GameBindings,
  /// Run host, shared with the flow, which keeps it for the next game; read by the developer panels for audio.
  host: Arc<GameHost>,
  /// View target, drawn by the view provider and used to place footsteps.
  camera_manager: Arc<GameCameraManager>,
  /// Object visuals shared with the world object provider, which the developer tools read to tell drawn objects from
  /// others.
  object_visuals: Arc<GameObjectVisuals>,
  /// Shown level as the load named it, used to name and mark screenshots.
  level: String,
  /// Seed the game was created with, kept so presentation reads it without asking the loop.
  seed: u64,
  /// Recording the session writes or replays; `None` for a live one. Owned by presentation, never the loop.
  recording: Option<GameRecordingRequest>,
  /// A-Life history from played events, owned by presentation and dropped with the running game.
  alife_history: GameAlifeHistory,
}

impl GameRunning {
  /// Starts the loop over the `session` state from now and shows its level in `view` through `camera_manager`, with the
  /// control rotation starting where the player faces. Keys are bound with the input `settings` over the tree controls,
  /// and audio volumes are set before the level is first heard.
  ///
  /// # Errors
  ///
  /// Returns an error when the loop thread cannot be started.
  pub(crate) fn start(
    session: GameSession,
    view: &GameView,
    camera_manager: &Arc<GameCameraManager>,
    settings: &GameSettings,
  ) -> XrfResult<Self> {
    let GameSession {
      host,
      source,
      environment,
      state,
      footsteps,
      controls,
      object_visuals,
      loop_session,
      recording,
      level,
    } = session;
    let seed: u64 = state.progress.seed;
    let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

    camera_manager.get_control_rotation().face(state.movement.get_heading());

    let game_loop: GameLoop<GameState> =
      GameLoop::start(LoopStepper::new(clock.get_step(), state), clock, loop_session)?;

    let one_shots: Option<WorldOneShotSounds> = view.show(
      source,
      Arc::new(GameViewProvider::new(
        Arc::clone(game_loop.get_snapshots()),
        Arc::clone(camera_manager),
        WorldHostCamera::default(),
      )),
      Arc::new(GameObjectProvider::new(
        Arc::clone(game_loop.get_snapshots()),
        Arc::clone(&object_visuals),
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
      one_shots,
      bindings: GameBindings::new(&controls, &settings.input),
      controls,
      host,
      camera_manager: Arc::clone(camera_manager),
      object_visuals,
      level,
      seed,
      recording,
      alife_history: GameAlifeHistory::default(),
    };

    // Nothing of the level is heard until it stands ready, seconds after it is shown.
    running.set_volumes(&settings.audio.volumes);

    Ok(running)
  }

  /// Stops the game: `view` lets go of its level and providers first, so the renderer reads nothing more of it, then
  /// the loop's thread is joined and everything the game and its level own is dropped. The run's host stays with the
  /// flow.
  pub(crate) fn stop(self, view: &GameView) {
    view.hide();
    drop(self);

    log::info!("Game stopped");
  }

  /// Returns the binding press for a platform `event`; `None` when no binding reads it.
  pub(crate) fn read_input(&self, event: &PlatformEvent) -> Option<GameBindingPress> {
    self.bindings.read(event)
  }

  /// Returns the shown level as the load named it.
  pub(crate) fn get_level(&self) -> &str {
    &self.level
  }

  /// Returns the seed every random draw is keyed by.
  pub(crate) fn get_seed(&self) -> u64 {
    self.seed
  }

  /// Returns the recording the session writes or replays; `None` for a live one.
  pub(crate) fn get_recording(&self) -> Option<&GameRecordingRequest> {
    self.recording.as_ref()
  }

  /// Sets level sound `volumes` from the next audio block, at start and on change.
  pub(crate) fn set_volumes(&self, volumes: &AudioVolumes) {
    self.get_audio().set_gains(volumes.get_gains());
  }

  /// Rebinds keys with `input` over the tree controls after player bindings changed.
  pub(crate) fn rebind(&mut self, input: &GameInputSettings) {
    self.bindings = GameBindings::new(&self.controls, input);
  }

  /// Returns the latest loop frame; `None` before the first.
  pub(crate) fn get_latest(&self) -> Option<Arc<LoopFrame<GameFrame>>> {
    self.game_loop.get_snapshots().get_latest()
  }

  /// Returns the loop pace: ticking, held still or stepping.
  pub(crate) fn get_pace(&self) -> LoopPace {
    self.game_loop.get_snapshots().get_pace()
  }

  /// Returns the replayed player heading for the control rotation to follow; `None` once the replay ended or without a
  /// replay.
  pub(crate) fn get_replayed_heading(&self) -> Option<MovementHeading> {
    if !self.game_loop.is_replaying() {
      return None;
    }

    self.get_latest().map(|frame| frame.state.camera.get_heading())
  }

  /// Sends `command` to the loop (`GameLoop::send`).
  ///
  /// # Errors
  ///
  /// Returns why the loop refused it, a replay running or the loop stopped; the command is dropped.
  pub(crate) fn send(&self, command: GameCommand) -> Result<(), LoopError> {
    self.game_loop.send(command)
  }

  /// Returns the game loop, read between ticks by the control endpoint and developer panels.
  pub(crate) fn get_loop(&self) -> &GameLoop<GameState> {
    &self.game_loop
  }

  /// Returns the audio server of the shown level, kept by the run host.
  pub(crate) fn get_audio(&self) -> &AudioServer {
    &self.host.get_audio().server
  }

  /// Returns the presentation object visuals the world object provider draws by.
  pub(crate) fn get_object_visuals(&self) -> &GameObjectVisuals {
    &self.object_visuals
  }

  /// Returns the shown level weather as presentation last asked it.
  pub(crate) fn get_weather(&self) -> &GameWeather {
    &self.weather
  }

  /// Returns the A-Life history since the game began, with its last events as played.
  pub(crate) fn get_alife_history(&self) -> &GameAlifeHistory {
    &self.alife_history
  }

  /// Lends the running game to a console line: loop, weather and level music through `view`, recent frame times, view
  /// view target and A-Life history.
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
      camera_manager: &self.camera_manager,
    }
  }

  /// Checks that the loop still steps.
  ///
  /// # Errors
  ///
  /// Returns the fault a step met, or the thread end.
  pub(crate) fn check(&self) -> XrfResult<()> {
    match self.game_loop.get_snapshots().get_status() {
      LoopStatus::Running => Ok(()),
      LoopStatus::Faulted { tick, message } => Err(XrfError::new_unexpected_error(format!(
        "the game loop faulted at tick {tick}: {message}"
      ))),
      LoopStatus::Stopped => Err(XrfError::new_unexpected_error("the game loop stopped")),
    }
  }

  // todo: pause the level's emitters while the game loop is paused, as X-Ray's pause_emitters does: footsteps stop with
  // the ticks, but ambient, weather sound and music play on through a pause.
  /// Plays loop events since the last call, in order: queues footstep sounds from the listener at the actor eyes, or at
  /// the feet when the view is elsewhere, and records A-Life events with their tick. Object switching changes nothing
  /// here; the world object provider draws online objects from frame poses.
  pub(crate) fn play_events(&mut self) {
    let is_actor_heard: bool = self.camera_manager.get_view_target() == GameViewTarget::Actor;

    for told in self.game_loop.get_events().take() {
      match told.event {
        GameEvent::Movement(MovementEvent::Step(step)) => {
          let sound: Option<WorldOneShotSound> = if is_actor_heard {
            self.footsteps.hear(&step)
          } else {
            self.footsteps.hear_at_feet(&step)
          };

          if let Some(sound) = sound
            && let Some(one_shots) = &mut self.one_shots
          {
            one_shots.play(sound);
          }
        }
        GameEvent::Alife(event) => self.alife_history.keep(told.tick, event),
      }
    }
  }
}
