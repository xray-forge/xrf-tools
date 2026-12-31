//! Places of a host's emitters and lights: at its objects' sockets, in the world and before the eye, and at a fixed
//! place.

use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_math::glam::{Mat4, Vec3, camera};
use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::{
  CameraFrame, EngineSpace, RenderEmitter, RenderModelSkeleton, RenderObject, RenderPlacedLight, RenderSceneUpdate,
};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_visual::LightSource;

use crate::host::object::world_host_anchor::WorldHostAnchor;
use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_light::WorldHostLight;
use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_socket::WorldHostSocket;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::skinned_object::SkinnedObject;
use crate::level::effects::anchor_places::AnchorPlaces;
use crate::level::effects::host_effect_player::HostEffectPlayer;
use crate::level::effects::host_effect_systems::HostEffectSystems;
use crate::level::effects::hosted_effects::HostedEffects;
use crate::tests::fixtures::TestLevelSource;
use crate::tests::level::effects::ambient_effects::library;
use crate::tests::level::level_objects::{Streamed, first_person, movable};

const FLAME: &str = "weapons\\flame";

const VISUAL: &str = "crate";

const OBJECT: Vec3 = Vec3::new(0.2, -0.1, -0.4);
const OFFSET: Vec3 = Vec3::new(0.0, 0.05, -0.3);

const WAIT: Duration = Duration::from_secs(10);

#[derive(Debug, Default)]
struct SocketPosts {
  added: Option<(Mat4, bool)>,
  moved: Option<Mat4>,
  light: Option<Vec3>,
  is_light_removed: bool,
}

struct SocketScene {
  streamed: Streamed,
  source: Arc<dyn WorldLevelSource>,
  library: ParticleLibrary,
  emitters: ProxyAllocator<RenderEmitter>,
  light_handles: ProxyAllocator<RenderPlacedLight>,
  effects: HostEffectPlayer,
  anchor: WorldHostAnchor,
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
    let binds: RenderModelSkeleton = RenderModelSkeleton {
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
      light_handles: ProxyAllocator::new(),
      effects: HostEffectPlayer::new(),
      anchor: WorldHostAnchor::Socket(socket),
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
      key: 1,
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
        light_handles: &mut self.light_handles,
        finished: &[],
        library: Some(&self.library),
      },
      HostedEffects {
        effects: if is_starting { std::slice::from_ref(&flame) } else { &[] },
        lights: std::slice::from_ref(&light),
      },
      &mut AnchorPlaces {
        objects: &self.streamed.objects,
        animation: &mut self.streamed.animation,
        source: &self.source,
        camera,
      },
    );

    let mut posts: SocketPosts = SocketPosts::default();

    for update in updates {
      match update {
        RenderSceneUpdate::AddEmitter {
          transform,
          is_first_person,
          ..
        } => posts.added = Some((EngineSpace::mirror_transform(transform), is_first_person)),
        RenderSceneUpdate::MoveEmitter { transform, .. } => {
          posts.moved = Some(EngineSpace::mirror_transform(transform));
        }
        RenderSceneUpdate::SetLight { light, .. } => posts.light = Some(Vec3::from(light.position)),
        RenderSceneUpdate::RemoveLight(_) => posts.is_light_removed = true,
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
