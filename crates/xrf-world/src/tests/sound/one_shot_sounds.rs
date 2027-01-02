use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use xray_spawn::SpawnId;
use xrf_audio_scene::{AudioBus, AudioSceneEmitter, AudioSceneFrame};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{CameraJumps, RenderSceneId, RenderViewportId};
use xrf_streaming::LoadWorkers;

use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::sound::sink::world_sound_frame::WorldSoundFrame;
use crate::host::sound::sink::world_sound_sink::WorldSoundSink;
use crate::host::sound::world_one_shot_sound::WorldOneShotSound;
use crate::host::sound::world_one_shot_sounds::WorldOneShotSounds;
use crate::host::sound::world_sound_info::WorldSoundInfo;
use crate::host::sound::world_sound_settings::WorldSoundSettings;
use crate::host::world_scene_source::WorldSceneSource;
use crate::level::effects::campfire_frame::CampfireFrame;
use crate::level::effects::level_campfires::LevelCampfires;
use crate::level::effects::object_motion_pose::ObjectMotionPose;
use crate::sound::level::level_sound::LevelSound;
use crate::sound::level::sound_clock::SoundClock;
use crate::sound::level::sound_update_context::SoundUpdateContext;
use crate::sound::schedule::zone_states::ZoneStates;
use crate::sound::weather::rain_frame::RainFrame;
use crate::tests::fixtures::{SilentSink, TestLevelSource};
use crate::tests::test_workers::create_workers;
use crate::world::World;

#[derive(Clone, Default)]
struct KeepingSink {
  sent: Arc<Mutex<Vec<WorldSoundFrame>>>,
}

impl WorldSoundSink for KeepingSink {
  fn send(&mut self, frame: WorldSoundFrame) {
    self.sent.lock().unwrap().push(frame);
  }

  fn take_spent(&mut self) -> Option<Box<AudioSceneFrame>> {
    None
  }
}

struct NoZones(LevelCampfires);

impl ZoneStates for NoZones {
  fn get_campfire(&mut self, id: SpawnId) -> CampfireFrame {
    self.0.get_frame(id)
  }

  fn is_idle_stopped(&self, _: SpawnId) -> bool {
    false
  }

  fn get_pose(&mut self, _: &str) -> Option<ObjectMotionPose> {
    None
  }
}

fn advance(sound: &mut LevelSound, zones: &mut NoZones, opened: Instant, now: Duration) {
  let clock: SoundClock = SoundClock {
    level: now,
    behind: Duration::ZERO,
  };

  advance_at(sound, zones, opened, clock);
}

fn advance_at(sound: &mut LevelSound, zones: &mut NoZones, opened: Instant, clock: SoundClock) {
  sound.advance(clock, None, &context(opened, clock.level), None, zones);
}

fn advance_held(sound: &mut LevelSound, zones: &mut NoZones, opened: Instant, clock: SoundClock) {
  let held: SoundUpdateContext<'_> = SoundUpdateContext {
    is_held: true,
    ..context(opened, clock.level)
  };

  sound.advance(clock, None, &held, None, zones);
}

fn context(opened: Instant, now: Duration) -> SoundUpdateContext<'static> {
  SoundUpdateContext {
    scene: RenderSceneId(1),
    at: opened + now,
    is_audible: true,
    is_held: false,
    is_room_heard: true,
    eye: Vec3::ZERO,
    forward: Vec3::Z,
    up: Vec3::Y,
    heard: RenderViewportId(1),
    jumps: CameraJumps::default(),
    game_time: 12 * 3_600_000,
    toggles: Default::default(),
    ambients: None,
    rain: RainFrame::default(),
    thunder: &[],
    hosted: &[],
    sequence: None,
  }
}

fn step() -> WorldOneShotSound {
  WorldOneShotSound {
    reference: String::from("material\\dirt\\step\\dirt1"),
    kind: WorldSoundKind::Footstep,
    position: [1.0, 2.0, 3.0],
    is_2d: true,
    volume: 0.5,
    frequency: 1.0,
    settings: None,
  }
}

#[test]
fn opens_one_shot_sounds_only_for_a_viewport_showing_a_level_and_takes_them_after_it_is_let_go() {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));

  assert!(world.open_one_shot_sounds(viewport).is_none());

  world.show_level(viewport, Some(Arc::new(TestLevelSource::default())));

  let mut one_shots: WorldOneShotSounds = world.open_one_shot_sounds(viewport).expect("the level's one_shots");

  world.show_level(viewport, None);
  // The level is gone, so the sound has nowhere to play, which is not an error.
  one_shots.play(step());
}

#[test]
fn plays_a_hosts_one_shot_sound_once_from_the_listener_on_the_world_bus() {
  let sink: KeepingSink = KeepingSink::default();
  let sent: Arc<Mutex<Vec<WorldSoundFrame>>> = Arc::clone(&sink.sent);
  let source: Arc<dyn WorldSceneSource> = Arc::new(TestLevelSource {
    sound_sink: Mutex::new(Some(Box::new(sink))),
    ..TestLevelSource::default()
  });
  let workers: LoadWorkers = create_workers();
  let mut sound: LevelSound = LevelSound::start(&source, &workers);

  sound.open_outlet(&source);

  let mut zones: NoZones = NoZones(LevelCampfires::default());
  let opened: Instant = Instant::now();

  let mut one_shots: WorldOneShotSounds = sound.open_one_shot_sounds(&source);

  // The host's own thread holds nothing of the level except its one-shot sounds.
  std::thread::spawn(move || one_shots.play(step()))
    .join()
    .expect("the one-shot sound played");
  advance(&mut sound, &mut zones, opened, Duration::from_millis(100));

  let frames = sent.lock().unwrap();
  let played: Vec<&AudioSceneEmitter> = frames
    .last()
    .expect("a frame")
    .sound
    .emitters
    .iter()
    .filter(|emitter| &*emitter.sound == "material\\dirt\\step\\dirt1")
    .collect();

  assert_eq!(played.len(), 1);
  assert!(played[0].is_2d);
  assert_eq!(played[0].volume, 0.5);
  assert_eq!(played[0].bus, AudioBus::World);
  assert_eq!(played[0].start, Duration::from_millis(100));

  drop(frames);
  advance(&mut sound, &mut zones, opened, Duration::from_millis(200));

  // The next frame carries the sound only while it plays, never as a second start.
  let frames = sent.lock().unwrap();
  let starts: usize = frames
    .last()
    .expect("a frame")
    .sound
    .emitters
    .iter()
    .filter(|emitter| &*emitter.sound == "material\\dirt\\step\\dirt1")
    .count();

  assert_eq!(starts, 1);
}

#[test]
fn stops_the_one_shot_sounds_played_before_a_stop_and_none_played_after_it() {
  let sink: KeepingSink = KeepingSink::default();
  let sent: Arc<Mutex<Vec<WorldSoundFrame>>> = Arc::clone(&sink.sent);
  let source: Arc<dyn WorldSceneSource> = Arc::new(TestLevelSource {
    sound_sink: Mutex::new(Some(Box::new(sink))),
    ..TestLevelSource::default()
  });
  let workers: LoadWorkers = create_workers();
  let mut sound: LevelSound = LevelSound::start(&source, &workers);

  sound.open_outlet(&source);

  let mut zones: NoZones = NoZones(LevelCampfires::default());
  let opened: Instant = Instant::now();
  let mut one_shots: WorldOneShotSounds = sound.open_one_shot_sounds(&source);
  let list_volumes = || -> Vec<f32> {
    let frames = sent.lock().unwrap();

    frames
      .last()
      .expect("a frame")
      .sound
      .emitters
      .iter()
      .map(|emitter| emitter.volume)
      .collect()
  };

  one_shots.play(step());
  advance(&mut sound, &mut zones, opened, Duration::from_millis(100));

  assert_eq!(list_volumes(), [0.5]);

  // One that plays, one not started yet, and one of after the stop.
  one_shots.play(step());
  one_shots.stop_all();
  one_shots.play(WorldOneShotSound { volume: 0.25, ..step() });
  advance(&mut sound, &mut zones, opened, Duration::from_millis(200));

  assert_eq!(list_volumes(), [0.25]);
}

#[test]
fn plays_a_one_shot_sound_by_the_hosts_settings_and_the_next_by_the_recordings_own() {
  let sink: KeepingSink = KeepingSink::default();
  let sent: Arc<Mutex<Vec<WorldSoundFrame>>> = Arc::clone(&sink.sent);
  let source: Arc<dyn WorldSceneSource> = Arc::new(TestLevelSource {
    sound_sink: Mutex::new(Some(Box::new(sink))),
    ..TestLevelSource::default()
  });
  let workers: LoadWorkers = create_workers();
  let mut sound: LevelSound = LevelSound::start(&source, &workers);

  sound.open_outlet(&source);

  let mut zones: NoZones = NoZones(LevelCampfires::default());
  let mut one_shots: WorldOneShotSounds = sound.open_one_shot_sounds(&source);

  one_shots.play(WorldOneShotSound {
    frequency: 1.25,
    settings: Some(WorldSoundSettings {
      min_distance: 14.0,
      max_distance: 200.0,
      base_volume: 0.8,
      is_occluded: false,
    }),
    ..step()
  });
  one_shots.play(step());
  advance(&mut sound, &mut zones, Instant::now(), Duration::from_millis(100));

  let frames = sent.lock().unwrap();
  let emitters: Vec<&AudioSceneEmitter> = frames
    .last()
    .expect("a frame")
    .sound
    .emitters
    .iter()
    .filter(|emitter| &*emitter.sound == "material\\dirt\\step\\dirt1")
    .collect();
  let played: Vec<[f32; 4]> = emitters
    .iter()
    .map(|emitter| {
      [
        emitter.frequency,
        emitter.min_distance,
        emitter.max_distance,
        emitter.base_volume,
      ]
    })
    .collect();
  let own: WorldSoundInfo = source
    .read_sound("material\\dirt\\step\\dirt1")
    .info
    .expect("the sound reads");

  assert_eq!(
    played,
    [
      [1.25, 14.0, 200.0, 0.8],
      [1.0, own.min_distance, own.max_distance, own.base_volume],
    ]
  );
  assert!(!emitters[0].is_occluded && emitters[1].is_occluded);
}

#[test]
fn holds_a_sound_silent_where_it_stands_while_the_host_holds_it_and_plays_on_from_there() {
  let sink: KeepingSink = KeepingSink::default();
  let sent: Arc<Mutex<Vec<WorldSoundFrame>>> = Arc::clone(&sink.sent);
  let source: Arc<dyn WorldSceneSource> = Arc::new(TestLevelSource {
    sound_sink: Mutex::new(Some(Box::new(sink))),
    ..TestLevelSource::default()
  });
  let workers: LoadWorkers = create_workers();
  let mut sound: LevelSound = LevelSound::start(&source, &workers);

  sound.open_outlet(&source);

  let mut zones: NoZones = NoZones(LevelCampfires::default());
  let opened: Instant = Instant::now();
  let mut one_shots: WorldOneShotSounds = sound.open_one_shot_sounds(&source);
  let last = |sent: &Arc<Mutex<Vec<WorldSoundFrame>>>| {
    let frames = sent.lock().unwrap();
    let frame: &AudioSceneFrame = &frames.last().expect("a frame").sound;
    let start: Option<Duration> = frame
      .emitters
      .iter()
      .find(|emitter| &*emitter.sound == "material\\dirt\\step\\dirt1")
      .map(|emitter| emitter.start);

    (frame.time, frame.is_audible, start)
  };

  one_shots.play(step());
  advance(&mut sound, &mut zones, opened, Duration::from_millis(100));

  assert_eq!(
    last(&sent),
    (Duration::from_millis(100), true, Some(Duration::from_millis(100)))
  );

  // Held at 100 ms of the level's clock while the frames run to 300 ms, the sound is silent and its start moves with
  // the pause.
  for frames in [200, 300] {
    advance_held(
      &mut sound,
      &mut zones,
      opened,
      SoundClock {
        level: Duration::from_millis(100),
        behind: Duration::from_millis(frames - 100),
      },
    );
  }

  assert_eq!(
    last(&sent),
    (Duration::from_millis(300), false, Some(Duration::from_millis(300)))
  );

  // After the pause the level's clock continues 200 ms behind the frames'.
  advance_at(
    &mut sound,
    &mut zones,
    opened,
    SoundClock {
      level: Duration::from_millis(200),
      behind: Duration::from_millis(200),
    },
  );

  assert_eq!(
    last(&sent),
    (Duration::from_millis(400), true, Some(Duration::from_millis(300)))
  );
}
