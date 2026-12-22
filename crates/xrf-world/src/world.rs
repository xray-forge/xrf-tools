use std::sync::Arc;
use std::time::Instant;

use xrf_collections::HashMap;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{
  LevelParts, RenderSceneFeedback, RenderSceneFrame, RenderSceneId, RenderViewFrame, RenderViewInput, RenderViewportId,
  RenderWorld,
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
use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::sound::world_one_shot_sounds::WorldOneShotSounds;
use crate::host::world_event_sink::WorldEventSink;
use crate::host::world_level_source::WorldLevelSource;
use crate::host::world_view_provider::WorldViewProvider;
use crate::level::level_update_context::LevelUpdateContext;
use crate::level::world_level::WorldLevel;
use crate::sound::level::listener_room::ListenerRoom;
use crate::sound::level::listener_room_candidate::ListenerRoomCandidate;
use crate::sound::level::sound_update_context::SoundUpdateContext;
use crate::weather::viewport_weather::ViewportWeather;
use crate::world_scene::WorldScene;
use crate::world_viewport::WorldViewport;

/// What moves and plays in the levels the viewports show: each viewport's camera and its level's weather as it plays
/// there, and each level's scene, streamed, posed and played once for every viewport showing it, driven by the first,
/// or kept resident and streaming with none. The host steers it; the render thread runs it before each frame and draws
/// what it answers.
pub struct World {
  viewports: HashMap<RenderViewportId, WorldViewport>,
  scenes: HashMap<RenderSceneId, WorldScene>,
  /// The id the next scene takes; none is named again.
  next_scene: u32,
  /// The pool its levels and weather are read on.
  workers: LoadWorkers,
  settings: WorldSettings,
  /// The listener candidates in the order `get_listener` tries them: pinned, named by the host, last shown a level.
  pinned: Option<RenderViewportId>,
  listener: Option<RenderViewportId>,
  last_shown: Option<RenderViewportId>,
}

impl World {
  /// A resident level's priority before its host sets one ([`Self::set_level_priority`]): behind every level a viewport
  /// shows.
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

  /// Plays every level by `settings` from the next frame on, held to their bounds.
  pub fn set_settings(&mut self, mut settings: WorldSettings) {
    settings.hold_to_bounds();
    self.settings = settings;
  }

  /// Hears the scene `viewport` shows from its camera from the next frame on; every other scene plays on silent. A
  /// pinned viewport is heard over it until let go.
  pub fn set_listener(&mut self, viewport: RenderViewportId) {
    self.listener = Some(viewport);
  }

  /// Hears `viewport` from the next frame on whatever the host names, as a recording needs; none unpins it.
  pub fn pin_listener(&mut self, viewport: Option<RenderViewportId>) {
    self.pinned = viewport;
  }

  /// The sound report of the scene a viewport shows, none for a viewport showing no level.
  pub fn report_sound(&mut self, viewport: RenderViewportId) -> Option<WorldSceneSound> {
    let id: RenderSceneId = self.viewports.get(&viewport)?.scene?;
    let scene: &mut WorldScene = self.scenes.get_mut(&id)?;

    Some(WorldSceneSound {
      scene: id,
      report: scene.level.report_sound(),
    })
  }

  /// Whether the scene a viewport shows plays sound, so a sequence of it has sound to take: false for no level, a level
  /// whose host opened no sound outlet, or one no viewport has drawn a frame of yet.
  pub fn has_sound(&self, viewport: RenderViewportId) -> bool {
    self
      .viewports
      .get(&viewport)
      .and_then(|world| world.scene)
      .and_then(|id| self.scenes.get(&id))
      .is_some_and(|scene| scene.level.has_sound())
  }

  /// Does what a viewer asks of the music of the scene a viewport shows, answering whether it could; it cannot for no
  /// level, or before the sounds are read.
  pub fn command_music(&mut self, viewport: RenderViewportId, command: &WorldMusicCommand) -> bool {
    let scene: Option<RenderSceneId> = self.viewports.get(&viewport).and_then(|world| world.scene);

    scene
      .and_then(|id| self.scenes.get_mut(&id))
      .is_some_and(|scene| scene.level.command_music(command))
  }

  /// The viewport heard: the pinned one, else the one the host named, else the last shown a level, if attached.
  pub(crate) fn get_listener(&self) -> Option<RenderViewportId> {
    let is_attached = |viewport: &RenderViewportId| self.viewports.contains_key(viewport);

    self
      .pinned
      .filter(is_attached)
      .or(self.listener.filter(is_attached))
      .or(self.last_shown.filter(is_attached))
  }

  /// Starts a viewport's world, publishing its camera and weather on `sink`: the one door a viewport's world opens by,
  /// so a command or a frame naming a viewport detached since starts nothing.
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

  /// Sets what of a viewport's world plays from its next frame on.
  pub fn set_toggles(&mut self, viewport: RenderViewportId, toggles: WorldToggles) {
    if let Some(world) = self.viewports.get_mut(&viewport) {
      world.toggles = toggles;
    }
  }

  /// Says from its next frame whether a viewport's host covers its picture, as a loading view does, so the level it
  /// drives streams in at a load's pace whether or not it opens.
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

  /// Hands a viewport's camera, and its weather clock when the host runs the day, to the host's provider, read each
  /// frame from the next. [`Self::set_camera`] takes it back. Host-only channel, not part of the page contract.
  pub fn set_view_provider(&mut self, viewport: RenderViewportId, provider: Arc<dyn WorldViewProvider>) {
    if let Some(world) = self.viewports.get_mut(&viewport) {
      world.camera.set_provider(provider);
    }
  }

  /// Lets go of the host's view provider of a viewport, its own default camera drawing from the next frame, so nothing
  /// of the host's stays held. Host-only channel, not part of the page contract.
  pub fn release_view_provider(&mut self, viewport: RenderViewportId) {
    if let Some(world) = self.viewports.get_mut(&viewport) {
      world.camera.release_provider();
    }
  }

  /// Places the objects of a viewport's scene from the host's provider from the next frame, replacing the level's spawn
  /// for every viewport showing it; over a provider before it, the objects it lists again keep their models. Only a
  /// shown scene reads it. The scene keeps the provider across reopens and renderer restarts; viewports without a level
  /// are ignored. Host-only channel, not part of the page contract.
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

  /// Shows a level in a viewport, or none, and plays its weather there: the scene of the same level another viewport
  /// shows or the host keeps resident where its source shares one, else a scene of its own streaming in from the next
  /// frame. A viewport already showing the scene its source shares keeps it as it is drawn, its weather playing on.
  /// Answers the scene, which its load reports name.
  pub fn show_level(
    &mut self,
    viewport: RenderViewportId,
    source: Option<Arc<dyn WorldLevelSource>>,
  ) -> Option<RenderSceneId> {
    // A viewport detached since shows nothing, rather than starting a scene nothing would let go.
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

  /// Keeps a level loaded whether or not a viewport shows it: the scene sources share by its key, or one of its own
  /// streaming in from the next frame, its objects from `objects` (none placing the level's spawn) where it is new.
  /// While no viewport shows it, its parts stream in and nothing in it plays, so a viewport `show_level` gives it shows
  /// it loaded. Answers the scene.
  pub fn load_level(
    &mut self,
    source: Arc<dyn WorldLevelSource>,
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

  /// Runs the loads of a level `load_level` kept at `priority` while no viewport shows it, from the next frame on; a
  /// level shown streams at the highest. A kept level starts low, behind every level shown.
  pub fn set_level_priority(&mut self, scene: RenderSceneId, priority: StreamingPriority) {
    if let Some(kept) = self.scenes.get_mut(&scene) {
      kept.resident_priority = priority;
      kept.follow_priority();
    }
  }

  /// Reads `models` into a kept level's scene from the next frame, ahead of the objects that will stand as them, an
  /// animated one's skeleton too, so they stand drawn, traced and posed once shown (Unreal's preloading of a level's
  /// assets); the scene keeps them like any it read, and a shown scene lets those no object takes go after a while.
  /// Unknown scenes are ignored.
  pub fn preload_models(&mut self, scene: RenderSceneId, models: &[WorldObjectModel]) {
    if let Some(kept) = self.scenes.get_mut(&scene) {
      kept.preload_models(models);
    }
  }

  /// Lets go of a level `load_level` kept: once no viewport shows it, its scene goes where it was never ready or has no
  /// key to be asked for by, else it is released, kept at the lowest priority until the renderer evicts it, unless a
  /// source asks for its level again.
  pub fn unload_level(&mut self, scene: RenderSceneId) {
    if let Some(kept) = self.scenes.get_mut(&scene) {
      kept.is_resident = false;
      kept.follow_priority();
    }

    self.release_scene(scene);
  }

  /// Moves the scene sources share by `key` onto `source`, a next source of the same level, keeping its id and its
  /// viewers: what `reload` names is read again from it and replaces what was drawn once read, and everything else
  /// stays as it is drawn. Answers the scene, none where no scene has the key.
  pub fn reload_scene(
    &mut self,
    key: &str,
    source: Arc<dyn WorldLevelSource>,
    reload: LevelParts,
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

  /// Streams the scene sources share by `key` afresh from `source`, a level read again whole, as a scene of its own:
  /// every viewport showing the one before shows it, its weather read again, and the one before goes. Answers the new
  /// scene, none where no scene has the key; a released scene only goes, as nothing asks for it.
  pub fn reopen_scene(&mut self, key: &str, source: Arc<dyn WorldLevelSource>) -> Option<RenderSceneId> {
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

  /// Stands a viewport's skinned objects as asked from the next frame on; a scene it shares stands them as its driver
  /// asks, as every other choice of a viewport reaches a shared scene.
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

  /// How much each shader table entry draws across the sectors a viewport's level streamed in.
  pub fn measure_surfaces(&self, viewport: RenderViewportId) -> Vec<WorldSurfaceGeometry> {
    self
      .get_scene(viewport)
      .map(|scene| scene.level.measure_surfaces())
      .unwrap_or_default()
  }

  /// What a viewport's level could not draw the way it asked, so far.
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

  /// Plays a weather ambient effect near the camera of the viewport driving a viewport's scene on its next frame,
  /// ending the one playing; none plays indoors.
  pub fn play_ambient_effect(&mut self, viewport: RenderViewportId) {
    let scene: Option<RenderSceneId> = self.viewports.get(&viewport).and_then(|world| world.scene);

    if let Some(scene) = scene.and_then(|id| self.scenes.get_mut(&id)) {
      scene.level.play_ambient_now();
    }
  }

  /// Opens host one-shot sounds for the level a viewport shows; `None` without a level. Open once per level and play
  /// from the host's thread.
  pub fn open_one_shot_sounds(&self, viewport: RenderViewportId) -> Option<WorldOneShotSounds> {
    self.get_scene(viewport).map(|scene| scene.level.open_one_shot_sounds())
  }

  /// The scene a viewport shows.
  fn get_scene(&self, viewport: RenderViewportId) -> Option<&WorldScene> {
    self.scenes.get(&self.viewports.get(&viewport)?.scene?)
  }

  /// The scene sources share by `key`.
  fn find_scene(&self, key: &str) -> Option<RenderSceneId> {
    self
      .scenes
      .iter()
      .find(|(_, scene)| scene.key.as_deref() == Some(key))
      .map(|(id, _)| *id)
  }

  /// The scene sources share by `key` where the viewport shows it already.
  fn find_shown_scene(&self, viewport: RenderViewportId, key: &str) -> Option<RenderSceneId> {
    let id: RenderSceneId = self.viewports.get(&viewport)?.scene?;

    (self.scenes.get(&id)?.key.as_deref() == Some(key)).then_some(id)
  }

  /// The scene sources share by `key`, else one of its own for `source`, streaming in from the next frame, its loads at
  /// `priority` from the first.
  fn find_or_open_scene(
    &mut self,
    source: Arc<dyn WorldLevelSource>,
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

  /// The id the next scene takes, which no scene took before.
  fn take_scene_id(&mut self) -> RenderSceneId {
    let id: RenderSceneId = RenderSceneId(self.next_scene);

    self.next_scene += 1;

    id
  }

  /// Takes a viewport out of the scene it shows, released once no viewport shows it unless the host keeps it resident
  /// (`release_scene`); the next shows on drive it, standing its skinned objects as that viewport asks.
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

  /// Drops scene `id` where it was let go and nothing would come of keeping it: one never ready, whose loads would run
  /// on for nothing, or one of no key, which no source can ask for again. Any other stays released.
  fn release_scene(&mut self, id: RenderSceneId) {
    if self
      .scenes
      .get(&id)
      .is_some_and(|scene| scene.is_released() && (scene.key.is_none() || !scene.level.has_been_ready()))
    {
      self.scenes.remove(&id);
    }
  }

  /// An attached viewport's world, which `show_level` has checked it is.
  fn get_viewport(&mut self, viewport: RenderViewportId) -> &mut WorldViewport {
    self.viewports.get_mut(&viewport).expect("the viewport is attached")
  }
}

impl RenderWorld for World {
  fn get_asked_scene(&self, viewport: RenderViewportId) -> Option<RenderSceneId> {
    self.viewports.get(&viewport)?.scene
  }

  fn advance_view(&mut self, viewport: RenderViewportId, input: RenderViewInput<'_>) -> RenderViewFrame {
    let scene: Option<&mut WorldScene> = self
      .viewports
      .get(&viewport)
      .and_then(|world| world.scene)
      .and_then(|id| self.scenes.get_mut(&id));
    let (ambient, level) = match scene {
      Some(scene) => (scene.level.report_ambient(), scene.level.get_weather()),
      None => (None, None),
    };

    // A frame drawn before the world's attach, or after its detach, rests: it starts no world.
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

    // A resident scene no viewport shows streams by the toggles every viewport starts with, none of its own asking
    // more.
    let resident: WorldToggles = WorldToggles::default();

    // A released scene the renderer let go is dropped, unless a source asked for its level again since.
    self
      .scenes
      .retain(|id, scene| !(scene.is_released() && feedback.get(id).is_some_and(|feedback| feedback.is_evicted)));

    for (id, scene) in &mut self.scenes {
      // The scene told it once, so it is taken even in a frame no viewport drives the scene.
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
      // A viewport drawing a sequence of the scene hears it, at the sequence's times; else the listening viewport hears
      // the scene it shows; a scene it does not show plays on, silent, by its driver.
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

    // A strike is heard by the frame after it, or by none.
    for world in self.viewports.values_mut() {
      world.thunders.clear();
    }

    frames
  }

  fn restart_scenes(&mut self) {
    // What the renderer held of a released scene went with its GPU, and nothing asks for it.
    self.scenes.retain(|_, scene| !scene.is_released());

    for scene in self.scenes.values_mut() {
      let source: Arc<dyn WorldLevelSource> = Arc::clone(scene.level.get_source());

      scene.level = WorldLevel::start(source, &self.workers, scene.get_priority());
      scene.follow_provider();
      scene.follow_driver(&self.viewports);
    }
  }
}
