//! Places of a host's emitters and lights: at its objects' sockets, in the world and before the eye, and at a fixed
//! place.

use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_math::glam::{Mat4, Vec3, camera};
use xrf_renderer_contract::{
  CameraFrame, CameraView, RenderObject, RenderParticleStep, RenderParticles, RenderSceneUpdate,
};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_visual::{EngineSpace, LightSource};

use crate::host::object::world_effect_key::WorldEffectKey;
use crate::host::object::world_host_anchor::WorldHostAnchor;
use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_light::WorldHostLight;
use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_socket::WorldHostSocket;
use crate::host::object::world_host_sustained_effect::WorldHostSustainedEffect;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::spawn::world_model_skeleton::WorldModelSkeleton;
use crate::host::world_scene_source::WorldSceneSource;
use crate::level::animation::skinned_object::SkinnedObject;
use crate::level::effects::anchor_places::AnchorPlaces;
use crate::level::effects::host_effect_player::HostEffectPlayer;
use crate::level::effects::host_effect_systems::HostEffectSystems;
use crate::level::effects::hosted_effects::HostedEffects;
use crate::level::lights::level_lights::LevelLights;
use crate::level::particles::particle_emitter::ParticleEmitter;
use crate::level::particles::particle_simulation::ParticleSimulation;
use crate::tests::fixtures::TestLevelSource;
use crate::tests::level::level_objects::{Streamed, first_person, movable};
use crate::tests::level::particles::fixtures::{SOURCE, flame, simulate, spark};

const FLAME: &str = "weapons\\flame";
const SPARK: &str = "weapons\\spark";

const VISUAL: &str = "crate";

const OBJECT: Vec3 = Vec3::new(0.2, -0.1, -0.4);
const OFFSET: Vec3 = Vec3::new(0.0, 0.05, -0.3);

const KEY: WorldEffectKey = WorldEffectKey {
  group: 1,
  id: 1,
  index: 0,
};

const WAIT: Duration = Duration::from_secs(10);

// Seconds that a particle of the fixtures has moved for when it is drawn.
const AGE: f32 = 0.033;

#[derive(Debug, Default)]
struct SocketFrame {
  particles: RenderParticles,
  light: Option<Vec3>,
  is_light_removed: bool,
}

impl SocketFrame {
  // At an emitter at `place` in renderer space, which moves at `velocity`.
  fn is_burning_at(&self, place: Mat4, velocity: Vec3) -> bool {
    let flame: Vec3 = place.transform_point3(EngineSpace::mirror(Vec3::from(SOURCE)));

    self.particles.particles.len() == 1
      && self.particles.particles[0].velocity.abs_diff_eq(velocity, 1e-4)
      && self.particles.particles[0]
        .position
        .abs_diff_eq(flame + velocity * AGE, 1e-4)
  }
}

struct SocketScene {
  streamed: Streamed,
  source: Arc<dyn WorldSceneSource>,
  simulation: ParticleSimulation,
  lights: LevelLights,
  effects: HostEffectPlayer,
  anchor: WorldHostAnchor,
  sustained: Vec<WorldHostSustainedEffect>,
  is_restart: bool,
  now: Duration,
  step: Duration,
}

impl SocketScene {
  fn start(object: WorldHostObject) -> Self {
    let source: Arc<dyn WorldSceneSource> = Arc::new(TestLevelSource {
      skeletons: HashMap::from([(String::from(VISUAL), TestLevelSource::one_bone_skeleton())]),
      ..TestLevelSource::default()
    });
    let socket: WorldHostSocket = WorldHostSocket {
      object: WorldObjectKey::new(1),
      bone: Arc::from(TestLevelSource::BONE),
      offset: OFFSET,
    };
    let mut streamed: Streamed = Streamed::start(vec![object]);

    streamed.stream_until(|it| it.find(1).standing.is_some());

    let standing: ProxyHandle<RenderObject> = streamed.find(1).standing.expect("the object standing");
    let binds: WorldModelSkeleton = WorldModelSkeleton {
      binds: vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0],
      pairs: vec![(0, 0)],
    };

    streamed.animation.add(
      standing,
      SkinnedObject::new(&binds, &Arc::from(VISUAL), Mat4::from_translation(OBJECT)),
    );

    let started: Instant = Instant::now();

    while streamed.animation.find_bone(standing, &socket.bone, &source).is_none() {
      assert!(started.elapsed() < WAIT, "the skeleton never came");
      std::thread::sleep(Duration::from_millis(2));
    }

    Self {
      streamed,
      source,
      simulation: simulate(XrayEngine::Vanilla, vec![flame(FLAME), spark(SPARK)]),
      lights: LevelLights::new(XrayEngine::Vanilla),
      effects: HostEffectPlayer::new(),
      anchor: WorldHostAnchor::Socket(socket),
      sustained: Vec::new(),
      is_restart: false,
      now: Duration::from_secs(1),
      step: Duration::from_secs(1),
    }
  }

  fn advance(&mut self, camera: CameraFrame, is_starting: bool) -> SocketFrame {
    let mut updates: Vec<RenderSceneUpdate> = Vec::new();
    let flame: WorldHostEffect = WorldHostEffect {
      anchor: self.anchor.clone(),
      particles: Arc::from(FLAME),
      is_following: true,
    };
    let light: WorldHostLight = WorldHostLight {
      key: KEY,
      anchor: self.anchor.clone(),
      source: LightSource::Shot,
      color: Vec3::ONE,
      range: 5.0,
      is_shadowed: false,
    };

    self.now += self.step;
    self.effects.advance(
      &mut updates,
      HostEffectSystems {
        simulation: Some(&mut self.simulation),
        is_particle_drawn: true,
        lights: &mut self.lights,
      },
      HostedEffects {
        is_restart: self.is_restart,
        effects: if is_starting { std::slice::from_ref(&flame) } else { &[] },
        sustained: &self.sustained,
        lights: std::slice::from_ref(&light),
      },
      &mut AnchorPlaces {
        objects: self.streamed.objects.get_wanted(),
        animation: &mut self.streamed.animation,
        source: &self.source,
        camera,
      },
      self.now,
    );

    let mut frame: SocketFrame = SocketFrame::default();
    let everywhere: CameraView =
      CameraView::new_orthographic(Vec3::ZERO, Mat4::IDENTITY, (1_000.0, 1_000.0), -1_000.0, 1_000.0);

    self.simulation.simulate(
      &RenderParticleStep {
        time: self.now,
        eye: camera.position,
        frustums: &[everywhere.get_frustum()],
        is_parallel: false,
      },
      &mut frame.particles,
    );

    for update in updates {
      match update {
        RenderSceneUpdate::SetLight { light, .. } => frame.light = Some(light.position),
        RenderSceneUpdate::RemoveLight(_) => frame.is_light_removed = true,
        _ => panic!("a host's effects post only their lights"),
      }
    }

    frame
  }
}

fn stand(position: Vec3, lens: Option<f32>) -> CameraFrame {
  CameraFrame {
    position,
    view: camera::rh::view::look_to_mat4(position, Vec3::X, Vec3::Y),
    field_of_view: 90.0,
    first_person_field_of_view: lens,
    ..CameraFrame::default()
  }
}

// The renderer draws first-person particles through the lens, so their emitter keeps its true place. A light falls on
// the world, so it is placed where the lens shows the socket. Without the lens neither exists.
#[test]
fn stands_a_first_person_socket_s_effect_truly_and_its_light_where_the_lens_shows_it() {
  let mut scene: SocketScene = SocketScene::start(first_person(1, &Arc::from(VISUAL), None));
  let socket: Mat4 = Mat4::from_translation(OBJECT + OFFSET);
  let (first, second): (CameraFrame, CameraFrame) = (
    stand(Vec3::new(10.0, 2.0, -5.0), Some(60.0)),
    stand(Vec3::new(11.0, 2.0, -4.0), Some(60.0)),
  );
  let frame: SocketFrame = scene.advance(first, true);
  let shown: Vec3 = first.place_first_person(OBJECT + OFFSET).expect("a lens");
  let light: Vec3 = frame.light.expect("the light stood");

  assert!(frame.particles.effects[0].is_first_person);
  assert!(
    frame.is_burning_at(first.view.inverse() * socket, Vec3::ZERO),
    "{frame:?}"
  );
  assert!(light.abs_diff_eq(shown, 1e-5), "{light} against {shown}");
  assert!(
    light.distance((first.view.inverse() * socket).w_axis.truncate()) > 0.1,
    "{light}"
  );

  let frame: SocketFrame = scene.advance(second, false);

  assert!(
    frame.is_burning_at(second.view.inverse() * socket, Vec3::ZERO),
    "it followed: {frame:?}"
  );

  let frame: SocketFrame = scene.advance(stand(second.position, None), true);

  assert!(
    frame.is_burning_at(second.view.inverse() * socket, Vec3::ZERO),
    "neither moved nor joined: {frame:?}"
  );
  assert!(frame.light.is_none() && frame.is_light_removed, "{frame:?}");
}

#[test]
fn stands_a_world_socket_s_effect_and_light_at_one_place_whatever_the_lens() {
  for lens in [None, Some(60.0)] {
    let mut scene: SocketScene = SocketScene::start(movable(1, &Arc::from(VISUAL), 0.0));
    let frame: SocketFrame = scene.advance(stand(Vec3::new(10.0, 2.0, -5.0), lens), true);
    let light: Vec3 = frame.light.expect("the light stood");

    assert!(!frame.particles.effects[0].is_first_person, "{lens:?}");
    assert!(
      frame.is_burning_at(Mat4::from_translation(OBJECT + OFFSET), Vec3::ZERO),
      "{lens:?}: {frame:?}"
    );
    assert!(light.abs_diff_eq(OBJECT + OFFSET, 1e-5), "{lens:?}: {light}");
  }
}

#[test]
fn stands_an_effect_and_light_at_a_fixed_place_without_any_object() {
  let mut scene: SocketScene = SocketScene::start(movable(1, &Arc::from(VISUAL), 0.0));
  let place: Vec3 = Vec3::new(4.0, 1.0, 7.0);

  scene.anchor = WorldHostAnchor::Position(place);

  let frame: SocketFrame = scene.advance(stand(Vec3::ZERO, Some(60.0)), true);

  assert!(
    frame.is_burning_at(Mat4::from_translation(place), Vec3::ZERO),
    "{frame:?}"
  );
  assert_eq!(frame.light, Some(place));

  let frame: SocketFrame = scene.advance(stand(Vec3::X, Some(60.0)), false);

  assert!(
    frame.is_burning_at(Mat4::from_translation(place), Vec3::ZERO),
    "it follows nothing: {frame:?}"
  );
}

fn trail(particles: &str, x: f32) -> WorldHostSustainedEffect {
  WorldHostSustainedEffect {
    key: KEY,
    anchor: WorldHostAnchor::Object {
      object: WorldObjectKey::new(1),
      offset: Mat4::from_translation(Vec3::Z),
    },
    particles: Arc::from(particles),
    velocity: Vec3::new(x, 2.0, 3.0),
  }
}

#[test]
fn moves_a_sustained_effect_with_its_object_and_lets_it_die_out_once_unlisted() {
  let mut scene: SocketScene = SocketScene::start(movable(1, &Arc::from(VISUAL), 6.0));
  let place: Mat4 = scene.streamed.find(1).place.transform * Mat4::from_translation(Vec3::Z);
  let camera: CameraFrame = stand(Vec3::ZERO, None);

  for x in [1.0, 5.0] {
    scene.sustained = vec![trail(FLAME, x)];

    // The first particle leaves before the emitter has its velocity.
    scene.advance(camera, false);

    let frame: SocketFrame = scene.advance(camera, false);

    assert!(frame.is_burning_at(place, Vec3::new(x, 2.0, 3.0)), "{x}: {frame:?}");
  }

  scene.sustained.clear();
  scene.step = Duration::ZERO;

  let frame: SocketFrame = scene.advance(camera, false);

  assert!(
    frame.is_burning_at(place, Vec3::new(5.0, 2.0, 3.0)),
    "its particle lives on where it was: {frame:?}"
  );

  scene.step = Duration::from_secs(1);

  let emitter: ProxyHandle<ParticleEmitter> = ProxyAllocator::new().allocate();

  assert!(scene.advance(camera, false).particles.effects.is_empty(), "it died out");
  assert!(scene.simulation.is_finished(emitter), "the scene's first emitter");

  scene.advance(camera, false);

  assert!(!scene.simulation.is_finished(emitter), "its emitter left");
}

#[test]
fn removes_the_effects_of_before_a_restart_at_once_and_starts_those_listed_with_it() {
  let mut scene: SocketScene = SocketScene::start(movable(1, &Arc::from(VISUAL), 6.0));
  let camera: CameraFrame = stand(Vec3::ZERO, None);

  assert_eq!(scene.advance(camera, true).particles.effects.len(), 1);

  scene.is_restart = true;
  scene.step = Duration::ZERO;

  assert!(
    scene.advance(camera, false).particles.effects.is_empty(),
    "gone with its particles"
  );

  scene.sustained = vec![trail(FLAME, 1.0)];
  scene.step = Duration::from_secs(1);

  assert_eq!(scene.advance(camera, false).particles.effects.len(), 1);
}

#[test]
fn does_not_restart_a_sustained_effect_that_ended_while_listed() {
  let mut scene: SocketScene = SocketScene::start(movable(1, &Arc::from(VISUAL), 6.0));
  let camera: CameraFrame = stand(Vec3::ZERO, None);

  scene.sustained = vec![trail(SPARK, 1.0)];

  scene.step = Duration::ZERO;
  assert_eq!(scene.advance(camera, false).particles.effects.len(), 1, "it starts");

  // It emits for the last time in the frame that ends it.
  scene.step = Duration::from_secs(1);
  scene.advance(camera, false);

  for frame in 0..3 {
    assert!(
      scene.advance(camera, false).particles.effects.is_empty(),
      "it ended, {frame}"
    );
  }

  assert!(
    !scene.simulation.is_finished(ProxyAllocator::new().allocate()),
    "the scene's first emitter left"
  );

  scene.sustained.clear();
  scene.advance(camera, false);
  scene.sustained = vec![trail(SPARK, 1.0)];
  scene.step = Duration::ZERO;

  assert_eq!(
    scene.advance(camera, false).particles.effects.len(),
    1,
    "it is listed anew"
  );
}
