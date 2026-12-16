use std::sync::Arc;

use xrf_audio::AudioServer;
use xrf_error::XrfResult;
use xrf_game_loop::{LoopEvent, LoopModel, LoopSubscription};
use xrf_game_objects::ObjectId;
use xrf_game_platform::PlatformEvent;
use xrf_game_server::{GameSaveRestored, GameSimulation};
use xrf_game_settings::{GameAudioSettings, GameInputSettings, GameSettings};
use xrf_game_state::{GameEvent, GameSearchModel, GameSearchModelRead};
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
use crate::render::game_view::GameView;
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

/// Running game on the main thread: the server's simulation of it, and what shows it: level weather, key bindings
/// (tree controls with player bindings over them), event playback (the sounds the loop chose, the player's shots and
/// the search screen), the HUD and the player's screens, and the host kept for later levels.
pub struct GameRunning {
  /// The game's simulation, first so its loop's thread joins before anything showing it is dropped.
  simulation: GameSimulation,
  /// Weather of the shown level, owned by presentation, not the loop.
  weather: GameWeather,
  sound_cues: GameSoundCues,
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
  /// The player's screen open over the game, such as the inventory window; presentation's, never the loop's, and
  /// closed with the running game.
  screen: Option<GameScreen>,
  /// The models the HUD shows, subscribed to for as long as the game runs.
  hud_models: GameHudModels,
  /// The holder the open search screen searches, subscribed to while it is open; `None` with no search screen.
  search: Option<LoopSubscription<Option<GameSearchModel>>>,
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
      session,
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

    camera_manager
      .get_control_rotation()
      .face(session.state.get_player_heading());
    camera_manager.set_effects(GameCameraEffects::new(camera_effects));

    let simulation: GameSimulation = GameSimulation::start(session)?;
    let hud_models: GameHudModels = GameHudModels::subscribe(simulation.get_loop(), simulation.get_player());
    let mut running: Self = Self {
      simulation,
      weather: GameWeather::new(GameWeatherNames::default()),
      sound_cues,
      one_shots: None,
      bindings: GameBindings::new(&controls, &settings.input),
      controls,
      host,
      camera_manager: Arc::clone(camera_manager),
      object_visuals,
      player_hud,
      crosshair,
      screen: None,
      hud_models,
      search: None,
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
    self.simulation.set_level(name, entered);
    self.show(view, source, environment.as_deref());

    log::info!(
      "Showing level '{}', entered {entered} levels after the first",
      self.simulation.get_level()
    );
  }

  /// Shows `source` in `view` with providers over the loop's frames, and starts the weather of `environment`.
  fn show(&mut self, view: &GameView, source: Arc<dyn WorldLevelSource>, environment: Option<&LevelEnvironment>) {
    // Shots fired while no level took them belong to no place of the new one.
    self.player_hud.forget_shots();
    self.one_shots = view.show(
      source,
      Arc::new(
        GameViewProvider::new(
          Arc::clone(self.simulation.get_loop().get_snapshots()),
          Arc::clone(&self.camera_manager),
          WorldHostCamera::default(),
        )
        .with_player_hud(Arc::clone(&self.player_hud)),
      ),
      Arc::new(
        GameObjectProvider::new(
          Arc::clone(self.simulation.get_loop().get_snapshots()),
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

  /// Takes over from a save the loop put in place: the control rotation faces where the loaded player faces, the levels
  /// entered are the save's, so its level is not shown again, and shots of the replaced state are forgotten.
  pub(crate) fn finish_restore(&mut self, restored: &GameSaveRestored) {
    self.camera_manager.get_control_rotation().face(restored.heading);
    self.simulation.pass_level(restored.entered);
    self.player_hud.forget_shots();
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

  /// Returns the game's simulation: its loop, level, seed, recording and A-Life history.
  pub fn get_simulation(&self) -> &GameSimulation {
    &self.simulation
  }

  /// Returns the game's simulation to take its events and the levels it passed.
  pub(crate) fn get_simulation_mut(&mut self) -> &mut GameSimulation {
    &mut self.simulation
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

  /// Returns the run's host, whose audio the shown level plays through.
  pub(crate) fn get_host(&self) -> &Arc<GamePresentationHost> {
    &self.host
  }

  /// Returns the audio server of the shown level, kept by the run host.
  pub fn get_audio(&self) -> &AudioServer {
    &self.host.get_audio().server
  }

  /// Returns the presentation object visuals the world object provider draws by.
  pub fn get_object_visuals(&self) -> &GameObjectVisuals {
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
      Some(GameScreen::Search { holder }) => Some(self.simulation.get_loop().subscribe(GameSearchModelRead {
        owner: self.simulation.get_player(),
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
  pub fn get_weather(&self) -> &GameWeather {
    &self.weather
  }

  /// Lends the running game to a console line: the simulation's loop and A-Life history, weather and level music
  /// through `view`, recent frame times and view target.
  pub(crate) fn lend_console<'a>(&'a mut self, view: &'a GameView) -> GameConsoleGame<'a> {
    GameConsoleGame {
      server: self.simulation.lend_console(),
      weather: GameConsoleWeather {
        weather: &mut self.weather,
        view,
      },
      music: GameConsoleMusic { view },
      frame_times: view.get_frame_times(),
      camera_manager: &self.camera_manager,
    }
  }

  /// Plays `events` the simulation took, in order: opens the search window over a holder the player's use met in live
  /// play, queues the sounds the loop chose, the player's own steps from the listener at the actor eyes while the view
  /// is on the actor, and flashes each of the player's shots at the muzzle, turning the control rotation by the
  /// player's recoil. Object switching changes nothing here; the world object provider draws online objects from frame
  /// poses. Ticks of a fast-forwarded replay play no sound and flash no shot, since many of them pass in one frame.
  pub(crate) fn play_events(&mut self, events: Vec<LoopEvent<GameEvent>>) {
    let player: ObjectId = self.simulation.get_player();
    let listener: Option<ObjectId> = (self.camera_manager.get_view_target() == GameViewTarget::Actor).then_some(player);

    for told in events {
      // A fast-forwarded tick stood for a moment long past by the time it is played: what it showed or sounded for that
      // moment alone is left out, while its record (logs, history) is kept.
      let is_present: bool = !self.simulation.get_loop().is_fast_forwarded(told.tick);

      // A replayed use searched its holder as the session was recorded, whose window's commands the recording keeps, so
      // only live play opens one.
      if !self.simulation.get_loop().is_replayed(told.tick)
        && let Some(screen) = GameScreen::find_opened(&told.event, player)
      {
        self.set_screen(Some(screen));
      }

      match told.event {
        GameEvent::Sound(cue) => {
          if is_present && let Some(one_shots) = &mut self.one_shots {
            one_shots.play(self.sound_cues.hear(&cue, listener));
          }
        }
        GameEvent::Weapon(event)
          if is_present && event.owner == player && matches!(event.kind, WeaponEventKind::Shot { .. }) =>
        {
          self.player_hud.shoot((
            &event.section,
            event.weapon.get_raw(),
            self.simulation.get_loop().get_snapshots().get_time_of(told.tick),
          ));
        }
        // Logged and kept by the simulation as it took them; the rest shows nothing once.
        _ => {}
      }
    }
  }
}
