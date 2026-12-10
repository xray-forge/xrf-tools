//! What one frame of a level's world costs the render thread, over levels made here, each holding one kind of work.
//!
//! - **Posed.** 64 creatures of a stalker's 45 bones, each moved and playing a motion, and a weapon hung from a bone of
//!   each: a crowded scene of the game's simulation.
//! - **Standing.** 2048 hosted objects at rest, about a large level's spawn, its provider answering that nothing
//!   changed.
//! - **Merged.** The same objects at a revision a frame, as a simulation whose objects come and go answers.
//! - **Sounding.** 256 static sounds and 128 zones all looping, sent to an outlet that hands every frame back.

use std::hint::black_box;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use criterion::{Criterion, criterion_group, criterion_main};
use xrf_audio_scene::AudioSceneFrame;
use xrf_collections::HashMap;
use xrf_environment::WeatherDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_job::testing::create_test_pool;
use xrf_material::XraySurfaceDescriptor;
use xrf_math::glam::{Mat4, Vec3};
use xrf_math::{Aabb, Cylinder, Obb, Sphere, Vector3d};
use xrf_ogf::{OgfBone, OgfBoneIkData, OgfJointIkData};
use xrf_renderer_contract::{
  LevelPart, RenderAssetSource, RenderLevelDetails, RenderLevelParticles, RenderLevelSource, RenderLevelSpawn,
  RenderModelSkeleton, RenderSceneFeedback, RenderSceneFrame, RenderSceneId, RenderSceneUpdate, RenderSpawnModel,
  RenderSpawnModels, RenderViewportId, RenderWorkers, RenderWorld,
};
use xrf_skeleton::{
  SkeletonBoneShape, SkeletonBoneShapeKind, SkeletonJointKind, SkeletonJointLimit, SkeletonMotion, SkeletonMotionBank,
  SkeletonMotionDefinition, SkeletonMotionPayload, SkeletonPart, SkeletonPartBone,
};
use xrf_visual::{
  AnimatedSkeleton, AnimationLibrary, LightsDescription, SectorPackage, VisualBounds, VisualDescription,
  VisualDrawRange, VisualGeometry, VisualPackage, VisualSection, VisualSkin, VisualSubmesh,
};
use xrf_world::{
  World, WorldEventSink, WorldHostAttachment, WorldHostCycle, WorldHostObject, WorldHostTransform, WorldLevelSounds,
  WorldLevelSource, WorldLevelWeather, WorldObjectFrame, WorldObjectKey, WorldObjectMobility, WorldObjectProvider,
  WorldObjectRead, WorldSound, WorldSoundFrame, WorldSoundInfo, WorldSoundSink, WorldStaticSound, WorldViewportEvent,
  WorldZoneSound,
};

/// Creatures posed, the bones of each, and the frames of the motion they play.
const CREATURES: u64 = 64;
const BONES: usize = 45;
const MOTION_FRAMES: u32 = 80;

/// Hosted objects at rest, and the visuals they share.
const PROPS: u64 = 2048;
const PROP_VISUALS: u64 = 128;

/// Looping static sounds and zones.
const STATIC_SOUNDS: u32 = 256;
const ZONES: u16 = 128;

const STALKER: &str = "actors\\stalker";
const WEAPON: &str = "weapons\\ak74";
const MOTION: &str = "norm_walk_fwd_0";
const HAND: &str = "bip01_bone_20";

/// The time between two frames.
const STEP: Duration = Duration::from_millis(16);

/// Frames played before measuring, so every object stands and every sound is started.
const WARM_FRAMES: usize = 100;

/// Upper bound for reading a level made here.
const WAIT: Duration = Duration::from_secs(30);

fn bone_name(bone: usize) -> String {
  format!("bip01_bone_{bone:02}")
}

fn empty_obb() -> Obb {
  Obb {
    rotation: [Vector3d::ZERO; 3],
    center: Vector3d::ZERO,
    half_extents: Vector3d::ZERO,
  }
}

/// A bind record carrying nothing but the transform a pose is composed from.
fn bind(bone: usize) -> OgfBoneIkData {
  OgfBoneIkData {
    version: 1,
    game_material: String::from("default"),
    shape: SkeletonBoneShape {
      kind: SkeletonBoneShapeKind::None,
      flags: 0,
      obb: empty_obb(),
      sphere: Sphere {
        center: Vector3d::ZERO,
        radius: 0.0,
      },
      cylinder: Cylinder {
        center: Vector3d::ZERO,
        direction: Vector3d::ZERO,
        height: 0.0,
        radius: 0.0,
      },
    },
    joint: OgfJointIkData {
      kind: SkeletonJointKind::None,
      limits: std::array::from_fn(|_| SkeletonJointLimit {
        min: 0.0,
        max: 0.0,
        spring_factor: 0.0,
        damping_factor: 0.0,
      }),
      spring_factor: 0.0,
      damping_factor: 0.0,
      ik_flags: 0,
      break_force: 0.0,
      break_torque: 0.0,
      friction: Some(0.0),
    },
    bind_rotation: Vector3d::new(0.1 * bone as f32, 0.0, 0.0),
    bind_position: Vector3d::new(0.0, 0.1, 0.0),
    mass: 0.0,
    center_of_mass: Vector3d::ZERO,
  }
}

/// The keys of every bone's run: rotations streaming over a held offset.
fn keys() -> Vec<u8> {
  let mut keys: Vec<u8> = Vec::new();

  for bone in 0..BONES {
    keys.push(0);
    keys.extend_from_slice(&0xDEAD_BEEF_u32.to_le_bytes());

    for frame in 0..MOTION_FRAMES {
      for component in 0..4 {
        let wander: f32 = (frame as f32 * 0.21 + (bone + component) as f32).sin();

        keys.extend_from_slice(&((wander * 30000.0) as i16).to_le_bytes());
      }
    }

    for offset in [0.0_f32, 0.1, 0.0] {
      keys.extend_from_slice(&offset.to_le_bytes());
    }
  }

  keys
}

/// A stalker's skeleton, its bones in a tree, with one motion played on all of them.
fn skeleton() -> AnimatedSkeleton {
  let bones: Vec<OgfBone> = (0..BONES)
    .map(|bone| OgfBone {
      name: bone_name(bone),
      parent: bone
        .checked_sub(1)
        .map_or_else(String::new, |before| bone_name(before / 2)),
      obb: empty_obb(),
    })
    .collect();
  let binds: Vec<OgfBoneIkData> = (0..BONES).map(bind).collect();
  let library: AnimationLibrary = AnimationLibrary::new(SkeletonMotionBank {
    version: SkeletonMotionBank::MAXIMUM_VERSION,
    parts: vec![SkeletonPart {
      name: String::from("default"),
      bones: (0..BONES)
        .map(|bone| SkeletonPartBone {
          name: bone_name(bone),
          run: bone as u32,
        })
        .collect(),
    }],
    motions: vec![SkeletonMotion {
      definition: SkeletonMotionDefinition {
        name: String::from(MOTION),
        flags: 0,
        bone_or_part: 0,
        motion: 0,
        speed: 1.0,
        power: 1.0,
        accrue: 2.0,
        falloff: 2.0,
        marks: Vec::new(),
      },
      payload: SkeletonMotionPayload {
        label: String::from(MOTION),
        count: MOTION_FRAMES,
        keys: keys(),
      },
    }],
  });

  AnimatedSkeleton::new(&bones, &binds, vec![Arc::new(library)]).expect("binds pairing with bones")
}

/// A visual of no vertices, skinned when it is the stalker's: the world hands geometry on without reading it.
fn model(name: &str) -> RenderSpawnModel {
  let bounds: VisualBounds = VisualBounds {
    bounding_box: Aabb {
      min: Vector3d::new(-1.0, -1.0, -1.0),
      max: Vector3d::new(1.0, 1.0, 1.0),
    },
    bounding_sphere: Sphere {
      center: Vector3d::ZERO,
      radius: 1.0,
    },
  };
  let section: VisualSection = VisualSection {
    byte_offset: 0,
    byte_length: 0,
  };
  let skeleton: Option<RenderModelSkeleton> = (name == STALKER).then(|| RenderModelSkeleton {
    binds: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.1, 0.0].repeat(BONES),
    pairs: (1..BONES as u16).map(|bone| (bone, (bone - 1) / 2)).collect(),
  });
  let submesh: VisualSubmesh = VisualSubmesh {
    index: 0,
    model_type: 5,
    model_type_label: String::new(),
    texture_name: None,
    shader_name: None,
    content: VisualGeometry {
      vertex_count: 0,
      index_count: 0,
      positions: section,
      normals: section,
      tangents: section,
      binormals: section,
      uvs: section,
      indices: section,
      skin: skeleton.is_some().then_some(VisualSkin {
        indices: section,
        weights: section,
      }),
      detail_levels: vec![VisualDrawRange::default()],
      clusters: None,
      bounds: bounds.clone(),
    }
    .into(),
  };

  RenderSpawnModel {
    name: name.to_owned(),
    package: VisualPackage {
      description: VisualDescription {
        version: 4,
        model_type: 0,
        model_type_label: String::new(),
        shader_id: 0,
        source_file: None,
        declared_bounds: bounds,
        computed_bounds: None,
        submeshes: vec![submesh],
        bones: Vec::new(),
        motion_refs: Vec::new(),
        embedded_motions: Vec::new(),
        buffer_length: 0,
      },
      buffer: Vec::new(),
    },
    surfaces: Vec::new(),
    skeleton,
  }
}

/// A level without sectors or weather, reading every visual it is asked for and playing `sounds` to an outlet.
struct Level {
  skeleton: Arc<AnimatedSkeleton>,
  sounds: WorldLevelSounds,
}

impl Level {
  fn none() -> XrfError {
    XrfError::not_found("nothing")
  }
}

impl RenderAssetSource for Level {
  fn get_texture_scope(&self) -> &str {
    "bench"
  }

  fn read_texture(&self, _: &str) -> XrfResult<Option<Vec<u8>>> {
    Ok(None)
  }
}

impl RenderLevelSource for Level {
  fn get_sector_count(&self) -> u32 {
    0
  }

  fn get_surfaces(&self) -> &[XraySurfaceDescriptor] {
    &[]
  }
}

impl WorldLevelSource for Level {
  fn pack_sector(&self, _: u32) -> XrfResult<SectorPackage> {
    Err(Self::none())
  }

  fn read_lights(&self) -> XrfResult<LightsDescription> {
    Err(Self::none())
  }

  fn read_weather(&self) -> XrfResult<WorldLevelWeather> {
    Err(Self::none())
  }

  fn read_weather_cycle(&self, _: &str) -> XrfResult<Vec<WeatherDescriptor>> {
    Err(Self::none())
  }

  fn read_spawn(&self) -> XrfResult<RenderLevelSpawn> {
    Err(Self::none())
  }

  fn read_spawn_models(&self, names: &[String], _: Option<&str>) -> XrfResult<RenderSpawnModels> {
    Ok(RenderSpawnModels {
      models: names.iter().map(|name| model(name)).collect(),
      lighting: Vec::new(),
      failures: Vec::new(),
    })
  }

  fn read_details(&self) -> XrfResult<Option<RenderLevelDetails>> {
    Ok(None)
  }

  fn read_particles(&self) -> XrfResult<Option<RenderLevelParticles>> {
    Ok(None)
  }

  fn read_animations(&self, _: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    Ok(Arc::clone(&self.skeleton))
  }

  fn read_sounds(&self) -> XrfResult<WorldLevelSounds> {
    Ok(self.sounds.clone())
  }

  fn open_sound(&self) -> Option<Box<dyn WorldSoundSink>> {
    Some(Box::new(Outlet::default()))
  }
}

/// An outlet done with each frame as soon as it is sent.
#[derive(Default)]
struct Outlet {
  spent: Vec<WorldSoundFrame>,
}

impl WorldSoundSink for Outlet {
  fn send(&mut self, frame: WorldSoundFrame) {
    self.spent.push(frame);
  }

  fn take_spent(&mut self) -> Option<Box<AudioSceneFrame>> {
    self.spent.pop().map(|frame| frame.sound)
  }
}

/// A viewport's world events sent nowhere.
struct Silent;

impl WorldEventSink for Silent {
  fn send(&self, _: WorldViewportEvent) {}
}

/// How a host's revision runs.
#[derive(Clone, Copy)]
enum Revision {
  Held,
  /// A new one each read, though the objects stay the same.
  Running,
}

/// What a level's host answers each frame: its objects, the animated ones moved and playing their motion.
struct Host {
  objects: Vec<WorldHostObject>,
  motion: Arc<str>,
  revision: Revision,
  reads: AtomicU64,
}

impl Host {
  fn new(objects: Vec<WorldHostObject>, revision: Revision) -> Self {
    Self {
      objects,
      motion: Arc::from(MOTION),
      revision,
      reads: AtomicU64::new(0),
    }
  }
}

impl WorldObjectProvider for Host {
  fn read(&self, _: Instant, known: Option<u64>, frame: &mut WorldObjectFrame) -> WorldObjectRead {
    let read: u64 = self.reads.fetch_add(1, Ordering::Relaxed);
    let sway: Mat4 = Mat4::from_translation(Vec3::new((read as f32 * 0.01).sin(), 0.0, 0.0));

    for object in self.objects.iter().filter(|object| object.is_animated) {
      frame.transforms.push(WorldHostTransform {
        key: object.key,
        transform: sway * object.transform,
        is_teleport: false,
      });
      frame.cycles.push(WorldHostCycle {
        key: object.key,
        motion: Arc::clone(&self.motion),
        fallback: None,
        rate: 1.0,
        play: 0,
      });
    }

    let revision: u64 = match self.revision {
      Revision::Held => 0,
      Revision::Running => read,
    };

    if known == Some(revision) {
      return WorldObjectRead::Unchanged;
    }

    frame.objects.extend(self.objects.iter().cloned());

    WorldObjectRead::Changed { revision }
  }
}

/// Object `key` of `visual` at rest, on a grid two metres apart.
fn hosted(key: u64, visual: &Arc<str>) -> WorldHostObject {
  WorldHostObject {
    key: WorldObjectKey::new(key),
    pick: key as u32,
    visual: Arc::clone(visual),
    pose: None,
    is_animated: false,
    transform: Mat4::from_translation(Vec3::new((key % 64) as f32 * 2.0, 0.0, (key / 64) as f32 * 2.0)),
    attachment: None,
    bone_visibility: Vec::new(),
    group: None,
    mobility: WorldObjectMobility::Static,
  }
}

/// Every creature, then the weapon each holds.
fn creatures() -> Vec<WorldHostObject> {
  let stalker: Arc<str> = Arc::from(STALKER);
  let weapon: Arc<str> = Arc::from(WEAPON);
  let hand: Arc<str> = Arc::from(HAND);
  let bodies = (0..CREATURES).map(|key| WorldHostObject {
    is_animated: true,
    mobility: WorldObjectMobility::Movable,
    ..hosted(key, &stalker)
  });
  let held = (0..CREATURES).map(|key| WorldHostObject {
    mobility: WorldObjectMobility::Movable,
    attachment: Some(WorldHostAttachment {
      parent: WorldObjectKey::new(key),
      bone: Arc::clone(&hand),
      is_root_locked: false,
    }),
    ..hosted(CREATURES + key, &weapon)
  });

  bodies.chain(held).collect()
}

fn props() -> Vec<WorldHostObject> {
  let visuals: Vec<Arc<str>> = (0..PROP_VISUALS)
    .map(|visual| Arc::from(format!("dynamics\\box\\box_{visual:03}")))
    .collect();

  (0..PROPS)
    .map(|key| hosted(key, &visuals[(key % PROP_VISUALS) as usize]))
    .collect()
}

fn sounds() -> WorldLevelSounds {
  let sound = |index: u32| WorldSound::new(&format!("ambient\\loop_{index:03}"), Some(WorldSoundInfo::default()));

  WorldLevelSounds {
    statics: (0..STATIC_SOUNDS)
      .map(|index| WorldStaticSound {
        sound: sound(index % 32),
        object: Some(index),
        position: [(index % 16) as f32 * 8.0, 1.0, (index / 16) as f32 * 8.0],
        volume: 1.0,
        frequency: 1.0,
        active: [0, 0],
        play: [0, 0],
        pause: [0, 0],
      })
      .collect(),
    zones: (0..ZONES)
      .map(|id| WorldZoneSound {
        id,
        object: Some(STATIC_SOUNDS + u32::from(id)),
        position: [f32::from(id % 16) * 8.0, 0.0, f32::from(id / 16) * -8.0],
        idle: Some(sound(32 + u32::from(id % 8))),
        is_campfire: id % 8 == 0,
        disabled: None,
        motion: None,
      })
      .collect(),
    ..WorldLevelSounds::default()
  }
}

/// A world showing one level, at the frame it last drew.
struct Shown {
  world: World,
  now: Instant,
}

impl Shown {
  /// Shows a level of `sounds` whose host is `host`, played until everything it opens with stands.
  fn open(sounds: WorldLevelSounds, host: Host) -> Self {
    let viewport: RenderViewportId = RenderViewportId(1);
    let mut world: World = World::new(RenderWorkers::new(Arc::new(create_test_pool(4))));

    world.attach(viewport, Box::new(Silent));

    let scene: RenderSceneId = world
      .show_level(
        viewport,
        Some(Arc::new(Level {
          skeleton: Arc::new(skeleton()),
          sounds,
        })),
      )
      .expect("the viewport is attached");

    world.set_object_provider(viewport, Arc::new(host));

    let mut shown: Self = Self {
      world,
      now: Instant::now(),
    };
    let started: Instant = Instant::now();
    let mut warmed: usize = 0;

    while warmed < WARM_FRAMES {
      assert!(started.elapsed() < WAIT, "the level never opened");

      let ready: RenderSceneFeedback = RenderSceneFeedback {
        has_stood_ready: true,
        ..RenderSceneFeedback::default()
      };
      let frame: RenderSceneFrame = shown.advance(HashMap::from_iter([(scene, ready)]));

      if frame.streaming.done.contains(LevelPart::Spawn) {
        warmed += 1;
      }

      // What its loaders read lands between the frames.
      std::thread::sleep(Duration::from_millis(1));
    }

    shown
  }

  /// The level's next frame.
  fn advance(&mut self, feedback: HashMap<RenderSceneId, RenderSceneFeedback>) -> RenderSceneFrame {
    self.now += STEP;
    self
      .world
      .advance_scenes(self.now, feedback)
      .into_values()
      .next()
      .expect("the level plays")
  }
}

/// How many objects a frame poses, and how many it moves.
fn count_posed(frame: &RenderSceneFrame) -> (usize, usize) {
  frame
    .updates
    .iter()
    .fold((0, 0), |(posed, moved), update| match update {
      RenderSceneUpdate::PoseObject { .. } => (posed + 1, moved),
      RenderSceneUpdate::UpdateTransforms(updates) => (posed, moved + updates.len()),
      _ => (posed, moved),
    })
}

fn bench_frame(criterion: &mut Criterion) {
  let mut posed: Shown = Shown::open(WorldLevelSounds::default(), Host::new(creatures(), Revision::Held));
  let mut standing: Shown = Shown::open(WorldLevelSounds::default(), Host::new(props(), Revision::Held));
  let mut merged: Shown = Shown::open(WorldLevelSounds::default(), Host::new(props(), Revision::Running));
  let mut sounding: Shown = Shown::open(sounds(), Host::new(Vec::new(), Revision::Held));
  let creatures: usize = CREATURES as usize;

  assert_eq!(
    count_posed(&posed.advance(HashMap::new())),
    (creatures, creatures * 2),
    "every creature is posed and moved, the weapon it holds with it"
  );
  assert!(
    standing.advance(HashMap::new()).updates.is_empty() && merged.advance(HashMap::new()).updates.is_empty(),
    "nothing at rest is posted"
  );
  assert_eq!(
    sounding.advance(HashMap::new()).sounding.len(),
    STATIC_SOUNDS as usize + usize::from(ZONES),
    "every sound plays"
  );

  let mut group = criterion.benchmark_group("frame");

  for (name, shown) in [
    ("posed", &mut posed),
    ("standing", &mut standing),
    ("merged", &mut merged),
    ("sounding", &mut sounding),
  ] {
    group.bench_function(name, |bencher| {
      bencher.iter(|| black_box(shown.advance(HashMap::new())));
    });
  }

  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_frame
}
criterion_main!(benches);
