use std::sync::Arc;
use std::sync::mpsc::Receiver;

use xrf_audio::AudioServer;
use xrf_error::XrfResult;
use xrf_game_contract::MovementHeading;
use xrf_game_loop::{GameLoop, LoopError, LoopFrame, LoopModel, LoopPace, LoopSubscription};
use xrf_game_movement::{MovementEvent, MoverEvent};
use xrf_game_objects::ObjectId;
use xrf_game_platform::PlatformEvent;
use xrf_game_save::{SaveFile, SaveRead};
use xrf_game_settings::{GameAudioSettings, GameInputSettings, GameSettings};
use xrf_game_state::{
  GameCommand, GameControl, GameControlCommand, GameEvent, GameFrame, GameLevelLoader, GameRecordingRequest,
  GameReplayVerdict, GameReplayVerdictSlot, GameSaveContext, GameSaveLoad, GameSaveSnapshot, GameSearchModel,
  GameSearchModelRead, GameSession, GameState,
};
use xrf_game_weapons::WeaponEventKind;
use xrf_level_source::LevelEnvironment;
use xrf_world::{WorldHostCamera, WorldLevelSource, WorldOneShotSounds};

use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::hud::game_hud_models::GameHudModels;
use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_bindings::GameBindings;
use crate::input::game_controls::GameControls;
use crate::load::game_opened_session::GameOpenedSession;
use crate::load::game_presentation_host::GamePresentationHost;
use crate::load::game_travel_level::GameTravelLevel;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::render::game_view::GameView;
use crate::save::game_save_loaded::GameSaveLoaded;
use crate::save::game_save_restored::GameSaveRestored;
use crate::screen::game_screen::GameScreen;
use crate::sound::game_sound_cues::GameSoundCues;
use crate::view::camera_effects::game_camera_effects::GameCameraEffects;
use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_view_provider::GameViewProvider;
use crate::view::game_view_target::GameViewTarget;
use crate::visual::game_object_provider::GameObjectProvider;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::visual::game_player_hud::GamePlayerHud;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_names::GameWeatherNames;

/// Running game on the main thread: the loop, level weather, key bindings (tree controls with player bindings over
/// them), event playback (the sounds the loop chose) and history (A-Life), and the host kept for later levels.
pub(crate) struct GameRunning {
  game_loop: GameLoop<GameState>,
  /// Weather of the shown level, owned by presentation, not the loop.
  weather: GameWeather,
  sound_cues: GameSoundCues,
  /// The player, whose own steps are heard from the listener while the view is on the actor.
  player: ObjectId,
  /// One-off sound target in the shown level, without the world; `None` when the view shows no level.
  one_shots: Option<WorldOneShotSounds>,
  /// Tree controls, under the player bindings.
  controls: GameControls,
  bindings: GameBindings,
  /// Run host, shared with the flow, which keeps it for the next game; read by the developer panels for audio.
  host: Arc<GamePresentationHost>,
  /// View target, drawn by the view provider and deciding where the player's steps are heard from.
  camera_manager: Arc<GameCameraManager>,
  /// Object visuals shared with the world object provider, which the developer tools read to tell drawn objects from
  /// others.
  object_visuals: Arc<GameObjectVisuals>,
  /// The player's first-person hands and weapon, shared with both world providers.
  player_hud: Arc<GamePlayerHud>,
  /// The HUD's crosshair, drawn by the overlay.
  crosshair: GameCrosshairConfig,
  /// Shown level as the load or the level change named it, used to name and mark screenshots.
  level: String,
  /// Levels the shown one came after (`GameFrame::level_entered`), so a frame entering another is told apart.
  entered: u32,
  /// Reads the levels the game moves to.
  levels: GameLevelLoader,
  /// Seed the game was created with, kept so presentation reads it without asking the loop.
  seed: u64,
  /// Recording the session writes or replays; `None` for a live one. Owned by presentation, never the loop.
  recording: Option<GameRecordingRequest>,
  /// Verdict a replay's check sets at the recording's end; `None` without a replay.
  replay_verdict: Option<GameReplayVerdictSlot>,
  /// A-Life history from played events, owned by presentation and dropped with the running game.
  alife_history: GameAlifeHistory,
  /// The player's screen open over the game, such as the inventory window; presentation's, never the loop's, and
  /// closed with the running game.
  screen: Option<GameScreen>,
  /// The models the HUD shows, subscribed to for as long as the game runs.
  hud_models: GameHudModels,
  /// The holder the open search screen searches, subscribed to while it is open; `None` with no search screen.
  search: Option<LoopSubscription<Option<GameSearchModel>>>,
  /// What the session's saves name the game by.
  save_context: Arc<GameSaveContext>,
}

impl GameRunning {
  /// Starts the loop over the `session` state from now and shows its level in `view` through `camera_manager`, with the
  /// control rotation starting where the player faces. Keys are bound with the input `settings` over the tree controls,
  /// and audio gains are set before the level is first heard, as the background is heard when `is_background`.
  ///
  /// # Errors
  ///
  /// Returns an error when the loop thread cannot be started.
  pub(crate) fn start(
    opened: GameOpenedSession,
    view: &GameView,
    camera_manager: &Arc<GameCameraManager>,
    settings: &GameSettings,
    is_background: bool,
  ) -> XrfResult<Self> {
    let GameOpenedSession {
      session:
        GameSession {
          state,
          loop_session,
          recording,
          replay_verdict,
          level,
          levels,
          save_context,
          tick,
        },
      host,
      source,
      environment,
      sound_cues,
      camera_effects,
      crosshair,
      controls,
      object_visuals,
      player_hud,
    } = opened;
    let seed: u64 = state.world.random.get_seed();
    let player: ObjectId = state.world.player;
    let entered: u32 = state.level.entered;

    camera_manager.get_control_rotation().face(state.get_player_heading());
    camera_manager.set_effects(GameCameraEffects::new(camera_effects));

    let game_loop: GameLoop<GameState> = state.start_loop(tick, loop_session)?;
    let hud_models: GameHudModels = GameHudModels::subscribe(&game_loop, player);
    let mut running: Self = Self {
      game_loop,
      weather: GameWeather::new(GameWeatherNames::default()),
      sound_cues,
      player,
      one_shots: None,
      bindings: GameBindings::new(&controls, &settings.input),
      controls,
      host,
      camera_manager: Arc::clone(camera_manager),
      object_visuals,
      player_hud,
      crosshair,
      level,
      entered,
      levels,
      seed,
      recording,
      replay_verdict,
      alife_history: GameAlifeHistory::default(),
      screen: None,
      hud_models,
      search: None,
      save_context,
    };

    running.show(view, source, environment.as_deref());
    // Nothing of the level is heard until it stands ready, seconds after it is shown.
    running.set_audio(&settings.audio, is_background);

    Ok(running)
  }

  /// Shows the level the loop entered, `travelled`, in `view` in place of the one shown: its world source with fresh
  /// providers, its weather and its name. The game's day plays on into its cycle.
  pub(crate) fn show_level(&mut self, view: &GameView, travelled: GameTravelLevel, entered: u32) {
    let GameTravelLevel {
      name,
      source,
      environment,
      entry: _,
    } = travelled;

    // Hidden first, so the view forgets the shown level's load and readiness and follows the new one's.
    view.hide();
    self.level = name;
    self.entered = entered;
    self.show(view, source, environment.as_deref());

    log::info!(
      "Showing level '{}', entered {entered} levels after the first",
      self.level
    );
  }

  /// Returns the level the latest frame stands on when it is not the shown one: the game graph level name and how many
  /// levels came before it; `None` while the shown level is the loop's, or for a level the graph does not name.
  pub(crate) fn find_level_entered(&self) -> Option<(String, u32)> {
    let frame: Arc<LoopFrame<GameFrame>> = self.get_latest()?;

    if frame.state.level_entered == self.entered {
      return None;
    }

    let graph_level: u8 = frame.state.graph_level?;
    let name: &str = self
      .levels
      .get_graph()
      .get_levels()
      .iter()
      .find(|level| level.id == graph_level)
      .map(|level| level.name.as_str())?;

    Some((name.to_owned(), frame.state.level_entered))
  }

  /// Shows `source` in `view` with providers over the loop's frames, and starts the weather of `environment`.
  fn show(&mut self, view: &GameView, source: Arc<dyn WorldLevelSource>, environment: Option<&LevelEnvironment>) {
    // Shots fired while no level took them belong to no place of the new one.
    self.player_hud.forget_shots();
    self.one_shots = view.show(
      source,
      Arc::new(
        GameViewProvider::new(
          Arc::clone(self.game_loop.get_snapshots()),
          Arc::clone(&self.camera_manager),
          WorldHostCamera::default(),
        )
        .with_player_hud(Arc::clone(&self.player_hud)),
      ),
      Arc::new(
        GameObjectProvider::new(
          Arc::clone(self.game_loop.get_snapshots()),
          Arc::clone(&self.object_visuals),
        )
        .with_player_hud(Arc::clone(&self.player_hud)),
      ),
    );
    self.weather = GameWeather::new(environment.map(GameWeatherNames::read).unwrap_or_default());
    // The level's weather from its first frame on, so the game's day is seen; a request made now plays once the world
    // has read the level's weather.
    self.weather.start(view);
  }

  /// Returns what the session's saves name the game by.
  pub(crate) fn get_save_context(&self) -> &Arc<GameSaveContext> {
    &self.save_context
  }

  /// Asks the loop for what a save copies, taken between ticks.
  pub(crate) fn snapshot_save(&self) -> Receiver<GameSaveSnapshot> {
    self.game_loop.snapshot(GameSaveSnapshot::take)
  }

  /// Asks the loop to put the save shown by `name`, `read` from its store, in place of its state between ticks and step
  /// on from the tick it was saved at, answering what the load says of it.
  pub(crate) fn restore_saved(&self, name: String, read: SaveRead) -> Receiver<XrfResult<GameSaveRestored>> {
    let SaveRead {
      file: SaveFile {
        header,
        thumbnail: _,
        body,
      },
      backup_reason,
    } = read;
    let context: Arc<GameSaveContext> = Arc::clone(&self.save_context);
    let tick: u64 = header.moment.tick;

    self.game_loop.restore(tick, move |state: &mut GameState| {
      let load: GameSaveLoad = GameSaveLoad::apply(state, &header, &body, &context)?;

      Ok(GameSaveRestored {
        loaded: GameSaveLoaded {
          name,
          tick,
          differences: load.differences.iter().map(ToString::to_string).collect(),
          notes: load.notes.iter().map(ToString::to_string).collect(),
          proof: load.proof,
          backup_reason,
        },
        heading: state.get_player_heading(),
        entered: state.level.entered,
      })
    })
  }

  /// Takes over from a save the loop put in place: the control rotation faces where the loaded player faces, the levels
  /// entered are the save's, so its level is not shown again, and shots of the replaced state are forgotten.
  pub(crate) fn finish_restore(&mut self, restored: &GameSaveRestored) {
    self.camera_manager.get_control_rotation().face(restored.heading);
    self.entered = restored.entered;
    self.player_hud.forget_shots();
  }

  /// Returns how many levels the shown one came after.
  pub(crate) fn get_entered(&self) -> u32 {
    self.entered
  }

  /// Takes the level the loop entered after `entered` levels as passed though not shown, so a level that did not load
  /// for the world is not read again.
  pub(crate) fn pass_level(&mut self, entered: u32) {
    self.entered = entered;
  }

  /// Returns the reader of the levels the game moves to.
  pub(crate) fn get_levels(&self) -> &GameLevelLoader {
    &self.levels
  }

  /// Lists the game graph's level names, in graph order.
  pub(crate) fn list_level_names(&self) -> Vec<String> {
    self
      .levels
      .get_graph()
      .get_levels()
      .iter()
      .map(|level| level.name.clone())
      .collect()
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

  /// Returns the verdict of a replay that reached its recording's end and was asked to end the run there
  /// (`--exit-at-end`); `None` before the end, or for any other session.
  pub(crate) fn find_ended_replay(&self) -> Option<GameReplayVerdict> {
    let is_exit_at_end: bool = matches!(
      self.recording,
      Some(GameRecordingRequest::Replay {
        is_exit_at_end: true,
        ..
      })
    );

    if !is_exit_at_end {
      return None;
    }

    self.replay_verdict.as_ref()?.get().cloned()
  }

  /// Sets level sound gains from `audio` from the next audio block, as the background is heard when `is_background`:
  /// at start, on a volume change and on a background change.
  pub(crate) fn set_audio(&self, audio: &GameAudioSettings, is_background: bool) {
    self.get_audio().set_gains(audio.get_gains(is_background));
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

  /// Sends `control` to the loop for the player, the one place presentation names the creature its keys and windows
  /// control.
  ///
  /// # Errors
  ///
  /// Returns why the loop refused it, as [`Self::send`].
  pub(crate) fn send_player(&self, control: GameControl) -> Result<(), LoopError> {
    self.send(GameCommand::Control(GameControlCommand {
      creature: self.player.get_raw(),
      control,
    }))
  }

  /// Returns the game loop, read between ticks by the control endpoint and developer panels.
  pub(crate) fn get_loop(&self) -> &GameLoop<GameState> {
    &self.game_loop
  }

  /// Returns the audio server of the shown level, kept by the run host.
  /// Returns the run's host, whose audio the shown level plays through.
  pub(crate) fn get_host(&self) -> &Arc<GamePresentationHost> {
    &self.host
  }

  pub(crate) fn get_audio(&self) -> &AudioServer {
    &self.host.get_audio().server
  }

  /// Returns the presentation object visuals the world object provider draws by.
  pub(crate) fn get_object_visuals(&self) -> &GameObjectVisuals {
    &self.object_visuals
  }

  pub(crate) fn get_crosshair(&self) -> &GameCrosshairConfig {
    &self.crosshair
  }

  /// Returns the player's screen open over the game; `None` with none.
  pub(crate) fn get_screen(&self) -> Option<GameScreen> {
    self.screen
  }

  /// Opens the player's `screen` over the game, or closes it with `None`: a search screen subscribes to the holder it
  /// searches, and any other change lets that subscription go.
  pub(crate) fn set_screen(&mut self, screen: Option<GameScreen>) {
    self.search = match screen {
      Some(GameScreen::Search { holder }) => Some(self.game_loop.subscribe(GameSearchModelRead {
        owner: self.player,
        holder,
      })),
      Some(GameScreen::Inventory) | None => None,
    };
    self.screen = screen;
  }

  /// Returns the models the HUD shows.
  pub(crate) fn get_hud_models(&self) -> &GameHudModels {
    &self.hud_models
  }

  /// Returns the latest model of the holder the open search screen searches; `None` with no search screen or until the
  /// loop took its subscription.
  pub(crate) fn get_search(&self) -> Option<Arc<LoopModel<Option<GameSearchModel>>>> {
    self.search.as_ref()?.get_latest()
  }

  /// Returns whether the screen open can no longer stay open: a search screen whose holder its read refuses.
  pub(crate) fn is_screen_gone(&self) -> bool {
    self
      .screen
      .is_some_and(|screen| !screen.is_open_over(self.get_search().as_deref()))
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
  /// Returns the fault a step met, or the thread end (`LoopStatus::check`).
  pub(crate) fn check(&self) -> XrfResult<()> {
    self.game_loop.get_snapshots().get_status().check()
  }

  /// Plays loop events since the last call, in order: opens the search window over a holder the player's use met in
  /// live play, queues the sounds the loop chose, the player's own steps from the listener at the actor eyes while the
  /// view is on the actor, flashes each of the player's shots at the muzzle, turns the control rotation by the player's
  /// recoil, logs where bullets hit, and records A-Life events with their tick. Object switching changes nothing here;
  /// the world object provider draws online objects from frame poses. Ticks of a fast-forwarded replay play no sound
  /// and flash no shot, since many of them pass in one frame.
  pub(crate) fn play_events(&mut self) {
    let listener: Option<ObjectId> =
      (self.camera_manager.get_view_target() == GameViewTarget::Actor).then_some(self.player);

    for told in self.game_loop.get_events().take() {
      // A fast-forwarded tick stood for a moment long past by the time it is played: what it showed or sounded for that
      // moment alone is left out, while its record (logs, history) is kept.
      let is_present: bool = !self.game_loop.is_fast_forwarded(told.tick);

      // A replayed use searched its holder as the session was recorded, whose window's commands the recording keeps, so
      // only live play opens one.
      if !self.game_loop.is_replayed(told.tick)
        && let Some(screen) = GameScreen::find_opened(&told.event, self.player)
      {
        self.set_screen(Some(screen));
      }

      match told.event {
        GameEvent::Sound(cue) => {
          if is_present && let Some(one_shots) = &mut self.one_shots {
            one_shots.play(self.sound_cues.hear(&cue, listener));
          }
        }
        // Heard through the sound cues the loop chose for it.
        GameEvent::Movement(MoverEvent {
          event: MovementEvent::Step(_),
          ..
        }) => {}
        GameEvent::Movement(MoverEvent {
          mover,
          event: MovementEvent::Jump(jump),
        }) => {
          log::debug!("Creature {mover} jumped at tick {} from {}", told.tick, jump.feet);
        }
        GameEvent::Movement(MoverEvent {
          mover,
          event: MovementEvent::Landing(landing),
        }) => {
          let crash: String = landing
            .crash
            .map_or_else(String::new, |crash| format!(", crashed with power {:.3}", crash.power));

          log::debug!(
            "Creature {mover} landed at tick {} at {:.2} m/s on {}{crash}",
            told.tick,
            landing.speed,
            landing.feet
          );
        }
        GameEvent::Weapon(event) => {
          if is_present && event.owner == self.player && matches!(event.kind, WeaponEventKind::Shot { .. }) {
            self.player_hud.shoot((
              &event.section,
              event.weapon.get_raw(),
              self.game_loop.get_snapshots().get_time_of(told.tick),
            ));
          }

          log::debug!(
            "Weapon {} '{}' at tick {}: {:?}",
            event.weapon,
            event.section,
            told.tick,
            event.kind
          );
        }
        // Flashed at the muzzle by the weapon's own shot event.
        GameEvent::Shot(_) => {}
        GameEvent::Death(death) => {
          log::info!("Creature {} died at tick {}", death.creature, told.tick);
        }
        GameEvent::Bullet(hit) => {
          let target: String = hit.target.map_or_else(String::new, |target| {
            format!(" of object {} bone {}", target.object, target.bone)
          });

          log::debug!(
            "Bullet of weapon {} at tick {}: {:?} on material {}{target} at {:.2} with power {:.3}",
            hit.weapon,
            told.tick,
            hit.outcome,
            hit.material,
            hit.point,
            hit.power
          );
        }
        GameEvent::Damage(damage) => {
          log::debug!(
            "Damage to object {} at tick {}: {:?} {:.3} on {}, lost {:.3}, wound {:.3}, health {:.3}",
            damage.hit.target,
            told.tick,
            damage.hit.kind,
            damage.hit.power,
            damage.hit.bone.as_deref().unwrap_or("none"),
            damage.lost,
            damage.wound,
            damage.health
          );
        }
        GameEvent::Search(search) => {
          log::debug!(
            "Creature {} searches {} at tick {}",
            search.owner,
            search.holder,
            told.tick
          );
        }
        GameEvent::Effect(event) => log::debug!("Effect at tick {}: {event:?}", told.tick),
        GameEvent::Use(used) => log::debug!("Use at tick {}: {used:?}", told.tick),
        GameEvent::Alife(event) => self.alife_history.keep(told.tick, event),
      }
    }
  }
}
