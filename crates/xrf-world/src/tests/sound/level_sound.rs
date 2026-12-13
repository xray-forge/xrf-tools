use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use xrf_audio_scene::{AudioBus, AudioSceneFrame};
use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{
  CameraJump, CameraJumps, RenderMotionPose, RenderSceneFeedback, RenderSceneFrame, RenderSceneId, RenderSky,
  RenderSkyTextures, RenderViewInput, RenderViewOptions, RenderViewSequenceCapture, RenderViewportId, RenderWorkers,
  RenderWorld, WeatherTextureKind,
};

use crate::host::sound::level::world_level_sounds::WorldLevelSounds;
use crate::host::sound::level::world_music_track::WorldMusicTrack;
use crate::host::sound::level::world_static_sound::WorldStaticSound;
use crate::host::sound::sink::world_sound_frame::WorldSoundFrame;
use crate::host::sound::sink::world_sound_sink::WorldSoundSink;
use crate::host::world_host_pause::WorldHostPause;
use crate::host::world_host_view::WorldHostView;
use crate::host::world_level_source::WorldLevelSource;
use crate::host::world_level_weather::WorldLevelWeather;
use crate::host::world_view_provider::WorldViewProvider;
use crate::level::effects::campfire_frame::CampfireFrame;
use crate::level::effects::level_campfires::LevelCampfires;
use crate::sound::level::level_sound::LevelSound;
use crate::sound::level::sound_clock::SoundClock;
use crate::sound::level::sound_update_context::SoundUpdateContext;
use crate::sound::schedule::zone_states::ZoneStates;
use crate::sound::weather::rain_frame::RainFrame;
use crate::sound::weather::thunder_sound::ThunderSound;
use crate::tests::fixtures::{HeldViewProvider, SilentSink, TestLevelSource};
use crate::tests::sound::found;
use crate::tests::test_workers::create_workers;
use crate::world::World;

#[derive(Clone, Default)]
struct KeepingSink {
  sent: Arc<Mutex<Vec<WorldSoundFrame>>>,
  #[expect(clippy::vec_box, reason = "keeps the frames boxed as the sink hands them over")]
  spent: Vec<Box<AudioSceneFrame>>,
}

impl WorldSoundSink for KeepingSink {
  fn send(&mut self, frame: WorldSoundFrame) {
    self.sent.lock().unwrap().push(frame.clone());
    self.spent.push(frame.sound);
  }

  fn take_spent(&mut self) -> Option<Box<AudioSceneFrame>> {
    self.spent.pop()
  }
}

struct NoZones(LevelCampfires);

impl ZoneStates for NoZones {
  fn get_campfire(&mut self, id: u16) -> CampfireFrame {
    self.0.get_frame(id)
  }

  fn is_idle_stopped(&self, _: u16) -> bool {
    false
  }

  fn get_pose(&mut self, _: &str) -> Option<RenderMotionPose> {
    None
  }
}

// A frame's emitters without their ids, which every play takes anew.
#[derive(Debug, PartialEq)]
struct Played {
  time: Duration,
  emitters: Vec<(String, AudioBus, Duration, Duration, Option<Duration>, bool)>,
}

impl From<&WorldSoundFrame> for Played {
  fn from(frame: &WorldSoundFrame) -> Self {
    let mut emitters: Vec<_> = frame
      .sound
      .emitters
      .iter()
      .map(|emitter| {
        (
          emitter.sound.to_string(),
          emitter.bus,
          emitter.start,
          emitter.offset,
          emitter.stop,
          emitter.is_looped,
        )
      })
      .collect();

    emitters.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));

    Self {
      time: frame.sound.time,
      emitters,
    }
  }
}

// Every sound here draws its times at random, so equal sequences prove the draws restart.
fn sounds() -> WorldLevelSounds {
  let windowed = |reference: &str| WorldStaticSound {
    sound: found(reference, 1),
    object: None,
    position: [3.0, 0.0, 4.0],
    volume: 1.0,
    frequency: 1.0,
    active: [0, 0],
    play: [500, 1500],
    pause: [700, 2300],
  };
  let track = |name: &str| WorldMusicTrack {
    name: name.to_owned(),
    stereo: found(name, 3),
    halves: None,
    hours: [0, 0],
    volume: 0.8,
    pause: [1000, 4000],
  };

  WorldLevelSounds {
    engine: XrayEngine::Vanilla,
    statics: vec![
      WorldStaticSound {
        pause: [0, 0],
        ..windowed("ambient\\wind")
      },
      windowed("ambient\\drip"),
      windowed("ambient\\creak"),
    ],
    music: ["music\\a", "music\\b", "music\\c"].map(track).to_vec(),
    zones: Vec::new(),
  }
}

struct Heard {
  sound: LevelSound,
  sent: Arc<Mutex<Vec<WorldSoundFrame>>>,
  opened: Instant,
  eye: Vec3,
  forward: Vec3,
  heard: RenderViewportId,
  jumps: CameraJumps,
  zones: NoZones,
  // Kept alive while the sounds are read on them.
  workers: RenderWorkers,
}

impl Heard {
  fn new() -> Self {
    let sink: KeepingSink = KeepingSink::default();
    let sent: Arc<Mutex<Vec<WorldSoundFrame>>> = Arc::clone(&sink.sent);
    let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource {
      sounds: sounds(),
      sound_sink: Mutex::new(Some(Box::new(sink))),
      ..TestLevelSource::default()
    });
    let workers: RenderWorkers = create_workers();

    Self {
      sound: LevelSound::start(&source, &workers),
      sent,
      opened: Instant::now(),
      eye: Vec3::ZERO,
      forward: Vec3::Z,
      heard: RenderViewportId(1),
      jumps: CameraJumps::default(),
      zones: NoZones(LevelCampfires::default()),
      workers,
    }
  }

  fn play_until(&mut self, from: f64, is_heard: impl Fn(&WorldSoundFrame) -> bool) -> f64 {
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    let mut at: f64 = from;

    while self.sent.lock().unwrap().last().is_none_or(|frame| !is_heard(frame)) {
      assert!(Instant::now() < deadline, "the level's sounds were never read");
      self.play(at, 0.1);
      at += 0.1;
    }

    at
  }

  fn advance(&mut self, now: Duration, sequence: Option<RenderViewSequenceCapture>) {
    let context: SoundUpdateContext<'_> = SoundUpdateContext {
      scene: RenderSceneId(1),
      at: self.opened + now,
      is_audible: true,
      is_held: false,
      is_room_heard: true,
      eye: self.eye,
      forward: self.forward,
      up: Vec3::Y,
      heard: self.heard,
      jumps: self.jumps,
      game_time: 12 * 3_600_000,
      toggles: Default::default(),
      ambients: None,
      rain: RainFrame::default(),
      thunder: &[],
      sequence,
    };

    self.sound.advance(
      SoundClock {
        level: now,
        behind: Duration::ZERO,
      },
      None,
      &context,
      None,
      &mut self.zones,
    );
  }

  fn play(&mut self, from: f64, seconds: f64) {
    for frame in 0..(seconds * 60.0) as u32 {
      self.advance(Duration::from_secs_f64(from + f64::from(frame) / 60.0), None);
    }
  }

  fn sequence(&mut self) -> Vec<Played> {
    let before: usize = self.sent.lock().unwrap().len();

    for frame in 0..120u32 {
      let sequence: RenderViewSequenceCapture = if frame == 0 {
        RenderViewSequenceCapture::Starting
      } else {
        RenderViewSequenceCapture::Drawing
      };

      self.advance(
        Duration::from_secs_f64(600.0 + f64::from(frame) / 120.0),
        Some(sequence),
      );
    }

    let sent = self.sent.lock().unwrap();

    assert!(sent[before..].iter().all(|frame| frame.is_sequence));

    sent[before..].iter().map(Played::from).collect()
  }
}

// Shown two seconds before its first frame and ready two seconds into its frames, the sound starts two seconds into
// the scene's clock, not four.
#[test]
fn starts_the_level_sound_once_its_scene_stands_ready_on_the_scenes_clock() {
  let sink: KeepingSink = KeepingSink::default();
  let sent: Arc<Mutex<Vec<WorldSoundFrame>>> = Arc::clone(&sink.sent);
  let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource {
    sounds: sounds(),
    sound_sink: Mutex::new(Some(Box::new(sink))),
    ..TestLevelSource::default()
  });
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));
  world.set_listener(viewport);

  let scene: RenderSceneId = world.show_level(viewport, Some(source)).expect("the level is shown");
  let first: Instant = Instant::now() + Duration::from_secs(2);
  let play = |world: &mut World, frame: u32, has_stood_ready: bool| -> Instant {
    let feedback: RenderSceneFeedback = RenderSceneFeedback {
      has_stood_ready,
      ..RenderSceneFeedback::default()
    };
    let frames: HashMap<RenderSceneId, RenderSceneFrame> = world.advance_scenes(
      first + Duration::from_secs_f64(f64::from(frame) / 60.0),
      HashMap::from([(scene, feedback)]),
    );

    frames[&scene].opened
  };

  for frame in 0..120 {
    assert_eq!(play(&mut world, frame, false), first);
  }

  assert!(
    sent.lock().unwrap().is_empty(),
    "the level is heard before it stands ready"
  );

  let deadline: Instant = Instant::now() + Duration::from_secs(5);
  let mut frame: u32 = 120;

  // Its sounds are read on a worker meanwhile, maybe not yet by the frame it stands ready.
  while sent.lock().unwrap().iter().all(|frame| frame.sound.emitters.is_empty()) {
    assert!(Instant::now() < deadline, "the level's sounds were never read");
    assert_eq!(play(&mut world, frame, true), first);
    frame += 1;
  }

  let sent = sent.lock().unwrap();

  assert_eq!(sent[0].sound.time, Duration::from_secs(2));
  assert!(
    sent
      .iter()
      .flat_map(|frame| &frame.sound.emitters)
      .all(|emitter| emitter.start >= Duration::from_secs(2))
  );
}

/// Skies asked for by a viewport whose frames no GPU draws.
struct NoSkies;

impl RenderSkyTextures for NoSkies {
  fn request_sky(&mut self, _: &RenderSky) -> bool {
    true
  }

  fn prefetch(&mut self, _: &str, _: WeatherTextureKind) {}
}

// A host pausing for two seconds over a level whose sound plays: the audio is told at once that nothing is heard, its
// clock running on with the frames, and once the pause ends every sound goes on from where it stood, two seconds
// later on the audio's clock.
#[test]
fn silences_the_level_sound_while_its_host_pauses_and_goes_on_from_where_it_held() {
  let sink: KeepingSink = KeepingSink::default();
  let sent: Arc<Mutex<Vec<WorldSoundFrame>>> = Arc::clone(&sink.sent);
  let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource {
    sounds: sounds(),
    sound_sink: Mutex::new(Some(Box::new(sink))),
    ..TestLevelSource::default()
  });
  let host: Arc<HeldViewProvider> = Arc::new(HeldViewProvider::default());
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));
  world.set_listener(viewport);

  let scene: RenderSceneId = world.show_level(viewport, Some(source)).expect("the level is shown");

  world.set_view_provider(viewport, Arc::clone(&host) as Arc<dyn WorldViewProvider>);

  let start: Instant = Instant::now();
  let options: RenderViewOptions = RenderViewOptions::default();
  let mut frame: u32 = 0;
  let mut play = |world: &mut World, seconds: u32| {
    for _ in 0..seconds * 60 {
      let now: Instant = start + Duration::from_secs(1) * frame / 60;

      world.advance_view(
        viewport,
        RenderViewInput {
          now,
          delta: Duration::from_secs(1) / 60,
          height: 600.0,
          options: &options,
          skies: &mut NoSkies,
          sequence: None,
        },
      );
      world.advance_scenes(
        now,
        HashMap::from([(
          scene,
          RenderSceneFeedback {
            has_stood_ready: true,
            ..RenderSceneFeedback::default()
          },
        )]),
      );
      frame += 1;
    }
  };
  let deadline: Instant = Instant::now() + Duration::from_secs(5);

  // Its sounds are read on a worker first, then the wind, which never pauses, plays from then on.
  while sent.lock().unwrap().iter().all(|frame| frame.sound.emitters.is_empty()) {
    assert!(Instant::now() < deadline, "the level's sounds were never read");
    play(&mut world, 1);
  }

  play(&mut world, 1);

  let wind = |frame: &WorldSoundFrame| -> (u64, Duration) {
    let emitter = frame
      .sound
      .emitters
      .iter()
      .find(|emitter| &*emitter.sound == "ambient\\wind")
      .expect("the wind plays");

    (emitter.id, emitter.start)
  };
  let before: WorldSoundFrame = sent.lock().unwrap().last().cloned().expect("a frame was sent");

  assert!(before.sound.is_audible);

  let held_from: usize = sent.lock().unwrap().len();

  host.set(WorldHostView {
    pause: Some(WorldHostPause {
      at: Duration::from_secs(60),
    }),
    ..WorldHostView::default()
  });
  play(&mut world, 2);

  let held: Vec<WorldSoundFrame> = sent.lock().unwrap()[held_from..].to_vec();

  assert!(held.len() >= 100, "{} frames sent while held", held.len());
  assert!(held.iter().all(|frame| !frame.sound.is_audible), "heard while held");

  let last_held: &WorldSoundFrame = held.last().expect("frames were sent while held");

  assert!(
    last_held.sound.time >= before.sound.time + Duration::from_millis(1950),
    "the audio's clock stood still at {:?} from {:?}",
    last_held.sound.time,
    before.sound.time
  );
  assert_eq!(wind(last_held).0, wind(&before).0, "the same wind holds");

  host.set(WorldHostView::default());
  play(&mut world, 1);

  let after: WorldSoundFrame = sent.lock().unwrap().last().cloned().expect("a frame was sent");

  assert!(after.sound.is_audible);
  assert_eq!(wind(&after).0, wind(&before).0, "the same wind plays on");
  // The wind started where it did, two seconds of pause later on the audio's clock, so it plays on from where it held.
  assert_eq!(wind(&after).1, wind(&before).1 + Duration::from_secs(2));
}

#[test]
fn sends_the_same_frames_for_two_sequences_from_one_time() {
  let mut heard: Heard = Heard::new();
  let deadline: Instant = Instant::now() + Duration::from_secs(5);

  // The level's sounds are read on a worker first.
  while heard
    .sent
    .lock()
    .unwrap()
    .last()
    .is_none_or(|frame| frame.sound.emitters.is_empty())
  {
    assert!(Instant::now() < deadline, "the level's sounds were never read");
    heard.play(0.0, 0.1);
  }

  heard.play(0.1, 20.0);

  let first: Vec<Played> = heard.sequence();

  // Live again, the schedules start afresh from the live time.
  heard.play(20.1, 1.0 / 60.0);

  let after: WorldSoundFrame = heard.sent.lock().unwrap().last().cloned().expect("a frame was sent");

  assert!(!after.is_sequence);
  assert!(
    after
      .sound
      .emitters
      .iter()
      .any(|emitter| emitter.start == Duration::from_secs_f64(20.1))
  );

  heard.play(20.2, 33.0);

  let second: Vec<Played> = heard.sequence();

  assert!(first.len() >= 60, "{} frames", first.len());
  assert!(first.iter().any(|played| played.emitters.len() >= 3), "{first:?}");
  assert_eq!(first, second);
}

/// The listener moves at the camera's speed, and across a jump of the camera at none, a snap's or a cut's, or a change
/// of the viewport heard, so no sound is pitched by it.
#[test]
fn crosses_each_jump_of_the_camera_at_no_speed() {
  let mut heard: Heard = Heard::new();
  let speed = |heard: &mut Heard, at: f64, eye: Vec3, jump: Option<CameraJump>| -> f32 {
    heard.eye = eye;

    if let Some(jump) = jump {
      heard.jumps.count(jump);
    }

    heard.advance(Duration::from_secs_f64(at), None);

    let sent: WorldSoundFrame = heard.sent.lock().unwrap().last().cloned().expect("a frame was sent");

    Vec3::from(sent.sound.listener.velocity).length()
  };

  speed(&mut heard, 1.0, Vec3::ZERO, None);
  assert!((speed(&mut heard, 1.1, Vec3::X, None) - 10.0).abs() < 1e-3, "a walk");
  assert_eq!(
    speed(&mut heard, 1.2, Vec3::new(5.0, 0.0, 0.0), Some(CameraJump::Snap)),
    0.0
  );
  assert_eq!(
    speed(&mut heard, 1.3, Vec3::new(500.0, 0.0, 0.0), Some(CameraJump::Cut)),
    0.0
  );
  assert!(
    (speed(&mut heard, 1.4, Vec3::new(501.0, 0.0, 0.0), None) - 10.0).abs() < 1e-3,
    "on from there"
  );

  // Another viewport heard, its camera's counts alike, is a jump of the listener all the same.
  heard.heard = RenderViewportId(2);
  assert_eq!(speed(&mut heard, 1.5, Vec3::new(900.0, 0.0, 0.0), None), 0.0);
  assert!((speed(&mut heard, 1.6, Vec3::new(901.0, 0.0, 0.0), None) - 10.0).abs() < 1e-3);
}

#[test]
fn hears_from_the_cameras_own_up_as_it_pitches() {
  let mut heard: Heard = Heard::new();
  let listened = |heard: &mut Heard, at: f64| -> (Vec3, Vec3) {
    heard.advance(Duration::from_secs_f64(at), None);

    let sent: WorldSoundFrame = heard.sent.lock().unwrap().last().cloned().expect("a frame was sent");

    (
      Vec3::from(sent.sound.listener.forward),
      Vec3::from(sent.sound.listener.up),
    )
  };

  heard.forward = Vec3::new(0.0, -1.0, 1.0);

  let (forward, up) = listened(&mut heard, 1.0);

  assert!(forward.dot(up).abs() < 1e-5, "{forward} {up}");
  assert!((up.length() - 1.0).abs() < 1e-5 && up.y > 0.0 && up.z > 0.0, "{up}");
  assert!((up.cross(forward).length() - 1.0).abs() < 1e-5);

  heard.forward = Vec3::NEG_Y;

  let (forward, down) = listened(&mut heard, 1.1);

  assert!(forward.dot(down).abs() < 1e-5, "{forward} {down}");
  assert!((down - Vec3::Z).length() < 1e-5, "{down}");
}

// Struck 600 m away 0.1 s before the frame at 5 s, it starts at 5 - 0.1 + 600 / 300 = 6.9 s.
#[test]
fn hears_a_strike_on_the_levels_clock_as_far_after_as_it_struck() {
  let mut heard: Heard = Heard::new();
  let weather: WorldLevelWeather = WorldLevelWeather {
    thunder_sounds: HashMap::from([(String::from("bolt"), found("ambient\\thunder", 4))]),
    ..WorldLevelWeather::default()
  };
  let now: Duration = Duration::from_secs(5);
  let at: Instant = heard.opened + now;
  let strikes: [ThunderSound; 1] = [ThunderSound {
    bolt: String::from("bolt"),
    position: Vec3::new(0.0, 100.0, 600.0),
    distance: 600.0,
    at: at - Duration::from_millis(100),
  }];
  let context: SoundUpdateContext<'_> = SoundUpdateContext {
    scene: RenderSceneId(1),
    at,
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
    thunder: &strikes,
    sequence: None,
  };

  heard.sound.advance(
    SoundClock {
      level: now,
      behind: Duration::ZERO,
    },
    Some(&weather),
    &context,
    None,
    &mut heard.zones,
  );

  let frame: WorldSoundFrame = heard.sent.lock().unwrap().last().cloned().expect("a frame was sent");
  let thunder = frame
    .sound
    .emitters
    .iter()
    .find(|emitter| &*emitter.sound == "ambient\\thunder")
    .expect("the strike thunders");

  assert_eq!(thunder.start, Duration::from_millis(6900));
  assert_eq!([thunder.min_distance, thunder.max_distance], [300.0, 1200.0]);
}

#[test]
fn plays_the_sounds_read_again_on_a_reload() {
  let mut heard: Heard = Heard::new();
  let reached: f64 = heard.play_until(0.0, |frame| !frame.sound.emitters.is_empty());
  let named = |frame: &WorldSoundFrame| -> Vec<String> {
    let mut named: Vec<String> = frame
      .sound
      .emitters
      .iter()
      .map(|emitter| emitter.sound.to_string())
      .collect();

    named.sort_unstable();
    named.dedup();
    named
  };
  let wind = WorldLevelSounds {
    statics: sounds().statics.into_iter().take(1).collect(),
    music: Vec::new(),
    ..sounds()
  };
  let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource {
    sounds: wind,
    ..TestLevelSource::default()
  });
  let reloaded: Duration = Duration::from_secs_f64(reached);

  heard.sound.reload(&source, &heard.workers);

  // The wind alone, and started at the reload or after: the wind from before the reload names the same sound, and stays
  // the only one heard until the reloaded sounds come back from the workers, so naming it proves nothing on its own.
  heard.play_until(reached, |frame| {
    named(frame) == ["ambient\\wind"] && frame.sound.emitters.iter().all(|emitter| emitter.start >= reloaded)
  });
}
