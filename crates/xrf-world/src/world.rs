use std::sync::Arc;
use std::time::Instant;

use xrf_collections::HashMap;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{
  RenderSceneFeedback, RenderSceneFrame, RenderSceneId, RenderViewFrame, RenderViewInput, RenderViewportId, RenderWorld,
};
use xrf_setting_schema::SettingSchema;
use xrf_streaming::{LoadWorkers, StreamingPriority};

use crate::contract::camera::world_camera::WorldCamera;
use crate::contract::camera::world_camera_command::WorldCameraCommand;
use crate::contract::camera::world_input_event::WorldInputEvent;
use crate::contract::level::world_level_findings::WorldLevelFindings;
use crate::contract::level::world_model_pose::WorldModelPose;
use crate::contract::level::world_surface_geometry::WorldSurfaceGeometry;
use crate::contract::settings::world_settings::WorldSettings;
use crate::contract::sound::report::world_scene_sound::WorldSceneSound;
use crate::contract::sound::world_music_command::WorldMusicCommand;
use crate::contract::weather::world_weather_control::WorldWeatherControl;
use crate::contract::weather::world_weather_play::WorldWeatherPlay;
use crate::contract::weather::world_weather_transition::WorldWeatherTransition;
use crate::contract::world_toggles::WorldToggles;
use crate::host::object::world_object_light::WorldObjectLight;
use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::sound::world_one_shot_sounds::WorldOneShotSounds;
use crate::host::world_event_sink::WorldEventSink;
use crate::host::world_level_parts::WorldLevelParts;
use crate::host::world_scene_source::WorldSceneSource;
use crate::host::world_view_provider::WorldViewProvider;
use crate::level::level_update_context::LevelUpdateContext;
use crate::level::world_level::WorldLevel;
use crate::sound::level::listener_room::ListenerRoom;
use crate::sound::level::listener_room_candidate::ListenerRoomCandidate;
use crate::sound::level::sound_update_context::SoundUpdateContext;
use crate::weather::viewport_weather::ViewportWeather;
use crate::world_scene::WorldScene;
use crate::world_viewport::WorldViewport;

/// Cameras, weather and scenes of every viewport, moved before each frame for the renderer to draw.
///
/// Each viewport has its own camera and weather. A scene is streamed, posed and played once for every viewport showing
/// it, driven by the first of them, or kept resident with no viewport. The host steers the world; the render thread
/// runs it.
pub struct World {
  viewports: HashMap<RenderViewportId, WorldViewport>,
  scenes: HashMap<RenderSceneId, WorldScene>,
  /// Id of the next scene; ids are never reused.
  next_scene: u32,
  /// Pool that reads the levels and weather.
  workers: LoadWorkers,
  settings: WorldSettings,
  /// Listener candidates in the order `get_listener` tries them: pinned, named by the host, last shown a level.
  pinned: Option<RenderViewportId>,
  listener: Option<RenderViewportId>,
  last_shown: Option<RenderViewportId>,
}

impl World {
  /// Priority of a resident level until its host sets one ([`Self::set_level_priority`]), behind every shown level.
  pub const RESIDENT_PRIORITY: StreamingPriority = StreamingPriority::Low;

  pub fn new(workers: LoadWorkers) -> Self {
    Self {
      viewports: HashMap::new(),
      scenes: HashMap::new(),
      next_scene: 1,
      workers,
      settings: WorldSettings::default(),
      pinned: None,
      listener: None,
      last_shown: None,
    }
  }

  /// Applies `settings` to every level from the next frame on, clamped to their bounds.
  pub fn set_settings(&mut self, mut settings: WorldSettings) {
    settings.hold_to_bounds();
    self.settings = settings;
  }

  /// Makes `viewport` the listener from the next frame on; every other scene plays on silently.
  ///
  /// A pinned viewport is heard instead until it is unpinned.
  pub fn set_listener(&mut self, viewport: RenderViewportId) {
    self.listener = Some(viewport);
  }

  /// Pins the listener to `viewport` from the next frame on, over the one the host names; `None` unpins it.
  pub fn pin_listener(&mut self, viewport: Option<RenderViewportId>) {
    self.pinned = viewport;
  }

  /// Returns the sound report of the scene a viewport shows, or `None` when it shows no level.
  pub fn report_sound(&mut self, viewport: RenderViewportId) -> Option<WorldSceneSound> {
    let id: RenderSceneId = self.viewports.get(&viewport)?.scene?;
    let scene: &mut WorldScene = self.scenes.get_mut(&id)?;

    Some(WorldSceneSound {
      scene: id,
      report: scene.level.report_sound(),
    })
  }

  /// Returns whether the scene a viewport shows plays sound that a sequence could record.
  ///
  /// False without a level, when the level's host opened no sound sink, or before a viewport has drawn its first frame.
  pub fn has_sound(&self, viewport: RenderViewportId) -> bool {
    self
      .viewports
      .get(&viewport)
      .and_then(|world| world.scene)
      .and_then(|id| self.scenes.get(&id))
      .is_some_and(|scene| scene.level.has_sound())
  }

  /// Applies a music command to the scene a viewport shows, and returns whether it could.
  ///
  /// It cannot without a level, or before the level's sounds are read.
  pub fn command_music(&mut self, viewport: RenderViewportId, command: &WorldMusicCommand) -> bool {
    let scene: Option<RenderSceneId> = self.viewports.get(&viewport).and_then(|world| world.scene);

    scene
      .and_then(|id| self.scenes.get_mut(&id))
      .is_some_and(|scene| scene.level.command_music(command))
  }

  /// Returns the first attached viewport among the pinned one, the one the host named and the last shown a level.
  pub(crate) fn get_listener(&self) -> Option<RenderViewportId> {
    let is_attached = |viewport: &RenderViewportId| self.viewports.contains_key(viewport);

    self
      .pinned
      .filter(is_attached)
      .or(self.listener.filter(is_attached))
      .or(self.last_shown.filter(is_attached))
  }

  /// Starts a viewport's world, which publishes its camera and weather on `sink`.
  ///
  /// Only this starts one: a command or a frame naming a detached viewport does nothing.
  pub fn attach(&mut self, viewport: RenderViewportId, sink: Box<dyn WorldEventSink>) {
    let workers: &LoadWorkers = &self.workers;

    self
      .viewports
      .entry(viewport)
      .or_insert_with(|| {
        let now: Instant = Instant::now();

        WorldViewport::new(ViewportWeather::new(now, workers), now)
      })
      .set_sink(sink);
  }

  pub fn detach(&mut self, viewport: RenderViewportId) {
    self.leave_scene(viewport);
    self.viewports.remove(&viewport);
  }

  /// Sets which parts of a viewport's world play from its next frame on.
  pub fn set_toggles(&mut self, viewport: RenderViewportId, toggles: WorldToggles) {
    if let Some(world) = self.viewports.get_mut(&viewport) {
      world.toggles = toggles;
    }
  }

  /// Sets whether the host covers a viewport's picture from its next frame on, as a loading view does.
  ///
  /// The level a covered viewport drives streams at load pace, whether or not it is opening.
  pub fn set_covered(&mut self, viewport: RenderViewportId, is_covered: bool) {
    if let Some(world) = self.viewports.get_mut(&viewport) {
      world.is_covered = is_covered;
    }
  }

  pub fn set_camera(&mut self, viewport: RenderViewportId, camera: WorldCamera) {
    if let Some(world) = self.viewports.get_mut(&viewport) {
      world.camera.describe(camera);
    }
  }

  /// Hands a viewport's camera to the host's provider, read each frame from the next one, with its weather clock when
  /// the host runs the day.
  ///
  /// [`Self::set_camera`] takes the camera back. Host-only channel, not part of the page contract.
  pub fn set_view_provider(&mut self, viewport: RenderViewportId, provider: Arc<dyn WorldViewProvider>) {
    if let Some(world) = self.viewports.get_mut(&viewport) {
      world.camera.set_provider(provider);
    }
  }

  /// Releases the host's view provider of a viewport, which returns to its default camera on the next frame.
  ///
  /// Host-only channel, not part of the page contract.
  pub fn release_view_provider(&mut self, viewport: RenderViewportId) {
    if let Some(world) = self.viewports.get_mut(&viewport) {
      world.camera.release_provider();
    }
  }

  /// Places the objects of a viewport's scene from the host's provider from the next frame on, replacing the level's
  /// spawn for every viewport showing the scene.
  ///
  /// Objects that a previous provider also listed keep their models. Only a shown scene reads the provider, and it
  /// keeps the provider across reopens and renderer restarts. A viewport without a level is ignored. Host-only channel,
  /// not part of the page contract.
  pub fn set_object_provider(&mut self, viewport: RenderViewportId, provider: Arc<dyn WorldObjectProvider>) {
    let scene: Option<RenderSceneId> = self.viewports.get(&viewport).and_then(|world| world.scene);

    if let Some(scene) = scene.and_then(|id| self.scenes.get_mut(&id)) {
      scene.set_provider(provider);
    }
  }

  pub fn command_camera(&mut self, viewport: RenderViewportId, command: WorldCameraCommand) {
    if let Some(world) = self.viewports.get_mut(&viewport) {
      world.camera.command(command);
    }
  }

  pub fn send_input(&mut self, viewport: RenderViewportId, event: &WorldInputEvent) {
    if let Some(world) = self.viewports.get_mut(&viewport) {
      world.camera.input(event);
    }
  }

  /// Shows a level in a viewport, or nothing, and plays its weather there; returns the scene, which load reports name.
  ///
  /// Sources with the same scene key share one scene, whether shown elsewhere or kept resident; any other source gets a
  /// new scene that streams in from the next frame. A viewport already showing the shared scene keeps it, and its
  /// weather plays on.
  pub fn show_level(
    &mut self,
    viewport: RenderViewportId,
    source: Option<Arc<dyn WorldSceneSource>>,
  ) -> Option<RenderSceneId> {
    // A detached viewport shows nothing, since no detach would ever release the scene.
    if !self.viewports.contains_key(&viewport) {
      return None;
    }

    let key: Option<String> = source.as_ref().and_then(|source| source.get_scene_key());

    if let Some(id) = key.as_deref().and_then(|key| self.find_shown_scene(viewport, key)) {
      self.last_shown = Some(viewport);

      return Some(id);
    }

    self.leave_scene(viewport);
    self.get_viewport(viewport).weather.show(source.clone());

    let id: RenderSceneId = self.find_or_open_scene(source?, key, StreamingPriority::Highest);

    if let Some(scene) = self.scenes.get_mut(&id) {
      scene.viewers.push(viewport);
      scene.follow_driver(&self.viewports);
      scene.follow_priority();
    }

    self.get_viewport(viewport).scene = Some(id);
    self.last_shown = Some(viewport);

    Some(id)
  }

  /// Keeps a level loaded whether or not a viewport shows it, and returns its scene.
  ///
  /// The scene is the one shared by the source's key, or a new one that streams in from the next frame and takes its
  /// objects from `objects` (the level's spawn for `None`). Nothing in it plays until [`Self::show_level`] shows it.
  pub fn load_level(
    &mut self,
    source: Arc<dyn WorldSceneSource>,
    objects: Option<Arc<dyn WorldObjectProvider>>,
  ) -> RenderSceneId {
    let key: Option<String> = source.get_scene_key();
    let is_new: bool = key.as_deref().and_then(|key| self.find_scene(key)).is_none();
    let id: RenderSceneId = self.find_or_open_scene(source, key, Self::RESIDENT_PRIORITY);

    if let Some(scene) = self.scenes.get_mut(&id) {
      scene.is_resident = true;
      scene.follow_priority();

      if let Some(objects) = objects.filter(|_| is_new) {
        scene.set_provider(objects);
      }
    }

    id
  }

  /// Sets the load priority of a level kept by [`Self::load_level`] while no viewport shows it, from the next frame on.
  ///
  /// It starts at [`Self::RESIDENT_PRIORITY`]; a shown level streams at the highest.
  pub fn set_level_priority(&mut self, scene: RenderSceneId, priority: StreamingPriority) {
    if let Some(kept) = self.scenes.get_mut(&scene) {
      kept.resident_priority = priority;
      kept.follow_priority();
    }
  }

  /// Reads `models`, with the skeletons of animated ones, into a kept scene from the next frame on, before the objects
  /// that use them arrive.
  ///
  /// The objects are then drawn, traced and posed as soon as the level shows. A shown scene drops models that stay
  /// unused for a while. An unknown scene is ignored.
  pub fn preload_models(&mut self, scene: RenderSceneId, models: &[WorldObjectModel]) {
    if let Some(kept) = self.scenes.get_mut(&scene) {
      kept.preload_models(models);
    }
  }

  /// Reads `lights` into a kept scene from the next frame on, before the objects that give them arrive, so that they
  /// light the level's first frame. The texture of a projector is only asked for as its light is placed. An unknown
  /// scene is ignored.
  pub fn preload_lights(&mut self, scene: RenderSceneId, lights: &[WorldObjectLight]) {
    if let Some(kept) = self.scenes.get_mut(&scene) {
      kept.preload_lights(lights);
    }
  }

  /// Stops keeping a level loaded by [`Self::load_level`].
  ///
  /// Once no viewport shows it, a scene that was never ready or has no key is dropped. Any other is released: kept at
  /// the lowest priority until the renderer evicts it or a source asks for the level again.
  pub fn unload_level(&mut self, scene: RenderSceneId) {
    if let Some(kept) = self.scenes.get_mut(&scene) {
      kept.is_resident = false;
      kept.follow_priority();
    }

    self.release_scene(scene);
  }

  /// Stops sharing the scene of `key`, which no source will ask for again.
  ///
  /// It is dropped once it is neither shown nor resident, without waiting for the renderer to evict it.
  pub fn forget_scene(&mut self, key: &str) {
    let Some(id) = self.find_scene(key) else {
      return;
    };

    if let Some(scene) = self.scenes.get_mut(&id) {
      scene.key = None;
    }

    self.release_scene(id);
  }

  /// Moves the scene shared by `key` to `source`, a newer source of the same level, keeping its id and viewers.
  ///
  /// Only the parts `reload` names are read again, each replacing what was drawn once read. Returns the scene, or
  /// `None` when none has the key.
  pub fn reload_scene(
    &mut self,
    key: &str,
    source: Arc<dyn WorldSceneSource>,
    reload: WorldLevelParts,
  ) -> Option<RenderSceneId> {
    let id: RenderSceneId = self.find_scene(key)?;
    let scene: &mut WorldScene = self.scenes.get_mut(&id)?;

    scene.level.reload(Arc::clone(&source), reload);

    for viewer in &scene.viewers {
      if let Some(world) = self.viewports.get_mut(viewer) {
        world.weather.follow(Arc::clone(&source));
      }
    }

    Some(id)
  }

  /// Streams the level of `key` afresh from `source` as a new scene, which every viewer of the old one then shows with
  /// its weather read again.
  ///
  /// Returns the new scene, or `None` when none has the key or the old one was already released, which is then dropped.
  pub fn reopen_scene(&mut self, key: &str, source: Arc<dyn WorldSceneSource>) -> Option<RenderSceneId> {
    let before: RenderSceneId = self.find_scene(key)?;

    if self.scenes.get(&before).is_some_and(WorldScene::is_released) {
      self.scenes.remove(&before);

      return None;
    }

    let WorldScene {
      key,
      viewers,
      objects,
      is_resident,
      resident_priority,
      ..
    } = self.scenes.remove(&before)?;
    let id: RenderSceneId = self.take_scene_id();
    let mut scene: WorldScene = WorldScene {
      level: WorldLevel::start(
        Arc::clone(&source),
        &self.workers,
        WorldScene::choose_priority(&viewers, is_resident, resident_priority),
      ),
      key,
      viewers,
      objects,
      is_resident,
      resident_priority,
    };

    scene.follow_provider();
    scene.follow_driver(&self.viewports);

    for viewer in &scene.viewers {
      if let Some(world) = self.viewports.get_mut(viewer) {
        world.scene = Some(id);
        world.weather.show(Some(Arc::clone(&source)));
      }
    }

    self.scenes.insert(id, scene);

    Some(id)
  }

  /// Poses a viewport's skinned objects from the next frame on; a shared scene uses its driver's pose.
  pub fn pose_model(&mut self, viewport: RenderViewportId, pose: &WorldModelPose) {
    let Some(world) = self.viewports.get_mut(&viewport) else {
      return;
    };

    world.pose = pose.clone();

    if let Some(scene) = world
      .scene
      .and_then(|id| self.scenes.get_mut(&id))
      .filter(|scene| scene.get_driver() == Some(viewport))
    {
      scene.level.set_pose(pose);
    }
  }

  /// Measures the geometry each shader table entry draws in the resident sectors of a viewport's level.
  pub fn measure_surfaces(&self, viewport: RenderViewportId) -> Vec<WorldSurfaceGeometry> {
    self
      .get_scene(viewport)
      .map(|scene| scene.level.measure_surfaces())
      .unwrap_or_default()
  }

  /// Returns the parts of a viewport's level that could not be drawn as asked so far.
  pub fn describe_findings(&self, viewport: RenderViewportId) -> WorldLevelFindings {
    self
      .get_scene(viewport)
      .map(|scene| scene.level.describe_findings())
      .unwrap_or_default()
  }

  pub fn play_weather(
    &mut self,
    viewport: RenderViewportId,
    play: WorldWeatherPlay,
    transition: WorldWeatherTransition,
  ) {
    if let Some(world) = self.viewports.get_mut(&viewport) {
      world.weather.play(play, transition);
    }
  }

  pub fn set_weather_control(&mut self, viewport: RenderViewportId, control: WorldWeatherControl) {
    if let Some(world) = self.viewports.get_mut(&viewport) {
      world.weather.set_control(control);
    }
  }

  pub fn seek_weather(&mut self, viewport: RenderViewportId, time: f32) {
    if let Some(world) = self.viewports.get_mut(&viewport) {
      world.weather.seek(time);
    }
  }

  pub fn play_weather_effect(&mut self, viewport: RenderViewportId, name: Option<&str>) {
    if let Some(world) = self.viewports.get_mut(&viewport) {
      world.weather.play_effect(name);
    }
  }

  /// Plays an ambient effect of the weather on the next frame, ending the current one; none plays indoors.
  ///
  /// It plays near the camera of the viewport driving this viewport's scene.
  pub fn play_ambient_effect(&mut self, viewport: RenderViewportId) {
    let scene: Option<RenderSceneId> = self.viewports.get(&viewport).and_then(|world| world.scene);

    if let Some(scene) = scene.and_then(|id| self.scenes.get_mut(&id)) {
      scene.level.play_ambient_now();
    }
  }

  /// Opens host one-shot sounds for the level a viewport shows; `None` without a level.
  ///
  /// Open them once per level and play from the host's thread.
  pub fn open_one_shot_sounds(&self, viewport: RenderViewportId) -> Option<WorldOneShotSounds> {
    self.get_scene(viewport).map(|scene| scene.level.open_one_shot_sounds())
  }

  /// Returns the scene a viewport shows.
  fn get_scene(&self, viewport: RenderViewportId) -> Option<&WorldScene> {
    self.scenes.get(&self.viewports.get(&viewport)?.scene?)
  }

  /// Finds the scene shared by `key`.
  fn find_scene(&self, key: &str) -> Option<RenderSceneId> {
    self
      .scenes
      .iter()
      .find(|(_, scene)| scene.key.as_deref() == Some(key))
      .map(|(id, _)| *id)
  }

  /// Finds the scene shared by `key` when the viewport already shows it.
  fn find_shown_scene(&self, viewport: RenderViewportId, key: &str) -> Option<RenderSceneId> {
    let id: RenderSceneId = self.viewports.get(&viewport)?.scene?;

    (self.scenes.get(&id)?.key.as_deref() == Some(key)).then_some(id)
  }

  /// Finds the scene shared by `key`, or opens a new one for `source` that loads at `priority` from the next frame on.
  fn find_or_open_scene(
    &mut self,
    source: Arc<dyn WorldSceneSource>,
    key: Option<String>,
    priority: StreamingPriority,
  ) -> RenderSceneId {
    if let Some(id) = key.as_deref().and_then(|key| self.find_scene(key)) {
      return id;
    }

    let id: RenderSceneId = self.take_scene_id();

    self.scenes.insert(
      id,
      WorldScene {
        level: WorldLevel::start(source, &self.workers, priority),
        key,
        viewers: Vec::new(),
        objects: None,
        is_resident: false,
        resident_priority: Self::RESIDENT_PRIORITY,
      },
    );

    id
  }

  /// Takes a scene id that was never used before.
  fn take_scene_id(&mut self) -> RenderSceneId {
    let id: RenderSceneId = RenderSceneId(self.next_scene);

    self.next_scene += 1;

    id
  }

  /// Removes a viewport from the scene it shows and releases a scene left without viewers (`release_scene`).
  ///
  /// When the driver leaves, the next viewer drives the scene and sets its pose.
  fn leave_scene(&mut self, viewport: RenderViewportId) {
    let Some(id) = self.viewports.get_mut(&viewport).and_then(|world| world.scene.take()) else {
      return;
    };

    if let Some(scene) = self.scenes.get_mut(&id) {
      let was_driving: bool = scene.get_driver() == Some(viewport);

      scene.viewers.retain(|it| *it != viewport);
      scene.follow_priority();

      if was_driving {
        scene.follow_driver(&self.viewports);
      }
    }

    self.release_scene(id);
  }

  /// Drops scene `id` when it is released and keeping it has no use: it was never ready, or it has no key to be asked
  /// for again.
  fn release_scene(&mut self, id: RenderSceneId) {
    if self
      .scenes
      .get(&id)
      .is_some_and(|scene| scene.is_released() && (scene.key.is_none() || !scene.level.has_been_ready()))
    {
      self.scenes.remove(&id);
    }
  }

  /// Returns the world of an attached viewport.
  fn get_viewport(&mut self, viewport: RenderViewportId) -> &mut WorldViewport {
    self.viewports.get_mut(&viewport).expect("the viewport is attached")
  }
}

impl RenderWorld for World {
  fn get_asked_scene(&self, viewport: RenderViewportId) -> Option<RenderSceneId> {
    self.viewports.get(&viewport)?.scene
  }

  fn advance_view(&mut self, viewport: RenderViewportId, input: RenderViewInput<'_>) -> RenderViewFrame {
    xrf_profiler::scope!("advance view");

    let scene: Option<&mut WorldScene> = self
      .viewports
      .get(&viewport)
      .and_then(|world| world.scene)
      .and_then(|id| self.scenes.get_mut(&id));
    let (ambient, level) = match scene {
      Some(scene) => (scene.level.report_ambient(), scene.level.get_weather()),
      None => (None, None),
    };

    // A frame drawn before the attach or after the detach starts no world.
    self
      .viewports
      .get_mut(&viewport)
      .map_or_else(RenderViewFrame::default, |world| world.advance(input, ambient, level))
  }

  fn advance_scenes(
    &mut self,
    now: Instant,
    mut feedback: HashMap<RenderSceneId, RenderSceneFeedback>,
  ) -> HashMap<RenderSceneId, RenderSceneFrame> {
    xrf_profiler::scope!("advance scenes");

    let mut frames: HashMap<RenderSceneId, RenderSceneFrame> = HashMap::with_capacity(self.scenes.len());
    let listener: Option<RenderViewportId> = self.get_listener();
    let room: Option<RenderSceneId> = ListenerRoom::choose(self.scenes.iter().map(|(id, scene)| {
      ListenerRoomCandidate {
        scene: *id,
        is_listened: listener.is_some_and(|listener| scene.viewers.contains(&listener)),
        is_capturing_sequence: scene
          .viewers
          .iter()
          .filter_map(|viewer| self.viewports.get(viewer))
          .any(|viewer| viewer.sequence.is_some()),
      }
    }));

    // A resident scene without viewers streams with the default toggles.
    let resident: WorldToggles = WorldToggles::default();

    // Drop a released scene that the renderer evicted, unless a source asked for its level again.
    self
      .scenes
      .retain(|id, scene| !(scene.is_released() && feedback.get(id).is_some_and(|feedback| feedback.is_evicted)));

    for (id, scene) in &mut self.scenes {
      // Feedback is reported once, so take it even in a frame without a driving viewport.
      scene.level.take_feedback(feedback.remove(id).unwrap_or_default());

      let Some((driver, driving)) = scene
        .get_driver()
        .and_then(|driver| Some((driver, self.viewports.get(&driver)?)))
      else {
        let mut frame: RenderSceneFrame = scene.level.advance_resident(now, *id, &resident);

        frame.is_released = scene.is_released();
        frames.insert(*id, frame);

        continue;
      };
      // A viewport drawing a sequence hears the scene at the sequence's times, else the listening viewport hears it. A
      // scene nobody hears plays on silently by its driver.
      let capturing: Option<RenderViewportId> = scene.viewers.iter().copied().find(|viewer| {
        self
          .viewports
          .get(viewer)
          .is_some_and(|viewer| viewer.sequence.is_some())
      });
      let is_audible: bool = capturing.is_some() || listener.is_some_and(|listener| scene.viewers.contains(&listener));
      let (heard, hearing): (RenderViewportId, &WorldViewport) = capturing
        .or(listener.filter(|_| is_audible))
        .and_then(|heard| Some((heard, self.viewports.get(&heard)?)))
        .unwrap_or((driver, driving));
      let sound: SoundUpdateContext<'_> = SoundUpdateContext {
        scene: *id,
        at: hearing.get_played(now),
        is_audible,
        is_held: hearing.camera.get_pause().is_some(),
        is_room_heard: room == Some(*id),
        eye: hearing.eye,
        forward: hearing.look,
        up: Vec3::Y,
        heard,
        jumps: hearing.camera.get_jumps(),
        game_time: hearing.get_game_time(),
        toggles: hearing.toggles.sound,
        ambients: hearing
          .weather
          .get_level()
          .map(|_| hearing.weather.get_player().get_ambients()),
        rain: hearing.get_rain_frame(None),
        thunder: &hearing.thunders,
        hosted: &[],
        sequence: hearing.sequence,
      };
      let frame: RenderSceneFrame = scene.level.advance(
        now,
        driving.get_played(now),
        LevelUpdateContext {
          viewport: driver,
          settings: &self.settings,
          options: &driving.options,
          toggles: &driving.toggles,
          ambient: driving.get_ambient_frame(),
          eye: driving.eye,
          camera: driving.camera.get_frame(),
          is_covered: driving.is_covered,
        },
        &sound,
      );

      frames.insert(*id, frame);
    }

    // A strike is heard in the frame after it or never.
    for world in self.viewports.values_mut() {
      world.thunders.clear();
    }

    frames
  }

  fn restart_scenes(&mut self) {
    // The renderer lost a released scene's data with its GPU, and nothing asks for the scene.
    self.scenes.retain(|_, scene| !scene.is_released());

    for scene in self.scenes.values_mut() {
      let source: Arc<dyn WorldSceneSource> = Arc::clone(scene.level.get_source());

      scene.level = WorldLevel::start(source, &self.workers, scene.get_priority());
      scene.follow_provider();
      scene.follow_driver(&self.viewports);
    }
  }
}
