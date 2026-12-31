use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use xrf_audio_scene::{
  AudioBus, AudioEngineProfile, AudioListener, AudioSceneEmitter, AudioSceneFrame, AudioSceneProducer,
};
use xrf_collections::HashMap;

use crate::acoustics::audio_acoustics::AudioAcoustics;
use crate::control::engine::audio_engine_settings::AudioEngineSettings;
use crate::output::offline::offline_session::OfflineSession;
use crate::scene::report::audio_scene_report::AudioSceneReport;
use crate::tests::fixtures::{MemorySounds, RATE, rms_left, tone};

const SCENE: u32 = 3;

fn emitter(id: u64, sound: &str, position: [f32; 3]) -> AudioSceneEmitter {
  AudioSceneEmitter {
    id,
    sound: Arc::from(sound),
    bus: AudioBus::Ambience,
    position,
    velocity: [0.0; 3],
    start: Duration::ZERO,
    offset: Duration::ZERO,
    stop: None,
    is_looped: true,
    is_2d: false,
    volume: 1.0,
    frequency: 1.0,
    min_distance: 2.0,
    max_distance: 80.0,
    base_volume: 1.0,
    is_occluded: true,
    has_reverb: true,
  }
}

fn frame(time: Duration, emitters: Vec<AudioSceneEmitter>) -> Box<AudioSceneFrame> {
  Box::new(AudioSceneFrame {
    scene: SCENE,
    time,
    profile: AudioEngineProfile::Vanilla,
    is_audible: true,
    is_room_heard: true,
    listener: AudioListener::default(),
    heard: [true; AudioBus::COUNT],
    emitters,
  })
}

// Ten milliseconds a frame, as the world sends them.
fn play(
  session: &mut OfflineSession,
  producer: &mut AudioSceneProducer,
  from: Duration,
  seconds: f32,
  emitters: &[AudioSceneEmitter],
) -> Vec<f32> {
  let steps: u32 = (seconds * 100.0).round() as u32;
  let mut heard: Vec<f32> = Vec::new();

  for step in 0..steps {
    while producer.take_spent().is_some() {}

    let _ = producer.send(frame(
      from + Duration::from_millis(u64::from(step) * 10),
      emitters.to_vec(),
    ));

    heard.extend(session.render(RATE as usize / 100));
  }

  heard
}

fn report(session: &OfflineSession) -> AudioSceneReport {
  session.describe_scene(SCENE).expect("the scene is open")
}

#[test]
fn plays_dry_and_says_why_where_steam_audio_is_absent() {
  let acoustics: AudioAcoustics = AudioAcoustics::load(Path::new("no-such-directory"));
  let mut session: OfflineSession = OfflineSession::with_acoustics(AudioEngineSettings::default(), RATE, acoustics);
  let mut producer: AudioSceneProducer = session.open_scene(
    Arc::new(MemorySounds(HashMap::from([(String::from("tone"), tone(1.0))]))),
    None,
  );
  let heard: Vec<f32> = play(
    &mut session,
    &mut producer,
    Duration::ZERO,
    0.5,
    &[emitter(1, "tone", [0.0, 0.0, 4.0])],
  );
  let report: AudioSceneReport = report(&session);

  assert!(report.acoustics.failure.is_some());
  assert!(report.emitters[0].is_real && !report.emitters[0].is_binaural);
  // The curve gives half at four metres for a two-metre minimum.
  assert!(
    (report.emitters[0].gain - 0.5).abs() < 1e-3,
    "{}",
    report.emitters[0].gain
  );
  assert!(rms_left(&heard[heard.len() / 2..]) > 0.05);
}

// The scene's ray callbacks index materials by the tracer's faces, so every face needs a material or `OPEN`.
#[test]
fn takes_a_mesh_naming_a_held_material_or_none_for_each_face() {
  use xrf_geometry::BvhTracer;
  use xrf_math::glam::Vec3;

  use crate::scene::host::audio_material::AudioMaterial;
  use crate::scene::host::audio_scene_mesh::AudioSceneMesh;

  let mesh = |face_materials: Vec<u32>| AudioSceneMesh {
    tracer: Arc::new(BvhTracer::new(&[Vec3::ZERO, Vec3::X, Vec3::Y], &[[0, 1, 2]])),
    face_materials,
    materials: vec![AudioMaterial::default()],
  };

  assert!(mesh(vec![0]).is_valid());
  assert!(mesh(vec![AudioSceneMesh::OPEN]).is_valid());
  assert!(!mesh(vec![1]).is_valid());
  assert!(!mesh(Vec::new()).is_valid());
  assert_eq!(mesh(vec![AudioSceneMesh::OPEN]).get_wall_count(), 0);
}

#[cfg(feature = "steam-audio")]
mod steam {
  use std::path::PathBuf;
  use std::sync::Arc;
  use std::time::{Duration, Instant};

  use assert_no_alloc::{assert_no_alloc, reset_violation_count, violation_count};
  use xrf_audio_scene::{AudioBus, AudioListener, AudioSceneEmitter, AudioSceneFrame, AudioSceneProducer};
  use xrf_collections::HashMap;
  use xrf_error::XrfResult;
  use xrf_geometry::BvhTracer;
  use xrf_math::glam::Vec3;

  use super::{emitter, frame, play, report};
  use crate::acoustics::audio_acoustics::AudioAcoustics;
  use crate::control::audio_play::AudioPlay;
  use crate::control::engine::audio_engine_parts::AudioEngineParts;
  use crate::control::engine::audio_engine_settings::AudioEngineSettings;
  use crate::decode::decoded_sound::DecodedSound;
  use crate::decode::sound_channels::SoundChannels;
  use crate::mixer::audio_mixer::AudioMixer;
  use crate::output::offline::offline_render::OfflineRender;
  use crate::output::offline::offline_session::OfflineSession;
  use crate::scene::host::audio_material::AudioMaterial;
  use crate::scene::host::audio_scene_geometry::AudioSceneGeometry;
  use crate::scene::host::audio_scene_mesh::AudioSceneMesh;
  use crate::scene::report::audio_scene_report::AudioSceneReport;
  use crate::tests::fixtures::{MemorySounds, RATE, looped, rms_left, sine, tone};
  use crate::voice::shared::voice_spatial_parameters::VoiceSpatialParameters;

  fn checkout_acoustics() -> AudioAcoustics {
    let directory: PathBuf = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../.sdks/steam-audio"));
    let acoustics: AudioAcoustics = AudioAcoustics::load(&directory);

    assert!(
      acoustics.is_running(),
      "Steam Audio does not run from {}; run `cargo make fetch-sdks`: {:?}",
      directory.display(),
      acoustics.get_failure()
    );

    acoustics
  }

  // Faces added one by one with their materials, traced as a host's tracer traces them.
  #[derive(Clone, Default)]
  struct Walls {
    vertices: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
    material_indices: Vec<u32>,
    materials: Vec<AudioMaterial>,
  }

  struct Geometry(Walls);

  impl AudioSceneGeometry for Geometry {
    fn read_mesh(&self) -> XrfResult<AudioSceneMesh> {
      let vertices: Vec<Vec3> = self.0.vertices.iter().map(|vertex| Vec3::from(*vertex)).collect();

      Ok(AudioSceneMesh {
        tracer: Arc::new(BvhTracer::new(&vertices, &self.0.triangles)),
        face_materials: self.0.material_indices.clone(),
        materials: self.0.materials.clone(),
      })
    }
  }

  const CONCRETE: AudioMaterial = AudioMaterial {
    absorption: [0.05, 0.07, 0.08],
    scattering: 0.05,
    transmission: [0.015, 0.002, 0.001],
  };

  // `corners` run in order around the quad.
  fn quad(mesh: &mut Walls, corners: [[f32; 3]; 4], inside: [f32; 3], material: u32) {
    let base: u32 = mesh.vertices.len() as u32;
    let [a, b, c, _] = corners;
    let u: [f32; 3] = std::array::from_fn(|axis| b[axis] - a[axis]);
    let v: [f32; 3] = std::array::from_fn(|axis| c[axis] - a[axis]);
    let normal: [f32; 3] = [
      u[1] * v[2] - u[2] * v[1],
      u[2] * v[0] - u[0] * v[2],
      u[0] * v[1] - u[1] * v[0],
    ];
    let towards: f32 = (0..3).map(|axis| normal[axis] * (inside[axis] - a[axis])).sum();

    mesh.vertices.extend(corners);

    if towards >= 0.0 {
      mesh
        .triangles
        .extend([[base, base + 1, base + 2], [base, base + 2, base + 3]]);
    } else {
      mesh
        .triangles
        .extend([[base, base + 2, base + 1], [base, base + 3, base + 2]]);
    }

    mesh.material_indices.extend([material, material]);
  }

  // `hole` is an opening `[x0, x1, y0, y1]`.
  fn wall(z: f32, hole: Option<[f32; 4]>, material: AudioMaterial) -> Walls {
    let mut mesh: Walls = Walls {
      materials: vec![material],
      ..Walls::default()
    };
    let facing: [f32; 3] = [0.0, 0.0, 0.0];
    let mut add = |[x0, x1, y0, y1]: [f32; 4]| {
      quad(
        &mut mesh,
        [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]],
        facing,
        0,
      );
    };

    match hole {
      None => add([-20.0, 20.0, -20.0, 20.0]),
      Some([x0, x1, y0, y1]) => {
        add([-20.0, x0, -20.0, 20.0]);
        add([x1, 20.0, -20.0, 20.0]);
        add([x0, x1, -20.0, y0]);
        add([x0, x1, y1, 20.0]);
      }
    }

    mesh
  }

  fn room([width, height, depth]: [f32; 3], material: AudioMaterial) -> Walls {
    let mut mesh: Walls = Walls {
      materials: vec![material],
      ..Walls::default()
    };
    let [x, y, z] = [width / 2.0, height / 2.0, depth / 2.0];
    let centre: [f32; 3] = [0.0; 3];

    for sign in [-1.0, 1.0] {
      quad(
        &mut mesh,
        [
          [sign * x, -y, -z],
          [sign * x, y, -z],
          [sign * x, y, z],
          [sign * x, -y, z],
        ],
        centre,
        0,
      );
      quad(
        &mut mesh,
        [
          [-x, sign * y, -z],
          [x, sign * y, -z],
          [x, sign * y, z],
          [-x, sign * y, z],
        ],
        centre,
        0,
      );
      quad(
        &mut mesh,
        [
          [-x, -y, sign * z],
          [x, -y, sign * z],
          [x, y, sign * z],
          [-x, y, sign * z],
        ],
        centre,
        0,
      );
    }

    mesh
  }

  struct Heard {
    report: AudioSceneReport,
    samples: Vec<f32>,
  }

  // `tail` is the level 0.3 to 0.8 s after the burst ends.
  struct Ring {
    tail: f32,
    reverb_times: [f32; 3],
  }

  fn hear_through(mesh: Option<Walls>, at: [f32; 3]) -> Heard {
    hear_emitter_through(mesh, emitter(1, "tone", at))
  }

  fn hear_emitter_through(mesh: Option<Walls>, played: AudioSceneEmitter) -> Heard {
    let mut session: OfflineSession =
      OfflineSession::with_acoustics(AudioEngineSettings::default(), RATE, checkout_acoustics());
    let mut producer: AudioSceneProducer = session.open_scene(
      Arc::new(MemorySounds(HashMap::from([(String::from("tone"), tone(1.0))]))),
      mesh.map(|mesh| Arc::new(Geometry(mesh)) as Arc<dyn AudioSceneGeometry>),
    );
    let emitters: Vec<AudioSceneEmitter> = vec![played];
    let deadline: Instant = Instant::now() + Duration::from_secs(20);
    let mut time: Duration = Duration::ZERO;

    // The scene is built in real time on its own thread, while an offline render runs as fast as it can.
    loop {
      play(&mut session, &mut producer, time, 0.1, &emitters);
      time += Duration::from_millis(100);

      let report: AudioSceneReport = report(&session);
      let is_without_walls: bool = report.acoustics.geometry_failure.is_some();

      if is_without_walls || report.acoustics.triangles.is_some() {
        break;
      }

      assert!(
        Instant::now() < deadline,
        "the simulation never built the scene: {report:?}"
      );
      std::thread::sleep(Duration::from_millis(20));
    }

    // The tone played before the walls were there, so it eases into them.
    play(&mut session, &mut producer, time, 1.0, &emitters);
    time += Duration::from_secs(1);

    let samples: Vec<f32> = play(&mut session, &mut producer, time, 0.5, &emitters);

    Heard {
      report: report(&session),
      samples,
    }
  }

  #[test]
  fn muffles_a_sound_behind_a_wall() {
    let open: Heard = hear_through(None, [0.0, 0.0, 10.0]);
    let walled: Heard = hear_through(Some(wall(5.0, None, CONCRETE)), [0.0, 0.0, 10.0]);
    let emitter = &walled.report.emitters[0];

    assert!(open.report.acoustics.failure.is_none() && open.report.acoustics.geometry_failure.is_some());
    assert_eq!(walled.report.acoustics.triangles, Some(2));
    assert!(emitter.occlusion < 0.1, "{emitter:?}");
    assert!(emitter.transmission[0] < 0.05, "{emitter:?}");
    assert!(
      rms_left(&walled.samples) < rms_left(&open.samples) * 0.2,
      "{} against {}",
      rms_left(&walled.samples),
      rms_left(&open.samples)
    );
  }

  // The tone starts well after the scene opened, as a shot does.
  fn hear_first_moment(mesh: Option<Walls>) -> f32 {
    const MOMENT: f32 = 0.02;

    let start: Duration = Duration::from_millis(500);
    let mut session: OfflineSession =
      OfflineSession::with_stepped_acoustics(AudioEngineSettings::default(), RATE, checkout_acoustics());
    let mut producer: AudioSceneProducer = session.open_scene(
      Arc::new(MemorySounds(HashMap::from([(String::from("tone"), tone(1.0))]))),
      mesh.map(|mesh| Arc::new(Geometry(mesh)) as Arc<dyn AudioSceneGeometry>),
    );
    let started: AudioSceneEmitter = AudioSceneEmitter {
      start,
      ..emitter(1, "tone", [0.0, 0.0, 10.0])
    };

    play(&mut session, &mut producer, Duration::ZERO, start.as_secs_f32(), &[]);

    rms_left(&play(&mut session, &mut producer, start, MOMENT, &[started]))
  }

  #[test]
  fn muffles_a_sound_behind_a_wall_from_its_first_moment() {
    let open: f32 = hear_first_moment(None);
    let walled: f32 = hear_first_moment(Some(wall(5.0, None, CONCRETE)));

    assert!(open > 1e-3, "{open}");
    assert!(walled < open * 0.2, "{walled} against {open}");
  }

  #[test]
  fn plays_a_sound_that_walls_do_not_muffle_as_if_there_were_none() {
    let at: [f32; 3] = [0.0, 0.0, 10.0];
    let open: Heard = hear_through(None, at);
    let walled: Heard = hear_emitter_through(
      Some(wall(5.0, None, CONCRETE)),
      AudioSceneEmitter {
        is_occluded: false,
        ..emitter(1, "tone", at)
      },
    );
    let heard = &walled.report.emitters[0];
    let share: f32 = rms_left(&walled.samples) / rms_left(&open.samples);

    assert_eq!(walled.report.acoustics.triangles, Some(2));
    assert_eq!((heard.occlusion, heard.transmission), (1.0, [1.0; 3]));
    assert!((0.9..1.1).contains(&share), "{share}");
  }

  fn ground(y: f32) -> Walls {
    let mut mesh: Walls = Walls {
      materials: vec![CONCRETE],
      ..Walls::default()
    };

    quad(
      &mut mesh,
      [[-20.0, y, -20.0], [20.0, y, -20.0], [20.0, y, 20.0], [-20.0, y, 20.0]],
      [0.0, y + 1.0, 0.0],
      0,
    );

    mesh
  }

  // A level often places a zone a few centimetres into the ground. Steam Audio hears nothing of a sound whose centre is
  // under a surface, yet a listener across open ground must hear it whole.
  #[test]
  fn hears_a_sound_standing_on_the_ground_across_open_ground() {
    let heard: Heard = hear_through(Some(ground(-1.7)), [0.0, -1.75, 10.0]);

    assert!(
      heard.report.emitters[0].occlusion > 0.9,
      "{:?}",
      heard.report.emitters[0]
    );
  }

  #[test]
  fn lets_a_sound_through_a_doorway() {
    let heard: Heard = hear_through(
      Some(wall(5.0, Some([-1.5, 1.5, -1.5, 2.5]), CONCRETE)),
      [0.0, 0.0, 10.0],
    );

    assert!(
      heard.report.emitters[0].occlusion > 0.8,
      "{:?}",
      heard.report.emitters[0]
    );
  }

  #[test]
  fn lets_a_sound_through_faces_it_passes() {
    let mut bush: Walls = wall(5.0, None, CONCRETE);

    bush.material_indices.fill(AudioSceneMesh::OPEN);

    let heard: Heard = hear_through(Some(bush), [0.0, 0.0, 10.0]);

    assert_eq!(heard.report.acoustics.triangles, Some(0));
    assert!(
      heard.report.emitters[0].occlusion > 0.9,
      "{:?}",
      heard.report.emitters[0]
    );
  }

  #[test]
  fn lets_through_what_a_walls_material_transmits() {
    let thin: AudioMaterial = AudioMaterial {
      transmission: [0.6, 0.4, 0.2],
      ..CONCRETE
    };
    let heard: Heard = hear_through(Some(wall(5.0, None, thin)), [0.0, 0.0, 10.0]);
    let transmission: [f32; 3] = heard.report.emitters[0].transmission;

    assert!(
      heard.report.emitters[0].occlusion < 0.1,
      "{:?}",
      heard.report.emitters[0]
    );
    assert!(
      transmission
        .iter()
        .zip([0.6, 0.4, 0.2])
        .all(|(heard, made)| (heard - made).abs() < 0.05),
      "{transmission:?}"
    );
  }

  fn ring(size: [f32; 3]) -> Ring {
    let absorbing: AudioMaterial = AudioMaterial {
      absorption: [0.3, 0.3, 0.3],
      scattering: 0.2,
      transmission: [0.0; 3],
    };
    let mut session: OfflineSession =
      OfflineSession::with_acoustics(AudioEngineSettings::default(), RATE, checkout_acoustics());
    let mut producer: AudioSceneProducer = session.open_scene(
      Arc::new(MemorySounds(HashMap::from([(String::from("burst"), tone(0.1))]))),
      Some(Arc::new(Geometry(room(size, absorbing)))),
    );
    let burst_at: Duration = Duration::from_secs(30);
    let burst: Vec<AudioSceneEmitter> = vec![AudioSceneEmitter {
      start: burst_at,
      offset: Duration::ZERO,
      is_looped: false,
      ..emitter(1, "burst", [0.0, 0.0, 2.0])
    }];
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    let mut time: Duration = Duration::ZERO;

    loop {
      play(&mut session, &mut producer, time, 0.1, &burst);
      time += Duration::from_millis(100);

      if report(&session).acoustics.reverb_times.iter().any(|time| *time > 0.0) {
        break;
      }

      assert!(Instant::now() < deadline, "the room's reverb was never simulated");
      std::thread::sleep(Duration::from_millis(20));
    }

    let heard: Vec<f32> = play(&mut session, &mut producer, burst_at, 1.0, &burst);
    let frames = |seconds: f32| (seconds * RATE as f32) as usize * 2;

    Ring {
      tail: rms_left(&heard[frames(0.4)..frames(0.9)]),
      reverb_times: report(&session).acoustics.reverb_times,
    }
  }

  #[test]
  fn rings_longer_in_a_hall_than_in_a_small_room() {
    let small: Ring = ring([4.0, 3.0, 4.0]);
    let hall: Ring = ring([30.0, 15.0, 30.0]);

    assert!(
      hall.reverb_times[1] > small.reverb_times[1] * 2.0,
      "{:?} against {:?}",
      hall.reverb_times,
      small.reverb_times
    );
    assert!(
      hall.tail > small.tail * 4.0 && hall.tail > 1e-4,
      "{} against {}",
      hall.tail,
      small.tail
    );
  }

  struct Stepped {
    heard: Vec<f32>,
    report: AudioSceneReport,
  }

  // The simulators are made as the scene opens, which seeds their rays.
  struct SteppedScene {
    session: OfflineSession,
    producer: AudioSceneProducer,
  }

  fn hear_stepped(has_reverb: bool) -> Stepped {
    render_stepped(open_stepped(), has_reverb)
  }

  fn open_stepped() -> SteppedScene {
    let mut mesh: Walls = room([12.0, 4.0, 12.0], CONCRETE);
    let across: Walls = wall(1.0, Some([-1.0, 1.0, -2.0, 2.0]), CONCRETE);
    let base: u32 = mesh.vertices.len() as u32;

    mesh.vertices.extend(across.vertices);
    mesh
      .triangles
      .extend(across.triangles.iter().map(|corners| corners.map(|index| index + base)));
    mesh.material_indices.extend(across.material_indices);

    let mut session: OfflineSession =
      OfflineSession::with_stepped_acoustics(AudioEngineSettings::default(), RATE, checkout_acoustics());
    let producer: AudioSceneProducer = session.open_scene(
      Arc::new(MemorySounds(HashMap::from([(String::from("tone"), tone(1.0))]))),
      Some(Arc::new(Geometry(mesh))),
    );

    SteppedScene { session, producer }
  }

  fn render_stepped(scene: SteppedScene, has_reverb: bool) -> Stepped {
    /// Steps of a sixtieth of a second: enough for the walls and the reverb to be simulated many times.
    const STEPS: u16 = 30;

    let SteppedScene {
      mut session,
      mut producer,
    } = scene;
    let mut heard: Vec<f32> = Vec::new();

    for step in 0..STEPS {
      let seconds: f32 = f32::from(step) / 60.0;
      let emitters: Vec<AudioSceneEmitter> = (0..6u16)
        .map(|index| {
          let angle: f32 = f32::from(index) + seconds;

          AudioSceneEmitter {
            has_reverb,
            ..emitter(
              u64::from(index) + 1,
              "tone",
              [angle.cos() * 4.0, 0.0, angle.sin() * 4.0],
            )
          }
        })
        .collect();

      while producer.take_spent().is_some() {}

      let _ = producer.send(Box::new(AudioSceneFrame {
        listener: AudioListener {
          position: [0.0, 0.0, seconds * 2.0 - 2.0],
          ..AudioListener::default()
        },
        ..*frame(Duration::from_secs_f32(seconds), emitters)
      }));
      heard.extend(session.render(RATE as usize / 60));
    }

    let report: AudioSceneReport = report(&session);

    assert!(report.acoustics.triangles.is_some());
    assert!(report.acoustics.reverb_times.iter().any(|time| *time > 0.0));
    assert!(report.emitters.iter().any(|emitter| emitter.occlusion < 0.9));

    Stepped { heard, report }
  }

  // Steam Audio seeds a simulator's rays by the wall clock's second as it is made, so renders a second apart trace
  // other rays.
  fn hear_stepped_twice(has_reverb: bool) -> [Stepped; 2] {
    let first: Stepped = hear_stepped(has_reverb);

    std::thread::sleep(Duration::from_millis(1100));

    [first, hear_stepped(has_reverb)]
  }

  // Simulators made within one wall-clock second trace the same rays, so the reverb repeats to the bit too.
  #[test]
  fn repeats_a_stepped_render_within_one_second() {
    let since_second: Duration = std::time::SystemTime::now()
      .duration_since(std::time::UNIX_EPOCH)
      .expect("the clock is past the epoch");

    // Opening both takes a few hundredths of a second, so starting just past a second's turn keeps them inside it.
    std::thread::sleep(Duration::from_nanos(
      1_000_000_000 - u64::from(since_second.subsec_nanos()) + 5_000_000,
    ));

    let scenes: [SteppedScene; 2] = [open_stepped(), open_stepped()];
    let [first, second] = scenes.map(|scene| render_stepped(scene, true));

    assert!(rms_left(&first.heard) > 1e-3);
    assert!(
      first
        .heard
        .iter()
        .zip(&second.heard)
        .all(|(a, b)| a.to_bits() == b.to_bits()),
      "two renders inside one second differ"
    );
  }

  // A second apart too: unlike the reverb, the walls do not depend on the seed.
  #[test]
  fn hears_the_walls_alike_with_the_simulation_stepped() {
    let walls = |stepped: &Stepped| -> Vec<(u64, u32, [u32; 3])> {
      let mut walls: Vec<(u64, u32, [u32; 3])> = stepped
        .report
        .emitters
        .iter()
        .map(|emitter| {
          (
            emitter.id,
            emitter.occlusion.to_bits(),
            emitter.transmission.map(f32::to_bits),
          )
        })
        .collect();

      walls.sort_unstable();
      walls
    };
    let [first, second] = hear_stepped_twice(false);

    assert_eq!(walls(&first), walls(&second));
  }

  // Renders a second apart trace other reverb rays, so they agree only within a tolerance. Over every pair of 200
  // renders, the worst 120th of a second differed at 40.5 dB under its level.
  #[test]
  fn keeps_a_stepped_render_within_its_tolerance() {
    let [first, second] = hear_stepped_twice(true);
    let frame: usize = RATE as usize / 120 * 2;
    let worst: f32 = first
      .heard
      .chunks(frame)
      .zip(second.heard.chunks(frame))
      .map(|(a, b)| {
        let level: f32 = a.iter().map(|sample| sample * sample).sum::<f32>();
        let error: f32 = a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum::<f32>();

        10.0 * (error.max(1e-24) / level.max(1e-24)).log10()
      })
      .fold(f32::NEG_INFINITY, f32::max);

    assert!(rms_left(&first.heard) > 1e-3);
    assert!(
      worst < -36.0,
      "a frame of the two renders differs at {worst:.1} dB under its level"
    );
  }

  // A dozen, as the delay lines of a few made one after another can agree by chance.
  #[test]
  fn renders_one_input_alike_through_every_reverb() {
    let acoustics: AudioAcoustics = checkout_acoustics();
    let steam = acoustics.get_steam().expect("Steam Audio runs");
    let input: Vec<f32> = (0..AudioMixer::BLOCK_FRAMES * 200)
      .map(|frame| (frame as f32 * 0.37).sin() * 0.3)
      .collect();
    let reverberate = || -> Vec<f32> {
      let mut reverb = steam.create_reverb(RATE).expect("the reverb is made");

      input
        .chunks(AudioMixer::BLOCK_FRAMES)
        .flat_map(|block| reverb.apply([1.0, 0.9, 0.8], block).left.to_vec())
        .collect()
    };
    let first: Vec<f32> = reverberate();

    assert!(rms_left(&first) > 1e-4);

    for made in 2..=12 {
      assert!(
        first
          .iter()
          .zip(&reverberate())
          .all(|(a, b)| a.to_bits() == b.to_bits()),
        "reverb {made} renders otherwise than the first"
      );
    }
  }

  // A step at a switch is measured against the tone's own steps away from one.
  #[test]
  fn crosses_between_the_hrtf_and_panning_without_a_step() {
    let acoustics: AudioAcoustics = checkout_acoustics();
    let steam = acoustics.get_steam().expect("Steam Audio runs");
    let mut effects = steam.create_voice_effects(RATE).expect("the effects are made");
    let tone: Vec<f32> = (0..AudioMixer::BLOCK_FRAMES * 32)
      .map(|frame| (frame as f32 * 440.0 * std::f32::consts::TAU / RATE as f32).sin() * 0.5)
      .collect();
    let mut left: Vec<f32> = Vec::with_capacity(tone.len());

    for (index, block) in tone.as_chunks::<{ AudioMixer::BLOCK_FRAMES }>().0.iter().enumerate() {
      let parameters: VoiceSpatialParameters = VoiceSpatialParameters {
        direction: [0.6, 0.0, -0.8],
        attenuation: 1.0,
        is_binaural: (index / 4) % 2 == 0,
        ..VoiceSpatialParameters::default()
      };

      left.extend_from_slice(effects.apply(&parameters, block).stereo.left);
    }

    let step = |at: usize| (left[at] - left[at - 1]).abs();
    let switches: Vec<usize> = (1..8).map(|switch| switch * 4 * AudioMixer::BLOCK_FRAMES).collect();
    let at_switch: f32 = switches.iter().map(|at| step(*at)).fold(0.0, f32::max);
    // Away from a switch and past the first block, where the effects fill their history.
    let steady: f32 = (AudioMixer::BLOCK_FRAMES * 2..left.len())
      .filter(|at| {
        switches
          .iter()
          .all(|switch| at.abs_diff(*switch) > AudioMixer::BLOCK_FRAMES)
      })
      .map(step)
      .fold(0.0, f32::max);

    assert!(steady > 0.0);
    assert!(
      at_switch < steady * 1.5,
      "{at_switch} at a switch, {steady} away from one"
    );
  }

  #[test]
  fn renders_spatial_voices_and_the_reverb_without_allocating() {
    let acoustics: AudioAcoustics = checkout_acoustics();
    let steam = acoustics.get_steam().expect("Steam Audio runs");
    let sound: Arc<DecodedSound> = Arc::new(sine(RATE, RATE as usize, 440.0, 0.5, SoundChannels::Mono));
    let AudioEngineParts { mut engine, mixer } = AudioEngineParts::with_acoustics(
      AudioEngineSettings {
        voices_count: 160,
        ..AudioEngineSettings::default()
      },
      acoustics.clone(),
    );
    let mut render: OfflineRender = OfflineRender::new(mixer, RATE);
    let mut out: Vec<f32> = vec![0.0; 480 * 2];

    for index in 0..128 {
      let parameters: VoiceSpatialParameters = VoiceSpatialParameters {
        direction: [0.6, 0.0, -0.8],
        attenuation: 0.5,
        occlusion: 0.4,
        transmission: [0.3, 0.2, 0.1],
        reverb_send: 0.5,
        is_binaural: index < 64,
        ..VoiceSpatialParameters::default()
      };
      let effects = steam.create_voice_effects(RATE).expect("the effects are made");

      engine
        .play_spatial(
          AudioPlay {
            gain: 0.01,
            ..AudioPlay::new(looped(&sound), AudioBus::World)
          },
          Box::new(effects),
          &parameters,
        )
        .expect("a voice starts");
    }

    engine.set_reverb_times([1.5, 1.2, 0.8]);
    // The voices are taken up and the reverb's buffers touched once before counting.
    render.render_into(&mut out);
    reset_violation_count();

    for _ in 0..100 {
      assert_no_alloc(|| render.render_into(&mut out));
    }

    assert_eq!(violation_count(), 0);
    assert!(rms_left(&out) > 0.0);
  }

  #[test]
  fn makes_a_playing_spatial_voice_s_effects_again_at_a_new_output_rate() {
    let acoustics: AudioAcoustics = checkout_acoustics();
    let steam = acoustics.get_steam().expect("Steam Audio runs");
    let sound: Arc<DecodedSound> = Arc::new(sine(RATE, RATE as usize, 440.0, 0.5, SoundChannels::Mono));
    let AudioEngineParts { mut engine, mixer } = AudioEngineParts::with_acoustics(
      AudioEngineSettings {
        voices_count: 4,
        ..AudioEngineSettings::default()
      },
      acoustics.clone(),
    );
    let mut render: OfflineRender = OfflineRender::new(mixer, RATE);

    engine
      .play_spatial(
        AudioPlay::new(looped(&sound), AudioBus::World),
        Box::new(steam.create_voice_effects(RATE).expect("the effects are made")),
        &VoiceSpatialParameters::default(),
      )
      .expect("a spatial voice starts");
    engine
      .play(AudioPlay::new(looped(&sound), AudioBus::Music))
      .expect("a dry voice starts");
    render.render(512);

    let mut mixer: AudioMixer = render.into_mixer();

    assert_eq!(mixer.get_spatial_rates(), [RATE]);

    mixer.set_output_rate(44_100);

    assert_eq!(
      mixer.get_spatial_rates(),
      [44_100],
      "the spatial voice's effects, the dry voice still without any"
    );

    let mut render: OfflineRender = OfflineRender::new(mixer, 44_100);

    assert!(
      rms_left(&render.render(4_410)) > 0.0,
      "both voices play on at the new rate"
    );
  }
}
