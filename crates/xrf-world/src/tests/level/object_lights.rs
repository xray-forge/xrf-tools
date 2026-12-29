//! Lights of a host's objects: read once, and in the scene for as long as their objects are listed.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{RenderPlacedLight, RenderSceneUpdate};
use xrf_renderer_core::ProxyAllocator;
use xrf_visual::{LightKind, LightVolumetric, ObjectAmbientLight, ObjectLight};

use crate::host::object::world_host_object_light::WorldHostObjectLight;
use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_light::WorldObjectLight;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::streaming::objects::lights::object_lights::ObjectLights;
use crate::tests::fixtures::{TestLevelReads, TestLevelSource};
use crate::tests::test_workers::create_workers;

const WAIT: Duration = Duration::from_secs(10);

pub(super) fn light(range: f32, has_ambient: bool) -> WorldObjectLight {
  WorldObjectLight {
    light: Arc::new(ObjectLight {
      kind: LightKind::Point,
      color: [1.0; 3],
      brightness: 1.0,
      range,
      bone: String::new(),
      animation: String::new(),
      cone: 0.0,
      near: 0.1,
      projector: String::new(),
      is_shadowed: true,
      volumetric: LightVolumetric {
        is_asked: false,
        quality: 1.0,
        intensity: 1.0,
        distance: 1.0,
      },
      ambient: has_ambient.then(|| ObjectAmbientLight {
        bone: String::new(),
        power: 1.0,
        range: 1.0,
        is_shadowed: false,
      }),
    }),
    visual: None,
  }
}

fn at(x: f32) -> Mat4 {
  Mat4::from_translation(Vec3::new(x, 0.0, 0.0))
}

pub(super) fn hosted(key: u64, light: &WorldObjectLight, x: f32) -> WorldHostObjectLight {
  WorldHostObjectLight {
    key: WorldObjectKey::new(key),
    light: light.clone(),
    transform: at(x),
  }
}

#[derive(Debug, Default, PartialEq)]
struct Posts {
  /// Place and range of each light set.
  set: Vec<(Vector3d, f32)>,
  removed: usize,
}

struct Lit {
  lights: ObjectLights,
  handles: ProxyAllocator<RenderPlacedLight>,
  reads: Arc<TestLevelReads>,
}

impl Lit {
  fn start() -> Self {
    let source: TestLevelSource = TestLevelSource::default();
    let reads: Arc<TestLevelReads> = Arc::clone(&source.reads);
    let source: Arc<dyn WorldLevelSource> = Arc::new(source);

    Self {
      lights: ObjectLights::new(&source, &create_workers()),
      handles: ProxyAllocator::new(),
      reads,
    }
  }

  /// Posts until every light asked for was read, and once more.
  fn post(&mut self) -> Posts {
    let started: Instant = Instant::now();
    let mut updates: Vec<RenderSceneUpdate> = Vec::new();

    self.lights.post(&mut updates, &mut self.handles);

    while !self.lights.is_done() {
      assert!(started.elapsed() < WAIT, "the lights were never read");
      std::thread::sleep(Duration::from_millis(1));
    }

    self.lights.post(&mut updates, &mut self.handles);

    let mut posts: Posts = Posts::default();

    for update in updates {
      match update {
        RenderSceneUpdate::SetLight { light, .. } => posts.set.push((light.position, light.range)),
        RenderSceneUpdate::RemoveLight(_) => posts.removed += 1,
        _ => panic!("only lights are posted"),
      }
    }

    posts
      .set
      .sort_by(|(a, _), (b, _)| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));

    posts
  }

  fn count_reads(&self) -> u32 {
    self.reads.object_lights.load(Ordering::SeqCst)
  }
}

#[test]
fn stands_a_light_while_its_object_is_listed_and_moves_it_along() {
  let mut lit: Lit = Lit::start();
  let (lamp, chandelier) = (light(5.0, false), light(7.0, true));

  lit.lights.merge([hosted(1, &lamp, 1.0), hosted(2, &chandelier, 2.0)]);

  assert_eq!(
    lit.post(),
    Posts {
      set: vec![
        (Vector3d::new(1.0, 0.0, 0.0), 5.0),
        (Vector3d::new(2.0, 0.0, 0.0), 7.0),
        (Vector3d::new(2.0, 1.0, 0.0), 7.0),
      ],
      removed: 0,
    }
  );
  assert_eq!(
    lit.post(),
    Posts::default(),
    "a frame that changes nothing posts nothing"
  );

  lit.lights.follow(&WorldHostTransform {
    key: WorldObjectKey::new(1),
    transform: at(4.0),
    is_teleport: false,
  });

  assert_eq!(lit.post().set, [(Vector3d::new(4.0, 0.0, 0.0), 5.0)]);

  lit.lights.merge([hosted(1, &lamp, 4.0)]);

  assert_eq!(
    lit.post(),
    Posts {
      set: Vec::new(),
      removed: 2,
    },
    "both lights of the object gone, and the other left as it stands"
  );
  assert_eq!(lit.count_reads(), 1);
}

#[test]
fn reads_equal_lights_once_and_ahead_of_their_objects() {
  let mut lit: Lit = Lit::start();

  lit.lights.preload(&[light(5.0, false), light(5.0, false)]);

  assert!(!lit.lights.is_done());
  assert_eq!(
    lit.post(),
    Posts::default(),
    "nothing stands before an object is listed"
  );

  lit
    .lights
    .merge([hosted(1, &light(5.0, false), 1.0), hosted(2, &light(5.0, false), 2.0)]);

  assert_eq!(lit.post().set.len(), 2);
  assert_eq!(lit.count_reads(), 1);
}

#[test]
fn reads_its_lights_again_from_a_newer_source_and_replaces_one_that_changes() {
  let mut lit: Lit = Lit::start();
  let newer: TestLevelSource = TestLevelSource::default();
  let reads: Arc<TestLevelReads> = Arc::clone(&newer.reads);

  lit.lights.merge([hosted(1, &light(5.0, false), 1.0)]);
  lit.post();
  lit.lights.reload(&(Arc::new(newer) as Arc<dyn WorldLevelSource>));

  assert_eq!(
    lit.post(),
    Posts {
      set: vec![(Vector3d::new(1.0, 0.0, 0.0), 5.0)],
      removed: 0,
    }
  );
  assert_eq!(reads.object_lights.load(Ordering::SeqCst), 1);

  lit.lights.merge([hosted(1, &light(9.0, false), 1.0)]);

  assert_eq!(
    lit.post(),
    Posts {
      set: vec![(Vector3d::new(1.0, 0.0, 0.0), 9.0)],
      removed: 1,
    }
  );
}
