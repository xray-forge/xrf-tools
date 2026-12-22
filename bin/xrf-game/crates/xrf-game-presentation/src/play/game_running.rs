use std::sync::Arc;

use xrf_audio::AudioServer;
use xrf_game_contract::MovementHeading;
use xrf_game_loop::LoopEvent;
use xrf_game_objects::ObjectId;
use xrf_game_platform::PlatformEvent;
use xrf_game_server::{GameServerEntered, GameServerOpened, GameSimulation};
use xrf_game_settings::{GameAudioSettings, GameInputSettings, GameSettings, GameStreamingSettings};
use xrf_game_state::GameEvent;
use xrf_game_weapons::WeaponEventKind;
use xrf_level_source::LevelEnvironment;
use xrf_renderer_contract::RenderSceneId;
use xrf_streaming::StreamingPriority;
use xrf_world::{WorldLevelSource, WorldOneShotSounds};

use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::hud::game_hud_visibility::GameHudVisibility;
use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_bindings::GameBindings;
use crate::input::game_controls::GameControls;
use crate::load::game_presentation_host::GamePresentationHost;
use crate::load::game_presentation_load::GamePresentationLoad;
use crate::load::game_presentation_start::GamePresentationStart;
use crate::play::game_level_distances::GameLevelDistances;
use crate::play::game_level_streaming_policy::GameLevelStreamingPolicy;
use crate::play::game_level_streaming_state::GameLevelStreamingState;
use crate::play::game_preloaded_level::GamePreloadedLevel;
use crate::play::game_streamed_level::GameStreamedLevel;
use crate::render::game_view::GameView;
use crate::screen::game_player_screens::GamePlayerScreens;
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

/// Running game on the main thread as presentation shows it, beside the server's simulation of it, which each call
/// needing the loop is lent: level weather, key bindings (tree controls with player bindings over them), event
/// playback (the sounds the loop chose, the player's shots and the search screen), the player's HUD and screens,
/// and the host kept for later levels. The server joins the loop before it is dropped.
pub struct GameRunning {
  /// Weather of the shown level, owned by presentation, not the loop.
  weather: GameWeather,
  sound_cues: GameSoundCues,
  /// One-off sound target in the shown level, without the world; `None` when the view shows no level.
  one_shots: Option<WorldOneShotSounds>,
  /// Tree controls, under the player bindings.
  controls: GameControls,
  bindings: GameBindings,
  /// Run host, kept by the server for the next game; read by the developer panels for audio.
  host: Arc<GamePresentationHost>,
  /// View target, drawn by the view provider and deciding where the player's steps are heard from.
  camera_manager: Arc<GameCameraManager>,
  /// Object visuals shared with the world object provider, which the developer tools read to tell drawn objects from
  /// others.
  object_visuals: Arc<GameObjectVisuals>,
  /// The player's first-person hands and weapon, shared with both world providers.
  player_hud: Arc<GamePlayerHud>,
  /// What of the HUD shows, which the view provider leaves the hands out by.
  hud_visibility: Arc<GameHudVisibility>,
  /// The player's HUD and the screen open over the game.
  screens: GamePlayerScreens,
  /// Objects provider of the level shown, which the next level's follows; `None` before the first is shown.
  objects: Option<Arc<GameObjectProvider>>,
  /// Which levels are kept loaded beside the one played, and how urgently each streams in.
  streaming: GameLevelStreamingPolicy,
  /// The levels kept loaded beside the one shown, the one shown among them once a travel took it there.
  preloaded: Vec<GamePreloadedLevel>,
  /// Levels the streaming policy asked the server to preload, until they are read or shown; one that does not read
  /// stays here, so it is not asked again.
  requested: Vec<String>,
}

impl GameRunning {
  /// Shows the game the server `opened`, its loop running in `simulation`, in `view` through `camera_manager` and by
  /// `hud_visibility`, with the control rotation starting where the player faces. Keys are bound with the input
  /// `settings` over the tree controls, and audio gains are set before the level is first heard, as the background is
  /// heard when `is_background`.
  pub(crate) fn start(
    opened: GameServerOpened<GamePresentationLoad>,
    simulation: &GameSimulation,
    view: &GameView,
    camera_manager: &Arc<GameCameraManager>,
    hud_visibility: &Arc<GameHudVisibility>,
    settings: &GameSettings,
    is_background: bool,
  ) -> Self {
    let GameServerOpened {
      host,
      start:
        GamePresentationStart {
          controls,
          sound_cues,
          camera_effects,
          crosshair,
          hands,
          object_visuals,
        },
      level,
      environment,
      heading,
      weapons,
      graph,
    } = opened;

    camera_manager.get_control_rotation().face(heading);
    camera_manager.set_effects(GameCameraEffects::new(camera_effects));

    let screens: GamePlayerScreens = GamePlayerScreens::new(crosshair, simulation.get_loop(), simulation.get_player());
    let mut running: Self = Self {
      weather: GameWeather::new(GameWeatherNames::default()),
      sound_cues,
      one_shots: None,
      bindings: GameBindings::new(&controls, &settings.input),
      controls,
      host,
      camera_manager: Arc::clone(camera_manager),
      object_visuals: Arc::new(object_visuals),
      player_hud: Arc::new(GamePlayerHud::new(weapons, hands)),
      hud_visibility: Arc::clone(hud_visibility),
      screens,
      objects: None,
      streaming: GameLevelStreamingPolicy::new(graph, &settings.streaming),
      preloaded: Vec::new(),
      requested: Vec::new(),
    };

    running.show(view, simulation, Arc::new(level), environment.as_deref());
    // Nothing of the level is heard until it stands ready, seconds after it is shown.
    running.set_audio(&settings.audio, is_background);

    running
  }

  /// Shows the level the loop of `simulation` `entered` in `view` in place of the one shown: its world source with
  /// fresh providers, its weather and its name, the control rotation facing where the loop faced the player. The game's
  /// day plays on into its cycle.
  pub(crate) fn show_level(
    &mut self,
    view: &GameView,
    simulation: &GameSimulation,
    entered: GameServerEntered<GamePresentationLoad>,
  ) {
    let GameServerEntered {
      name,
      level,
      environment,
      heading,
    } = entered;

    // It reads, whatever became of a preload of it before.
    self.forget_request(&name);

    // The loop faced the player anew, and no mouse turn tells the view: without this it draws the heading left behind
    // while a walk goes the arrival's way.
    self.camera_manager.get_control_rotation().face(heading);

    // Hidden first, so the view forgets the shown level's load and readiness and follows the new one's.
    view.hide();
    self.show(view, simulation, Arc::new(level), environment.as_deref());

    match view.get_scene() {
      Some(scene) => log::info!("Showing level '{name}' as scene {}", scene.0),
      None => log::info!("Showing level '{name}'"),
    }
  }

  /// Shows `source` in `view` with providers over the frames of `simulation`'s loop, and starts the weather of
  /// `environment`.
  fn show(
    &mut self,
    view: &GameView,
    simulation: &GameSimulation,
    source: Arc<dyn WorldLevelSource>,
    environment: Option<&LevelEnvironment>,
  ) {
    // Shots fired while no level took them belong to no place of the new one.
    self.player_hud.forget_shots();

    let mut objects: GameObjectProvider = GameObjectProvider::new(
      Arc::clone(simulation.get_loop().get_snapshots()),
      Arc::clone(&self.object_visuals),
    )
    .with_player_hud(Arc::clone(&self.player_hud));

    if let Some(before) = &self.objects {
      objects = objects.following(before);
    }

    let objects: Arc<GameObjectProvider> = Arc::new(objects);

    self.objects = Some(Arc::clone(&objects));
    self.one_shots = view.show(
      source,
      Arc::new(
        GameViewProvider::new(
          Arc::clone(simulation.get_loop().get_snapshots()),
          Arc::clone(&self.camera_manager),
          GameViewProvider::create_lens(),
        )
        .with_player_hud(Arc::clone(&self.player_hud), Arc::clone(&self.hud_visibility)),
      ),
      objects,
    );
    self.weather = GameWeather::new(environment.map(GameWeatherNames::read).unwrap_or_default());
    // The level's weather from its first frame on, so the game's day is seen; a request made now plays once the world
    // has read the level's weather.
    self.weather.start(view);
  }

  /// Keeps level `name`, read beside the one played, loaded in `view`, followed each frame
  /// ([`Self::follow_streaming`]): pinned unless the streaming policy asked for it, and in place of the same level kept
  /// before. The policy chooses again, as the level may no longer be wanted. A level read while it came to be shown is
  /// not kept: the level shown has its own scene, and a second would hold the level twice.
  pub(crate) fn preload(&mut self, view: &GameView, shown: &str, name: &str, level: Arc<dyn WorldLevelSource>) {
    let is_requested: bool = self.forget_request(name);

    if name.eq_ignore_ascii_case(shown) {
      log::info!("Level '{name}' is shown, so its preload is not kept");

      return;
    }

    let scene: RenderSceneId = view.load_level(level);

    log::info!("Keeping level '{name}' loaded as scene {}", scene.0);

    if let Some(index) = self.preloaded.iter().position(|preloaded| preloaded.is_named(name)) {
      let before: GamePreloadedLevel = self.preloaded.swap_remove(index);

      if before.get_scene() != scene {
        before.unload(view);
      }
    }

    self.preloaded.push(GamePreloadedLevel::new(name, scene, !is_requested));
    self.streaming.choose_again();
  }

  /// Takes level `name` as asked for no more, so the policy may ask for it again; returns whether it was asked for.
  fn forget_request(&mut self, name: &str) -> bool {
    let asked: usize = self.requested.len();

    self.requested.retain(|requested| !requested.eq_ignore_ascii_case(name));

    self.requested.len() < asked
  }

  /// Chooses the levels kept loaded as `settings` say from the next frame (`GameLevelStreamingPolicy`).
  pub(crate) fn set_streaming(&mut self, settings: &GameStreamingSettings) {
    self.streaming.set_settings(settings);
  }

  /// Lets go in `view` of every level kept loaded, as the game stops.
  pub(crate) fn unload_levels(&mut self, view: &GameView) {
    for preloaded in self.preloaded.drain(..) {
      preloaded.unload(view);
    }
  }

  /// Lists the levels `view` holds: level `shown`, active once it stands ready, then each level preloaded beside it,
  /// loaded once it stood ready.
  pub fn list_levels(&self, view: &GameView, shown: &str) -> Vec<GameStreamedLevel> {
    let shown_level: GameStreamedLevel = GameStreamedLevel {
      name: shown.to_owned(),
      state: match view.is_ready() {
        true => GameLevelStreamingState::Active,
        false => GameLevelStreamingState::Loading,
      },
    };
    std::iter::once(shown_level)
      .chain(
        self
          .preloaded
          .iter()
          .filter(|preloaded| !preloaded.is_named(shown))
          .map(GamePreloadedLevel::describe),
      )
      .collect()
  }

  /// Follows the levels kept loaded in `view` for the latest frame of `simulation`: once the player stands nearest
  /// another vertex, those the streaming policy no longer wants go and the rest take their priority, then each follows
  /// its arrival and readiness (`GamePreloadedLevel::follow`). Returns the levels the policy wants preloaded, for the
  /// server to read.
  pub(crate) fn follow_streaming(&mut self, view: &GameView, simulation: &GameSimulation) -> Vec<String> {
    let wanted: Vec<String> = simulation
      .get_latest()
      .and_then(|frame| self.streaming.choose(&frame.state))
      .map(|distances| self.stream_levels(view, simulation.get_level(), &distances))
      .unwrap_or_default();

    for preloaded in &mut self.preloaded {
      preloaded.follow(view, simulation, &self.object_visuals);
    }

    wanted
  }

  /// Applies the levels the streaming policy chose by `distances` while level `shown` is played: lets go in `view` of
  /// each level kept that it no longer wants, unless pinned or shown, sets each kept level's priority, and returns
  /// those wanted that are neither kept, asked for nor shown, noting them asked for.
  fn stream_levels(&mut self, view: &GameView, shown: &str, distances: &GameLevelDistances) -> Vec<String> {
    let (kept, unwanted): (Vec<GamePreloadedLevel>, Vec<GamePreloadedLevel>) =
      std::mem::take(&mut self.preloaded).into_iter().partition(|preloaded| {
        preloaded.is_pinned() || preloaded.is_named(shown) || self.streaming.is_kept(distances, preloaded.get_name())
      });

    for preloaded in unwanted {
      log::info!(
        "Letting level '{}' go; scene {} stays cached until the streaming pools need its memory",
        preloaded.get_name(),
        preloaded.get_scene().0
      );
      preloaded.unload(view);
    }

    self.preloaded = kept;

    for preloaded in &mut self.preloaded {
      let priority: StreamingPriority = self.streaming.prioritize(distances.find(preloaded.get_name()));

      preloaded.set_priority(view, priority);
    }

    let wanted: Vec<String> = self
      .streaming
      .list_wanted(distances)
      .filter(|name| {
        !name.eq_ignore_ascii_case(shown)
          && !self.preloaded.iter().any(|preloaded| preloaded.is_named(name))
          && !self
            .requested
            .iter()
            .any(|requested| requested.eq_ignore_ascii_case(name))
      })
      .map(str::to_owned)
      .collect();

    self.requested.extend(wanted.iter().cloned());

    wanted
  }

  /// Takes over from a save the loop put in place: the control rotation faces `heading`, where the loaded player faces,
  /// and shots of the replaced state are forgotten.
  pub(crate) fn take_restored(&self, heading: MovementHeading) {
    self.camera_manager.get_control_rotation().face(heading);
    self.player_hud.forget_shots();
  }

  /// Returns the binding press for a platform `event`; `None` when no binding reads it.
  pub(crate) fn read_input(&self, event: &PlatformEvent) -> Option<GameBindingPress> {
    self.bindings.read(event)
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

  /// Returns the audio server of the shown level, kept by the run host.
  pub fn get_audio(&self) -> &AudioServer {
    &self.host.get_audio().server
  }

  /// Returns the presentation object visuals the world object provider draws by.
  pub fn get_object_visuals(&self) -> &GameObjectVisuals {
    &self.object_visuals
  }

  /// Returns the player's HUD and screens.
  pub(crate) fn get_screens(&self) -> &GamePlayerScreens {
    &self.screens
  }

  /// Returns the player's HUD and screens to open or close one.
  pub(crate) fn get_screens_mut(&mut self) -> &mut GamePlayerScreens {
    &mut self.screens
  }

  /// Returns the shown level weather as presentation last asked it.
  pub fn get_weather(&self) -> &GameWeather {
    &self.weather
  }

  /// Lends the running game to a console line: `simulation`'s loop and A-Life history, weather and level music through
  /// `view`, recent frame times and view target.
  pub(crate) fn lend_console<'a>(
    &'a mut self,
    view: &'a GameView,
    simulation: &'a GameSimulation,
  ) -> GameConsoleGame<'a> {
    GameConsoleGame {
      server: simulation.lend_console(),
      weather: GameConsoleWeather {
        weather: &mut self.weather,
        view,
      },
      music: GameConsoleMusic { view },
      frame_times: view.get_frame_times(),
      camera_manager: &self.camera_manager,
    }
  }

  /// Plays `events` the server took from `simulation`'s loop, in order: opens the search window over a holder the
  /// player's use met in live play, queues the sounds the loop chose, the player's own steps from the listener at the
  /// actor eyes while the view is on the actor, and flashes each of the player's shots at the muzzle, turning the
  /// control rotation by the player's recoil. Object switching changes nothing here; the world object provider draws
  /// online objects from frame poses. Ticks of a fast-forwarded replay play no sound and flash no shot, since many of
  /// them pass in one frame.
  pub(crate) fn play_events(&mut self, events: Vec<LoopEvent<GameEvent>>, simulation: &GameSimulation) {
    let player: ObjectId = simulation.get_player();
    let listener: Option<ObjectId> = (self.camera_manager.get_view_target() == GameViewTarget::Actor).then_some(player);

    for told in events {
      // A fast-forwarded tick stood for a moment long past by the time it is played: what it showed or sounded for that
      // moment alone is left out, while its record (logs, history) is kept.
      let is_present: bool = !simulation.get_loop().is_fast_forwarded(told.tick);

      // A replayed use searched its holder as the session was recorded, whose window's commands the recording keeps, so
      // only live play opens one.
      if !simulation.get_loop().is_replayed(told.tick) {
        self.screens.take_event(&told.event, simulation.get_loop(), player);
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
          self.player_hud.shoot(
            &event.section,
            event.weapon.get_raw(),
            simulation.get_loop().get_snapshots().get_time_of(told.tick),
          );
        }
        // Logged and kept by the simulation as it took them; the rest shows nothing once.
        _ => {}
      }
    }
  }
}
