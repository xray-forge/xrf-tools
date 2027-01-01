//! Places of a host's emitters and lights: at its objects' sockets, in the world and before the eye, and at a fixed
//! place.

use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_math::glam::{Mat4, Vec3, camera};
use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::{CameraFrame, EngineSpace, RenderEmitter, RenderObject, RenderSceneUpdate};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_visual::LightSource;

use crate::host::object::world_effect_key::WorldEffectKey;
use crate::host::object::world_host_anchor::WorldHostAnchor;
use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_light::WorldHostLight;
use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_socket::WorldHostSocket;
use crate::host::object::world_host_sustained_effect::WorldHostSustainedEffect;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::spawn::world_model_skeleton::WorldModelSkeleton;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::skinned_object::SkinnedObject;
use crate::level::effects::anchor_places::AnchorPlaces;
use crate::level::effects::host_effect_player::HostEffectPlayer;
use crate::level::effects::host_effect_systems::HostEffectSystems;
use crate::level::effects::hosted_effects::HostedEffects;
use crate::level::lights::level_lights::LevelLights;
use crate::tests::fixtures::TestLevelSource;
use crate::tests::level::effects::ambient_effects::library;
use crate::tests::level::level_objects::{Streamed, first_person, movable};

const FLAME: &str = "weapons\\flame";

const VISUAL: &str = "crate";

const OBJECT: Vec3 = Vec3::new(0.2, -0.1, -0.4);
const OFFSET: Vec3 = Vec3::new(0.0, 0.05, -0.3);

const KEY: WorldEffectKey = WorldEffectKey {
  group: 1,
  id: 1,
  index: 0,
};

const WAIT: Duration = Duration::from_secs(10);

#[derive(Debug, Default)]
struct SocketPosts {
  added: Option<(Mat4, bool)>,
  moved: Option<Mat4>,
  light: Option<Vec3>,
  is_light_removed: bool,
  velocity: Vec3,
  /// Whether an effect was stopped with its living particles left to die out.
  is_stopped: bool,
  is_emitter_removed: bool,
}

struct SocketScene {
  streamed: Streamed,
  source: Arc<dyn WorldLevelSource>,
  library: ParticleLibrary,
  emitters: ProxyAllocator<RenderEmitter>,
  lights: LevelLights,
  effects: HostEffectPlayer,
  anchor: WorldHostAnchor,
  sustained: Vec<WorldHostSustainedEffect>,
  /// Emitter added last.
  emitter: Option<ProxyHandle<RenderEmitter>>,
  finished: Vec<ProxyHandle<RenderEmitter>>,
  is_restart: bool,
}

impl SocketScene {
  fn start(object: WorldHostObject) -> Self {
    let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource {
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
      library: library(&[FLAME]),
      emitters: ProxyAllocator::new(),
      lights: LevelLights::new(XrayEngine::Vanilla),
      effects: HostEffectPlayer::new(),
      anchor: WorldHostAnchor::Socket(socket),
      sustained: Vec::new(),
      emitter: None,
      finished: Vec::new(),
      is_restart: false,
    }
  }

  fn advance(&mut self, camera: CameraFrame, is_starting: bool) -> SocketPosts {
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

    self.effects.advance(
      &mut updates,
      HostEffectSystems {
        emitters: &mut self.emitters,
        lights: &mut self.lights,
        finished: &self.finished,
        library: Some(&self.library),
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
    );

    let mut posts: SocketPosts = SocketPosts::default();

    self.finished.clear();

    for update in updates {
      match update {
        RenderSceneUpdate::AddEmitter {
          handle,
          transform,
          is_first_person,
          ..
        } => {
          posts.added = Some((EngineSpace::mirror_transform(transform), is_first_person));
          self.emitter = Some(handle);
        }
        RenderSceneUpdate::MoveEmitter {
          transform, velocity, ..
        } => {
          posts.velocity = EngineSpace::mirror(velocity);
          posts.moved = Some(EngineSpace::mirror_transform(transform));
        }
        RenderSceneUpdate::SetLight { light, .. } => posts.light = Some(light.position),
        RenderSceneUpdate::RemoveLight(_) => posts.is_light_removed = true,
        RenderSceneUpdate::StopEffect { is_deferred, .. } => posts.is_stopped = is_deferred,
        RenderSceneUpdate::RemoveEmitter(_) => posts.is_emitter_removed = true,
        _ => {}
      }
    }

    posts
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
  let posts: SocketPosts = scene.advance(first, true);
  let (added, is_first_person): (Mat4, bool) = posts.added.expect("the flame started");
  let shown: Vec3 = first.place_first_person(OBJECT + OFFSET).expect("a lens");
  let light: Vec3 = posts.light.expect("the light stood");

  assert!(is_first_person);
  assert!(added.abs_diff_eq(first.view.inverse() * socket, 1e-5), "{added}");
  assert!(light.abs_diff_eq(shown, 1e-5), "{light} against {shown}");
  assert!(light.distance(added.w_axis.truncate()) > 0.1, "{light} by {added}");

  let moved: Mat4 = scene.advance(second, false).moved.expect("the flame followed");

  assert!(moved.abs_diff_eq(second.view.inverse() * socket, 1e-5), "{moved}");

  let posts: SocketPosts = scene.advance(stand(second.position, None), true);

  assert!(
    posts.added.is_none() && posts.moved.is_none() && posts.light.is_none() && posts.is_light_removed,
    "{posts:?}"
  );
}

#[test]
fn stands_a_world_socket_s_effect_and_light_at_one_place_whatever_the_lens() {
  let mut scene: SocketScene = SocketScene::start(movable(1, &Arc::from(VISUAL), 0.0));

  for lens in [None, Some(60.0)] {
    let posts: SocketPosts = scene.advance(stand(Vec3::new(10.0, 2.0, -5.0), lens), true);
    let (added, is_first_person): (Mat4, bool) = posts.added.expect("the flame started");
    let light: Vec3 = posts.light.expect("the light stood");

    assert!(!is_first_person, "{lens:?}");
    assert!(
      added.abs_diff_eq(Mat4::from_translation(OBJECT + OFFSET), 1e-5),
      "{lens:?}: {added}"
    );
    assert!(light.abs_diff_eq(OBJECT + OFFSET, 1e-5), "{lens:?}: {light}");
  }
}

#[test]
fn stands_an_effect_and_light_at_a_fixed_place_without_any_object() {
  let mut scene: SocketScene = SocketScene::start(movable(1, &Arc::from(VISUAL), 0.0));
  let place: Vec3 = Vec3::new(4.0, 1.0, 7.0);

  scene.anchor = WorldHostAnchor::Position(place);

  let posts: SocketPosts = scene.advance(stand(Vec3::ZERO, Some(60.0)), true);

  assert_eq!(posts.added, Some((Mat4::from_translation(place), false)));
  assert_eq!(posts.light, Some(place));

  let posts: SocketPosts = scene.advance(stand(Vec3::X, Some(60.0)), false);

  assert!(posts.moved.is_none(), "it follows nothing: {posts:?}");
}

fn trail(x: f32) -> WorldHostSustainedEffect {
  WorldHostSustainedEffect {
    key: KEY,
    anchor: WorldHostAnchor::Object {
      object: WorldObjectKey::new(1),
      offset: Mat4::from_translation(Vec3::Z),
    },
    particles: Arc::from(FLAME),
    velocity: Vec3::new(x, 2.0, 3.0),
  }
}

#[test]
fn moves_a_sustained_effect_with_its_object_and_lets_it_die_out_once_unlisted() {
  let mut scene: SocketScene = SocketScene::start(movable(1, &Arc::from(VISUAL), 6.0));
  let place: Mat4 = scene.streamed.find(1).place.transform * Mat4::from_translation(Vec3::Z);
  let camera: CameraFrame = stand(Vec3::ZERO, None);

  scene.sustained = vec![trail(1.0)];

  let posts: SocketPosts = scene.advance(camera, false);

  assert_eq!(posts.added, Some((place, false)));
  assert_eq!((posts.moved, posts.velocity), (Some(place), Vec3::new(1.0, 2.0, 3.0)));

  scene.sustained = vec![trail(5.0)];

  let posts: SocketPosts = scene.advance(camera, false);

  assert!(posts.added.is_none(), "it already plays: {posts:?}");
  assert_eq!(posts.velocity, Vec3::new(5.0, 2.0, 3.0));

  scene.sustained.clear();

  let posts: SocketPosts = scene.advance(camera, false);

  assert!(posts.is_stopped && !posts.is_emitter_removed, "{posts:?}");
  assert!(posts.moved.is_none(), "it stays where it was: {posts:?}");

  scene.finished.extend(scene.emitter);
  assert!(scene.advance(camera, false).is_emitter_removed);
}

#[test]
fn removes_the_effects_of_before_a_restart_at_once_and_starts_those_listed_with_it() {
  let mut scene: SocketScene = SocketScene::start(movable(1, &Arc::from(VISUAL), 6.0));
  let camera: CameraFrame = stand(Vec3::ZERO, None);

  scene.advance(camera, true);
  scene.is_restart = true;

  let posts: SocketPosts = scene.advance(camera, false);

  assert!(posts.is_emitter_removed && !posts.is_stopped, "{posts:?}");
  assert!(posts.added.is_none() && posts.moved.is_none(), "{posts:?}");

  scene.sustained = vec![trail(1.0)];

  let posts: SocketPosts = scene.advance(camera, false);

  assert!(posts.added.is_some() && !posts.is_emitter_removed, "{posts:?}");
}

#[test]
fn does_not_restart_a_sustained_effect_that_ended_while_listed() {
  let mut scene: SocketScene = SocketScene::start(movable(1, &Arc::from(VISUAL), 6.0));
  let camera: CameraFrame = stand(Vec3::ZERO, None);

  scene.sustained = vec![trail(1.0)];
  scene.advance(camera, false);
  scene.finished.extend(scene.emitter);

  assert!(scene.advance(camera, false).is_emitter_removed);

  let posts: SocketPosts = scene.advance(camera, false);

  assert!(posts.added.is_none() && posts.moved.is_none(), "{posts:?}");

  scene.sustained.clear();
  scene.advance(camera, false);
  scene.sustained = vec![trail(1.0)];

  assert!(scene.advance(camera, false).added.is_some(), "it is listed anew");
}
