use std::sync::Arc;

use xrf_audio::{AudioGains, AudioServer};
use xrf_game_contract::MovementHeading;
use xrf_game_loop::LoopEvent;
use xrf_game_objects::ObjectId;
use xrf_game_platform::PlatformEvent;
use xrf_game_server::{GameServerEntered, GameServerOpened, GameServerPreloaded, GameSimulation};
use xrf_game_settings::{GameAudioSettings, GameInputSettings, GameSettings, GameStreamingSettings};
use xrf_game_state::{GameEquipmentModelRead, GameEvent};
use xrf_game_weapons::WeaponEventKind;
use xrf_level_source::LevelEnvironment;
use xrf_renderer_contract::RenderSceneId;
use xrf_streaming::StreamingPriority;
use xrf_world::{WorldOneShotSounds, WorldSceneSource};

use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::hud::game_hud_visibility::GameHudVisibility;
use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_bindings::GameBindings;
use crate::input::game_controls::GameControls;
use crate::input::game_input_actions::GameInputActions;
use crate::load::game_presentation_host::GamePresentationHost;
use crate::load::game_presentation_load::GamePresentationLoad;
use crate::load::game_presentation_start::GamePresentationStart;
use crate::play::game_followed_restores::GameFollowedRestores;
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
use crate::visual::game_explosions::GameExplosions;
use crate::visual::game_flights::GameFlights;
use crate::visual::game_object_provider::GameObjectProvider;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::visual::game_player_hud::GamePlayerHud;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_names::GameWeatherNames;

/// Running game as presentation shows it, beside the server's simulation, which calls that need the loop receive.
///
/// The server joins the loop before it is dropped.
pub struct GameRunning {
  /// Weather of the shown level, which the loop does not own.
  weather: GameWeather,
  sound_cues: GameSoundCues,
  /// Target of one-off sounds in the shown level; `None` when the view shows no level.
  one_shots: Option<WorldOneShotSounds>,
  /// Controls of the tree, under the player's bindings.
  controls: GameControls,
  actions: GameInputActions,
  bindings: GameBindings,
  /// Host of the run, which the server keeps for the next game.
  host: Arc<GamePresentationHost>,
  /// View target, which also decides where the player's steps are heard from.
  camera_manager: Arc<GameCameraManager>,
  /// Looks of objects, shared with the world's object provider and read by the developer tools.
  object_visuals: Arc<GameObjectVisuals>,
  /// First-person hands and weapon, shared with the world's providers.
  player_hud: Arc<GamePlayerHud>,
  explosions: Arc<GameExplosions>,
  flights: Arc<GameFlights>,
  /// Visible parts of the HUD, by which the view provider hides the hands.
  hud_visibility: Arc<GameHudVisibility>,
  /// HUD and the screen open over the game.
  screens: GamePlayerScreens,
  restores: GameFollowedRestores,
  /// Whether the view still has to show the end of a replay (`follow_replay`).
  is_replay_followed: bool,
  /// Object provider of the shown level, which the next level's continues; `None` before the first.
  objects: Option<Arc<GameObjectProvider>>,
  /// Choice of the levels to preload and their priority.
  streaming: GameLevelStreamingPolicy,
  /// Preloaded levels, including the shown one after a travel to it.
  preloaded: Vec<GamePreloadedLevel>,
  /// Levels the policy requested from the server, until they are read or shown.
  ///
  /// A level that fails to read stays here, so it is not requested again.
  requested: Vec<String>,
}

impl GameRunning {
  /// Creates the running game from what the server `opened` and shows it in `view`.
  ///
  /// The control rotation starts at the player's heading. Audio gains are set before the level is first heard, for the
  /// background when `is_background`.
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
          actions,
          sound_cues,
          camera_effects,
          crosshair,
          hands,
        },
      level,
      environment,
      heading,
      weapons,
      explosions,
      projectiles,
      graph,
    } = opened;

    for name in actions.list_unknown(&settings.input) {
      log::info!("Binding {name} left out: this game has no such action");
    }

    camera_manager.get_control_rotation().face(heading);
    camera_manager.set_effects(GameCameraEffects::new(camera_effects));

    let screens: GamePlayerScreens = GamePlayerScreens::new(crosshair, simulation.get_loop(), simulation.get_player());
    let mut running: Self = Self {
      weather: GameWeather::new(GameWeatherNames::default()),
      flights: Arc::new(GameFlights::new(projectiles, sound_cues.share_definitions())),
      sound_cues,
      one_shots: None,
      bindings: GameBindings::new(&controls, &actions, &settings.input),
      controls,
      actions,
      host,
      camera_manager: Arc::clone(camera_manager),
      object_visuals: Arc::default(),
      player_hud: Arc::new(
        GamePlayerHud::new(weapons, hands).with_equipment(simulation.get_loop().subscribe(GameEquipmentModelRead {
          owner: simulation.get_player(),
        })),
      ),
      explosions: Arc::new(GameExplosions::new(explosions)),
      hud_visibility: Arc::clone(hud_visibility),
      screens,
      restores: GameFollowedRestores::default(),
      // A short replay may be over before the first frame.
      is_replay_followed: true,
      objects: None,
      streaming: GameLevelStreamingPolicy::new(graph, &settings.streaming),
      preloaded: Vec::new(),
      requested: Vec::new(),
    };

    running.show(view, simulation, Arc::new(level), environment.as_deref());
    // Nothing of the level is heard until it is ready, seconds after it is shown.
    running.set_audio(&settings.audio, is_background);

    running
  }

  /// Shows the level the loop `entered` in `view`, with new providers and weather, and turns the control rotation to
  /// the player's new heading.
  ///
  /// The game's time of day continues.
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

    // The level has read, so an earlier failure of its preload no longer counts.
    self.forget_request(&name);

    // Without this, the view keeps the old heading while the player walks along the new one.
    self.camera_manager.get_control_rotation().face(heading);

    view.hide();
    self.show(view, simulation, Arc::new(level), environment.as_deref());

    match view.get_scene() {
      Some(scene) => log::info!("Showing level '{name}' as scene {}", scene.0),
      None => log::info!("Showing level '{name}'"),
    }
  }

  /// Shows `source` in `view` with providers over `simulation`'s frames, and starts the weather of `environment`.
  fn show(
    &mut self,
    view: &GameView,
    simulation: &GameSimulation,
    source: Arc<dyn WorldSceneSource>,
    environment: Option<&LevelEnvironment>,
  ) {
    self.drop_transient_state();

    let mut objects: GameObjectProvider = GameObjectProvider::new(
      Arc::clone(simulation.get_loop().get_snapshots()),
      Arc::clone(&self.object_visuals),
    )
    .with_player_hud(Arc::clone(&self.player_hud))
    .with_explosions(Arc::clone(&self.explosions))
    .with_flights(Arc::clone(&self.flights));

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
      &self.camera_manager,
    );
    self.weather = GameWeather::new(environment.map(GameWeatherNames::read).unwrap_or_default());
    // A request made now plays once the world has read the level's weather.
    self.weather.start(view);
  }

  /// Keeps the level read as `preloaded` loaded in `view`, replacing an earlier preload of it.
  ///
  /// It is pinned unless the streaming policy requested it, and the policy then chooses again, as the level may no
  /// longer be wanted. A level that is already shown is not kept, since that would load it twice.
  pub(crate) fn preload(&mut self, view: &GameView, shown: &str, preloaded: GameServerPreloaded<GamePresentationLoad>) {
    let GameServerPreloaded {
      name,
      level,
      placements,
    } = preloaded;
    let is_requested: bool = self.forget_request(&name);

    if name.eq_ignore_ascii_case(shown) {
      log::info!("Level '{name}' is shown, so its preload is not kept");

      return;
    }

    let scene: RenderSceneId = view.load_level(Arc::new(level));

    log::info!("Keeping level '{name}' loaded as scene {}", scene.0);

    if let Some(index) = self.preloaded.iter().position(|preloaded| preloaded.is_named(&name)) {
      let before: GamePreloadedLevel = self.preloaded.swap_remove(index);

      if before.get_scene() != scene {
        before.unload(view);
      }
    }

    self
      .preloaded
      .push(GamePreloadedLevel::new(name, placements, scene, !is_requested));
    self.streaming.choose_again();
  }

  /// Removes level `name` from the policy's requests, returning whether it was there.
  fn forget_request(&mut self, name: &str) -> bool {
    let asked: usize = self.requested.len();

    self.requested.retain(|requested| !requested.eq_ignore_ascii_case(name));

    self.requested.len() < asked
  }

  /// Applies `settings` to the choice of preloaded levels (`GameLevelStreamingPolicy`).
  pub(crate) fn set_streaming(&mut self, settings: &GameStreamingSettings) {
    self.streaming.set_settings(settings);
  }

  /// Unloads every preloaded level from `view`.
  pub(crate) fn unload_levels(&mut self, view: &GameView) {
    for preloaded in self.preloaded.drain(..) {
      preloaded.unload(view);
    }
  }

  /// Lists the levels `view` holds with their streaming states, the level `shown` first.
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

  /// Follows the preloaded levels for the latest frame of `simulation`, and returns the levels the server must preload.
  ///
  /// The policy chooses again once the player is nearest to another vertex.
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

  /// Applies the streaming policy's choice by `distances` while level `shown` is played.
  ///
  /// It unloads levels no longer wanted, unless pinned or shown, and sets the priority of the rest. It returns the
  /// wanted levels that are not loaded, requested or shown, and marks them requested.
  fn stream_levels(&mut self, view: &GameView, shown: &str, distances: &GameLevelDistances) -> Vec<String> {
    let (kept, unwanted): (Vec<GamePreloadedLevel>, Vec<GamePreloadedLevel>) =
      std::mem::take(&mut self.preloaded).into_iter().partition(|preloaded| {
        preloaded.is_pinned() || preloaded.is_named(shown) || self.streaming.is_kept(distances, preloaded.get_name())
      });

    for preloaded in unwanted {
      log::info!(
        "Letting level '{}' go; scene {} stays cached while the streaming pools keep it",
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

  /// Turns the control rotation to the `heading` of the player of a save the loop restored in place.
  pub(crate) fn take_restored(&self, heading: MovementHeading) {
    self.camera_manager.get_control_rotation().face(heading);
  }

  /// Turns the control rotation to the replayed player's heading, so the view shows the recording and play continues
  /// from where it ended.
  ///
  /// It turns once more after the replay's end, whose last frames may all pass between two calls. A free camera is not
  /// affected.
  pub(crate) fn follow_replay(&mut self, simulation: &GameSimulation) {
    // Read before the frame: the loop publishes the last replayed frame before it ends the replay.
    let is_replaying: bool = simulation.get_loop().is_replaying();

    if (is_replaying || self.is_replay_followed)
      && let Some(latest) = simulation.get_latest()
    {
      self
        .camera_manager
        .get_control_rotation()
        .face(latest.state.camera.get_heading());
    }

    self.is_replay_followed = is_replaying;
  }

  /// Drops what does not outlive a load or a level change: the open screen, the one-off sounds, and the particles and
  /// lights of shots and explosions.
  fn drop_transient_state(&mut self) {
    self.screens.close();

    if let Some(one_shots) = &self.one_shots {
      one_shots.stop_all();
    }

    if let Some(objects) = &self.objects {
      objects.forget_effects();
    }
  }

  /// Returns the press of `event` under the bindings, or `None` when no binding reads it.
  pub(crate) fn read_input(&self, event: &PlatformEvent) -> Option<GameBindingPress> {
    self.bindings.read(event)
  }

  /// Sets the level's sound gains from `audio` from the next audio block, for the background when `is_background`.
  pub(crate) fn set_audio(&self, audio: &GameAudioSettings, is_background: bool) {
    self.get_audio().set_gains(audio.get_gains(is_background));
  }

  /// Silences every sound of the game from the next audio block.
  pub(crate) fn mute(&self) {
    self.get_audio().set_gains(AudioGains {
      master: 0.0,
      ..AudioGains::default()
    });
  }

  /// Rebinds the keys of `input` over the tree's controls.
  pub(crate) fn rebind(&mut self, input: &GameInputSettings) {
    self.bindings = GameBindings::new(&self.controls, &self.actions, input);
  }

  /// Returns the audio server.
  pub fn get_audio(&self) -> &AudioServer {
    &self.host.get_audio().server
  }

  /// Returns the looks the world's object provider draws objects by.
  pub fn get_object_visuals(&self) -> &GameObjectVisuals {
    &self.object_visuals
  }

  /// Returns the player's HUD and screens.
  pub(crate) fn get_screens(&self) -> &GamePlayerScreens {
    &self.screens
  }

  /// Returns the player's HUD and screens, to open or close one.
  pub(crate) fn get_screens_mut(&mut self) -> &mut GamePlayerScreens {
    &mut self.screens
  }

  /// Returns the weather of the shown level, as last requested.
  pub fn get_weather(&self) -> &GameWeather {
    &self.weather
  }

  /// Lends the running game to a console line.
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

  /// Plays `events` of `simulation`'s loop, in order.
  ///
  /// It opens the search window for the player's use of a holder, plays the sounds the loop chose, and shows explosions
  /// and the player's shots with their recoil. The player's own steps are heard from the actor's eyes only while the
  /// view is on the actor.
  ///
  /// Events from before the latest load are left out. Replayed ticks open no window, and ticks of a fast-forwarded
  /// replay also play no sound and show no shot or explosion.
  pub(crate) fn play_events(&mut self, events: Vec<LoopEvent<GameEvent>>, simulation: &GameSimulation) {
    let player: ObjectId = simulation.get_player();
    let listener: Option<ObjectId> = (self.camera_manager.get_view_target() == GameViewTarget::Actor).then_some(player);
    let latest: Option<u64> = simulation.get_latest().map(|latest| latest.restores);

    if self.restores.follow(latest, &events) {
      self.drop_transient_state();
    }

    for told in events {
      if self.restores.is_outdated(&told) {
        continue;
      }

      // Many fast-forwarded ticks pass in one frame, so their sounds, shots and explosions are skipped.
      let is_present: bool = !simulation.get_loop().is_fast_forwarded(told.tick);

      // The recording already holds the commands of the search window, so only live play opens one.
      if !simulation.get_loop().is_replayed(told.tick) {
        self.screens.take_event(&told.event, simulation.get_loop(), player);
      }

      match told.event {
        GameEvent::Sound(cue) => {
          if is_present && let Some(one_shots) = &mut self.one_shots {
            for one_shot in self.sound_cues.hear(&cue, listener) {
              one_shots.play(one_shot);
            }
          }
        }
        GameEvent::Explosion(explosion) if is_present => self
          .explosions
          .show(&explosion, simulation.get_loop().get_snapshots().get_time_of(told.tick)),
        GameEvent::Weapon(event)
          if is_present
            && event.owner == player
            && let WeaponEventKind::Shot { is_suppressed, .. } = event.kind =>
        {
          self.player_hud.shoot(
            &event.config,
            event.weapon.get_raw(),
            is_suppressed,
            simulation.get_loop().get_snapshots().get_time_of(told.tick),
          );
        }
        // The simulation has already logged and kept these.
        _ => {}
      }
    }
  }
}
