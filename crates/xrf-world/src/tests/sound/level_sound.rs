use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use xray_spawn::SpawnId;
use xrf_audio_scene::{AudioBus, AudioSceneEmitter, AudioSceneFrame};
use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{
  CameraJump, CameraJumps, RenderSceneFeedback, RenderSceneFrame, RenderSceneId, RenderViewInput, RenderViewOptions,
  RenderViewSequenceCapture, RenderViewportId, RenderWorld,
};
use xrf_streaming::LoadWorkers;

use crate::contract::sound::world_music_command::WorldMusicCommand;
use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::object::world_effect_key::WorldEffectKey;
use crate::host::object::world_host_anchor::WorldHostAnchor;
use crate::host::object::world_host_sustained_sound::WorldHostSustainedSound;
use crate::host::sound::level::world_level_sounds::WorldLevelSounds;
use crate::host::sound::level::world_music_track::WorldMusicTrack;
use crate::host::sound::level::world_static_sound::WorldStaticSound;
use crate::host::sound::sink::world_sound_frame::WorldSoundFrame;
use crate::host::sound::sink::world_sound_sink::WorldSoundSink;
use crate::host::sound::world_sound::WorldSound;
use crate::host::sound::world_sound_settings::WorldSoundSettings;
use crate::host::world_host_pause::WorldHostPause;
use crate::host::world_host_view::WorldHostView;
use crate::host::world_level_source::WorldLevelSource;
use crate::host::world_level_weather::WorldLevelWeather;
use crate::host::world_view_provider::WorldViewProvider;
use crate::level::effects::campfire_frame::CampfireFrame;
use crate::level::effects::level_campfires::LevelCampfires;
use crate::level::effects::object_motion_pose::ObjectMotionPose;
use crate::level::engine_clock::EngineClock;
use crate::sound::level::effect_sound::EffectSound;
use crate::sound::level::level_sound::LevelSound;
use crate::sound::level::sound_clock::SoundClock;
use crate::sound::level::sound_update_context::SoundUpdateContext;
use crate::sound::schedule::hosted_sound::HostedSound;
use crate::sound::schedule::zone_states::ZoneStates;
use crate::sound::weather::rain_frame::RainFrame;
use crate::sound::weather::thunder_sound::ThunderSound;
use crate::tests::fixtures::{HeldViewProvider, NoSkies, SilentSink, TestLevelSource};
use crate::tests::sound::fixtures::found;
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

// Emitters of a frame without their ids, which differ on every play.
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

// Every sound draws its times at random, so equal sequences prove the draws restart.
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
  workers: LoadWorkers,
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
    let workers: LoadWorkers = create_workers();
    let mut sound: LevelSound = LevelSound::start(&source, &workers);

    // The first frame a viewport draws of the level opens the sink.
    sound.open_outlet(&source);

    Self {
      sound,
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

  fn new_read() -> Self {
    let mut heard: Self = Self::new();
    let deadline: Instant = Instant::now() + Duration::from_secs(5);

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

    heard
  }

  fn get_last(&self) -> WorldSoundFrame {
    self.sent.lock().unwrap().last().cloned().expect("a frame was sent")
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
    self.advance_with(now, sequence, None, &[]);
  }

  fn advance_with(
    &mut self,
    now: Duration,
    sequence: Option<RenderViewSequenceCapture>,
    effect: Option<EffectSound<'_>>,
    hosted: &[HostedSound<'_>],
  ) {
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
      hosted,
      sequence,
    };

    self.sound.advance(
      SoundClock {
        level: now,
        behind: Duration::ZERO,
      },
      None,
      &context,
      effect,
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

// Shown two seconds before its first frame and ready two seconds after it, the level starts its sound at two seconds on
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
  let play = |world: &mut World, frame: u32, has_been_ready: bool| -> Instant {
    let feedback: RenderSceneFeedback = RenderSceneFeedback {
      has_been_ready,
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

  // A worker reads the sounds, which may arrive after the scene is ready.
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

// During a two-second pause the scene is unheard while the audio's clock runs on; afterwards every sound continues two
// seconds later on that clock.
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
            has_been_ready: true,
            ..RenderSceneFeedback::default()
          },
        )]),
      );
      frame += 1;
    }
  };
  let deadline: Instant = Instant::now() + Duration::from_secs(5);

  // Once a worker has read the sounds, the wind loops without pauses.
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
  // The wind's start moved by the two seconds of pause, so it continues from the same point.
  assert_eq!(wind(&after).1, wind(&before).1 + Duration::from_secs(2));
}

#[test]
fn sends_the_same_frames_for_two_sequences_from_one_time() {
  let mut heard: Heard = Heard::new_read();

  heard.play(0.1, 20.0);

  let first: Vec<Played> = heard.sequence();

  heard.play(20.1, 33.1);

  let second: Vec<Played> = heard.sequence();

  assert!(first.len() >= 60, "{} frames", first.len());
  assert!(first.iter().any(|played| played.emitters.len() >= 3), "{first:?}");
  assert_eq!(first, second);
}

// A sequence ends 0.99 s into a three-second track chosen by hand, so the live track must end 2.01 s later.
#[test]
fn plays_on_through_a_sequences_end() {
  let mut heard: Heard = Heard::new_read();
  let list_ids =
    |frame: &WorldSoundFrame| -> Vec<u64> { frame.sound.emitters.iter().map(|emitter| emitter.id).collect() };
  let get_track = |frame: &WorldSoundFrame| -> Option<u64> {
    frame
      .sound
      .emitters
      .iter()
      .find(|emitter| &*emitter.sound == "music\\a")
      .map(|emitter| emitter.id)
  };

  heard.play(0.1, 20.0);
  assert!(heard.sound.command_music(&WorldMusicCommand::Play {
    track: String::from("music\\a")
  }));
  heard.sequence();

  let sequence: WorldSoundFrame = heard.get_last();

  heard.advance(Duration::from_secs_f64(20.1), None);

  let live: WorldSoundFrame = heard.get_last();

  assert!(sequence.is_sequence && !live.is_sequence);
  assert_eq!(live.sound.time, Duration::from_secs_f64(20.1));
  assert!(get_track(&sequence).is_some());
  assert_eq!(list_ids(&live), list_ids(&sequence));

  // Everything started at the sequence's first frame, 119 frames before its last.
  let played: Duration = Duration::from_secs_f64(600.0 + 119.0 / 120.0) - Duration::from_secs(600);

  for emitter in &live.sound.emitters {
    assert_eq!(live.sound.time - emitter.start, played, "{}", emitter.sound);
  }

  heard.play(20.1, 1.95);
  assert_eq!(get_track(&heard.get_last()), get_track(&sequence), "the track was cut");
  heard.play(22.05, 0.2);
  assert_ne!(
    get_track(&heard.get_last()),
    get_track(&sequence),
    "the track outlasts its file"
  );
}

// A sequence's end stops both the engine's clock and the sound's time for one frame.
#[test]
fn ends_an_ambient_effects_sound_with_the_effect_across_a_sequences_end() {
  let mut heard: Heard = Heard::new_read();
  let mut engine: EngineClock = EngineClock::default();
  let gust: WorldSound = found("ambient\\gust", 4);
  let sequence = (0..120u32).map(|frame| {
    let drawing: RenderViewSequenceCapture = if frame == 0 {
      RenderViewSequenceCapture::Starting
    } else {
      RenderViewSequenceCapture::Drawing
    };

    (600.0 + f64::from(frame) / 120.0, Some(drawing))
  });
  let live = (0..300u32).map(|frame| (20.1 + f64::from(frame) / 60.0, None));
  let mut started: Duration = Duration::ZERO;
  let mut ended: Duration = Duration::ZERO;

  for (index, (at, sequence)) in sequence.chain(live).enumerate() {
    let now: Duration = Duration::from_secs_f64(at);
    let played: Duration = engine.advance(now);
    let effect: Option<EffectSound<'_>> = (index == 60).then_some(EffectSound {
      effect: "gust",
      sound: &gust,
      position: Vec3::ZERO,
    });

    if effect.is_some() {
      started = played;
    }

    heard.advance_with(now, sequence, effect, &[]);

    if heard
      .get_last()
      .sound
      .emitters
      .iter()
      .any(|emitter| &*emitter.sound == "ambient\\gust")
    {
      ended = played;
    }
  }

  let lasted: f64 = (ended - started).as_secs_f64();

  assert!((lasted - 4.0).abs() < 0.04, "heard for {lasted} s of the effect's four");
}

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

  // A change of viewport is a jump of the listener, even with equal camera counts.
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

// Struck 600 m away and 0.1 s before the frame at 5 s, it is heard at 5 - 0.1 + 600 / 300 = 6.9 s.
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
    hosted: &[],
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

  // The old wind has the same name and is the only sound until the reload arrives, so the start time must be checked
  // too.
  heard.play_until(reached, |frame| {
    named(frame) == ["ambient\\wind"] && frame.sound.emitters.iter().all(|emitter| emitter.start >= reloaded)
  });
}

#[test]
fn falls_silent_once_left_resident_with_no_viewport() {
  let sink: KeepingSink = KeepingSink::default();
  let sent: Arc<Mutex<Vec<WorldSoundFrame>>> = Arc::clone(&sink.sent);
  let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource {
    key: Some(String::from("zaton")),
    sounds: sounds(),
    sound_sink: Mutex::new(Some(Box::new(sink))),
    ..TestLevelSource::default()
  });
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));
  world.set_listener(viewport);

  let scene: RenderSceneId = world.load_level(Arc::clone(&source), None);

  world.show_level(viewport, Some(source));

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
            has_been_ready: true,
            ..RenderSceneFeedback::default()
          },
        )]),
      );
      frame += 1;
    }
  };
  let deadline: Instant = Instant::now() + Duration::from_secs(5);

  while sent.lock().unwrap().iter().all(|frame| frame.sound.emitters.is_empty()) {
    assert!(Instant::now() < deadline, "the level's sounds were never read");
    play(&mut world, 1);
  }

  assert!(sent.lock().unwrap().last().expect("a frame was sent").sound.is_audible);

  // Without a viewport the level stays loaded: one frame is sent unheard, then none.
  let left_from: usize = sent.lock().unwrap().len();

  world.show_level(viewport, None);
  play(&mut world, 2);

  let left: Vec<WorldSoundFrame> = sent.lock().unwrap()[left_from..].to_vec();

  assert_eq!(left.len(), 1, "{} frames sent with no viewport", left.len());
  assert!(!left[0].sound.is_audible);
  assert!(!left[0].sound.emitters.is_empty(), "what plays holds where it stands");
}

#[test]
fn opens_no_sound_for_a_resident_level_until_a_viewport_shows_it() {
  let source: Arc<TestLevelSource> = Arc::new(TestLevelSource {
    key: Some(String::from("jupiter")),
    sound_sink: Mutex::new(Some(Box::new(KeepingSink::default()))),
    ..TestLevelSource::default()
  });
  let shared: Arc<dyn WorldLevelSource> = Arc::<TestLevelSource>::clone(&source);
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);
  let options: RenderViewOptions = RenderViewOptions::default();
  let is_unopened = |source: &TestLevelSource| source.sound_sink.lock().unwrap().is_some();

  world.attach(viewport, Box::new(SilentSink));

  let scene: RenderSceneId = world.load_level(Arc::clone(&shared), None);

  world.advance_scenes(Instant::now(), HashMap::new());

  assert!(is_unopened(&source), "a resident level's sound opened with no viewport");

  world.show_level(viewport, Some(shared));
  world.advance_view(
    viewport,
    RenderViewInput {
      now: Instant::now(),
      delta: Duration::from_secs(1) / 60,
      height: 600.0,
      options: &options,
      skies: &mut NoSkies,
      sequence: None,
    },
  );
  world.advance_scenes(Instant::now(), HashMap::from([(scene, RenderSceneFeedback::default())]));

  assert!(!is_unopened(&source) && world.has_sound(viewport));
}

fn sustained(velocity: Vec3) -> WorldHostSustainedSound {
  WorldHostSustainedSound {
    key: WorldEffectKey {
      group: 0,
      id: 7,
      index: 0,
    },
    anchor: WorldHostAnchor::Position(Vec3::ZERO),
    reference: Arc::from("weapons\\rocket_fly"),
    kind: WorldSoundKind::Projectile,
    velocity,
    settings: Some(WorldSoundSettings {
      min_distance: 5.0,
      max_distance: 90.0,
      base_volume: 0.5,
      is_occluded: true,
    }),
  }
}

#[test]
fn loops_a_hosts_sound_while_it_is_listed_and_moves_it() {
  let mut heard: Heard = Heard::new_read();
  let sound: WorldHostSustainedSound = sustained(Vec3::new(1.0, 2.0, 3.0));
  let find = |heard: &Heard| -> Option<AudioSceneEmitter> {
    heard
      .get_last()
      .sound
      .emitters
      .iter()
      .find(|emitter| &*emitter.sound == "weapons\\rocket_fly")
      .cloned()
  };
  let deadline: Instant = Instant::now() + Duration::from_secs(5);
  let mut at: f64 = 10.0;
  let mut play = |heard: &mut Heard, position: Option<Vec3>| {
    let hosted: Vec<HostedSound<'_>> = position
      .map(|position| HostedSound {
        sound: &sound,
        position,
      })
      .into_iter()
      .collect();

    at += 0.1;
    heard.advance_with(Duration::from_secs_f64(at), None, None, &hosted);
  };

  // It is read on the workers, so it starts some frames later.
  while find(&heard).is_none() {
    assert!(Instant::now() < deadline, "the sound was never read");
    play(&mut heard, Some(Vec3::X));
  }

  let started: AudioSceneEmitter = find(&heard).expect("it plays");

  assert!(started.is_looped && !started.is_2d);
  assert_eq!(
    (started.min_distance, started.max_distance, started.position),
    (5.0, 90.0, [1.0, 0.0, 0.0])
  );

  play(&mut heard, Some(Vec3::Y));

  let moved: AudioSceneEmitter = find(&heard).expect("it plays on");

  assert_eq!((moved.id, moved.start, moved.stop), (started.id, started.start, None));
  assert_eq!(
    (moved.position, moved.velocity),
    ([0.0, 1.0, 0.0], [1.0, 2.0, -3.0]),
    "in engine space"
  );

  play(&mut heard, None);
  assert!(
    find(&heard).is_none_or(|emitter| emitter.stop.is_some()),
    "it fades out"
  );

  play(&mut heard, None);
  play(&mut heard, None);
  assert!(find(&heard).is_none());
}
