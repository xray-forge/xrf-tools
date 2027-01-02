//! Render-thread cost of one world frame, over levels built here that each hold one kind of work.
//!
//! Level frames:
//!
//! - **Posed.** 64 creatures with a stalker's 45 bones, each moving and playing a motion, with a weapon attached to a
//!   bone of each.
//! - **Standing.** 2048 hosted objects at rest, about a large level's spawn; the provider reports no change.
//! - **Merged.** The same objects at a new revision every frame.
//! - **Churning.** The same objects, one of them leaving and returning every other frame, so every object is settled
//!   again.
//! - **Orphaned.** The same objects at rest, and one more attached to an object that never appears.
//! - **Playing.** 128 zones and their particles, a quarter of them moved by a motion and an eighth of them campfires.
//! - **Sounding.** 256 static sounds and 128 zones, all looping, sent to an outlet that returns every frame.
//!
//! Viewport frames cover the camera and the weather, a day of 24 keyframes over a level with 8 modifiers:
//!
//! - **Running.** The clock runs at the engine's time factor, so every frame is lit anew.
//! - **Still.** The clock is paused.

use std::hint::black_box;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use xray_animation_envelope::{AnimationEnvelope, AnimationKey, AnimationShape};
use xray_anm::AnmFile;
use xray_ogf::fixtures::OgfSkeletonFixture;
use xray_particles::{
  ParticleEffect, ParticlesEffectsChunk, ParticlesFile, ParticlesGroupsChunk, ParticlesHeaderChunk,
};
use xray_skeleton::fixtures::SkeletonMotionFixture;
use xray_spawn::SpawnId;
use xrf_audio_scene::AudioSceneFrame;
use xrf_bench::{Criterion, bench_main};
use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_environment::{WeatherDescriptor, WeatherModifier};
use xrf_error::{XrfError, XrfResult};
use xrf_job::testing::create_test_pool;
use xrf_material::Material;
use xrf_math::glam::{Mat4, Vec3};
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_particles::{ParticleEngineProfile, ParticleLibrary};
use xrf_renderer_contract::{
  LevelPart, RenderAssetSource, RenderLevelGrass, RenderLevelSource, RenderModel, RenderSceneFeedback,
  RenderSceneFrame, RenderSceneId, RenderSceneUpdate, RenderSky, RenderSkyTextures, RenderViewFrame, RenderViewInput,
  RenderViewOptions, RenderViewportId, RenderWorld, WeatherTextureKind,
};
use xrf_renderer_core::ProxyHandle;
use xrf_skeleton_xray_import::{XrayClipImport, XraySkeletonImport};
use xrf_streaming::LoadWorkers;
use xrf_visual::{
  AnimatedSkeleton, AnimationLibrary, LightDescription, VisualBounds, VisualDescription, VisualDrawRange,
  VisualGeometry, VisualPackage, VisualSubmesh,
};
use xrf_world::{
  World, WorldEventSink, WorldHostAttachment, WorldHostCycle, WorldHostObject, WorldHostTransform, WorldLevelParticles,
  WorldLevelSounds, WorldLevelSource, WorldLevelSpawn, WorldLevelWeather, WorldLevelZones, WorldModelSkeleton,
  WorldObjectFrame, WorldObjectKey, WorldObjectMobility, WorldObjectModel, WorldObjectProvider, WorldObjectRead,
  WorldParticlePlacement, WorldParticleSource, WorldSector, WorldSound, WorldSoundFrame, WorldSoundInfo,
  WorldSoundSink, WorldSpawnModel, WorldSpawnModels, WorldStaticSound, WorldViewportEvent, WorldWeatherControl,
  WorldWeatherPlay, WorldWeatherTransition, WorldZone, WorldZoneSound,
};

/// Posed creatures, and the motions they play.
const CREATURES: u64 = 64;
const MOTIONS: SkeletonMotionFixture = SkeletonMotionFixture::STALKER;

/// Hosted objects at rest, and the visuals they share.
const PROPS: u64 = 2048;
const PROP_VISUALS: u64 = 128;

/// Looping static sounds, and the zones that sound in one level and play particles in another.
const STATIC_SOUNDS: u32 = 256;
const ZONES: u16 = 128;

/// Object motions shared by the moving zones.
const ZONE_MOTIONS: u16 = 8;

/// Keyframes in a day of weather, and the weather modifiers of the level.
const KEYFRAMES: u32 = 24;
const MODIFIERS: u16 = 8;

const STALKER: &str = "actors\\stalker";
const WEAPON: &str = "weapons\\ak74";
const MOTION: &str = "norm_walk_fwd_0";
const HAND: &str = "bip01_bone_20";
const CYCLE: &str = "day";

const VIEWPORT: RenderViewportId = RenderViewportId(1);

/// Time between two frames.
const STEP: Duration = Duration::from_millis(16);

/// Frames played before measuring, so every object stands and every sound is started.
const WARM_FRAMES: usize = 100;

/// Longest wait for a level to be read.
const WAIT: Duration = Duration::from_secs(30);

/// Creates a stalker's skeleton with one motion played on all of it.
fn skeleton() -> AnimatedSkeleton {
  let bones: OgfSkeletonFixture = OgfSkeletonFixture { bones: MOTIONS.bones };
  let library: AnimationLibrary =
    AnimationLibrary::new(XrayClipImport::read_bank(MOTIONS.render_bank([String::from(MOTION)])));

  AnimatedSkeleton::new(
    XraySkeletonImport::read(&bones.render_bones(), &bones.render_binds()).expect("binds pairing with bones"),
    vec![Arc::new(library)],
  )
}

/// Creates a visual without vertices, skinned for the stalker's name; the world passes geometry on without reading it.
fn model(name: &str) -> WorldSpawnModel {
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
  let skeleton: Option<WorldModelSkeleton> = (name == STALKER).then(|| WorldModelSkeleton {
    binds: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.1, 0.0].repeat(MOTIONS.bones),
    pairs: (1..MOTIONS.bones as u16).map(|bone| (bone, (bone - 1) / 2)).collect(),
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
      is_skinned: skeleton.is_some(),
      detail_levels: vec![VisualDrawRange::default()],
      bounds: bounds.clone(),
    }
    .into(),
  };

  WorldSpawnModel {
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
      },
      meshes: vec![Some(Arc::default())],
    },
    materials: Vec::new(),
    skeleton,
  }
}

/// Level without sectors that reads every visual it is asked for and plays `sounds` to an outlet.
#[derive(Default)]
struct Level {
  sounds: WorldLevelSounds,
  zones: Vec<WorldZone>,
  placements: Vec<WorldParticlePlacement>,
  weather: Option<WorldLevelWeather>,
}

impl Level {
  fn none() -> XrfError {
    XrfError::not_found("nothing")
  }
}

impl RenderAssetSource for Level {
  fn get_texture_scope(&self, _reference: &str) -> &str {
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

  fn get_materials(&self) -> &[Material] {
    &[]
  }
}

impl WorldLevelSource for Level {
  fn pack_sector(&self, _: u32) -> XrfResult<WorldSector> {
    Err(Self::none())
  }

  fn read_lights(&self) -> XrfResult<Vec<LightDescription>> {
    Err(Self::none())
  }

  fn read_weather(&self) -> XrfResult<WorldLevelWeather> {
    self.weather.clone().ok_or_else(Self::none)
  }

  fn read_weather_cycle(&self, _: &str) -> XrfResult<Vec<WeatherDescriptor>> {
    Ok((0..KEYFRAMES).map(keyframe).collect())
  }

  fn read_spawn(&self) -> XrfResult<WorldLevelSpawn> {
    Err(Self::none())
  }

  fn read_spawn_models(&self, names: &[String], _: Option<&str>) -> XrfResult<WorldSpawnModels> {
    Ok(WorldSpawnModels {
      models: names.iter().map(|name| model(name)).collect(),
      failures: Vec::new(),
    })
  }

  fn read_grass(&self) -> XrfResult<Option<RenderLevelGrass>> {
    Ok(None)
  }

  fn read_particles(&self) -> XrfResult<Option<WorldLevelParticles>> {
    Ok((!self.placements.is_empty()).then(|| WorldLevelParticles {
      library: particle_library(),
      profile: ParticleEngineProfile::new(XrayEngine::Extended, ParticleEngineProfile::DEFAULT_UPDATE_COEFFICIENT),
      placements: self.placements.clone(),
      sprites: Vec::new(),
      collider: None,
    }))
  }

  fn read_zones(&self) -> XrfResult<WorldLevelZones> {
    Ok(WorldLevelZones {
      engine: XrayEngine::Extended,
      zones: self.zones.clone(),
    })
  }

  fn read_object_motion(&self, _: &str) -> XrfResult<AnmFile> {
    Ok(motion())
  }

  fn read_animations(&self, _: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    Ok(Arc::new(skeleton()))
  }

  fn read_sounds(&self) -> XrfResult<WorldLevelSounds> {
    Ok(self.sounds.clone())
  }

  fn open_sound(&self, _workers: &LoadWorkers) -> Option<Box<dyn WorldSoundSink>> {
    Some(Box::new(Outlet::default()))
  }
}

/// Sound outlet that finishes each frame as soon as it is sent.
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

/// Renderer that holds every requested sky.
struct Skies;

impl RenderSkyTextures for Skies {
  fn request_sky(&mut self, _: &RenderSky) -> bool {
    true
  }

  fn prefetch(&mut self, _: &str, _: WeatherTextureKind) {}
}

/// Event sink that drops every event.
struct Silent;

impl WorldEventSink for Silent {
  fn send(&self, _: WorldViewportEvent) {}
}

/// Way a host's revision advances.
#[derive(Clone, Copy)]
enum Revision {
  Held,
  /// New revision on each read, with the same objects.
  Running,
  /// New revision on each read, with the last object missing from every other one.
  Churning,
}

/// Level host providing its objects each frame, the animated ones moved and playing their motion.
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

    for object in self.objects.iter().filter(|object| object.model.is_animated) {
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
      Revision::Running | Revision::Churning => read,
    };
    let is_last_gone: bool = matches!(self.revision, Revision::Churning) && read.is_multiple_of(2);

    if known == Some(revision) {
      return WorldObjectRead::Unchanged;
    }

    frame.objects.extend(
      self.objects[..self.objects.len() - usize::from(is_last_gone)]
        .iter()
        .cloned(),
    );

    WorldObjectRead::Changed { revision }
  }
}

/// Creates object `key` of `visual` at rest, on a grid two metres apart.
fn hosted(key: u64, visual: &Arc<str>) -> WorldHostObject {
  WorldHostObject {
    key: WorldObjectKey::new(key),
    pick: key as u32,
    model: WorldObjectModel {
      visual: Arc::clone(visual),
      pose: None,
      is_animated: false,
    },
    transform: Mat4::from_translation(Vec3::new((key % 64) as f32 * 2.0, 0.0, (key / 64) as f32 * 2.0)),
    attachment: None,
    bone_visibility: Vec::new(),
    group: None,
    mobility: WorldObjectMobility::Static,
  }
}

/// Creates every creature, then the weapon each one holds.
fn creatures() -> Vec<WorldHostObject> {
  let stalker: Arc<str> = Arc::from(STALKER);
  let weapon: Arc<str> = Arc::from(WEAPON);
  let hand: Arc<str> = Arc::from(HAND);
  let bodies = (0..CREATURES).map(|key| {
    let mut body: WorldHostObject = WorldHostObject {
      mobility: WorldObjectMobility::Movable,
      ..hosted(key, &stalker)
    };
    body.model.is_animated = true;
    body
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

/// Creates every prop, and a weapon held by a creature the host never provides.
fn orphaned() -> Vec<WorldHostObject> {
  let mut objects: Vec<WorldHostObject> = props();

  objects.push(WorldHostObject {
    attachment: Some(WorldHostAttachment {
      parent: WorldObjectKey::new(PROPS + 1),
      bone: Arc::from(HAND),
      is_root_locked: false,
    }),
    ..hosted(PROPS, &Arc::from(WEAPON))
  });
  objects
}

/// Creates a four-second motion that carries a zone along x and back, turning it once.
fn motion() -> AnmFile {
  let envelope = |values: [f32; 3]| AnimationEnvelope {
    keys: values
      .into_iter()
      .zip([0.0, 2.0, 4.0])
      .map(|(value, time)| AnimationKey {
        value,
        time,
        shape: AnimationShape::Linear,
        ..AnimationKey::default()
      })
      .collect(),
    ..AnimationEnvelope::default()
  };

  AnmFile {
    name: String::new(),
    frame_start: 0,
    frame_end: 120,
    fps: AnmFile::DEFAULT_FPS,
    version: AnmFile::CURRENT_VERSION,
    channels: [
      envelope([0.0, 6.0, 0.0]),
      envelope([0.0; 3]),
      envelope([0.0; 3]),
      envelope([0.0, 3.0, 6.0]),
      envelope([0.0; 3]),
      envelope([0.0; 3]),
    ],
  }
}

/// Returns the motion that moves zone `id`, or `None` for a zone at rest.
fn zone_motion(id: u16) -> Option<String> {
  (id % 4 == 1).then(|| format!("zones\\torrid_{}", id / 4 % ZONE_MOTIONS))
}

/// Returns the spawn transform of zone `id`, on a grid eight metres apart.
fn zone_place(id: u16) -> Mat4 {
  Mat4::from_translation(Vec3::new(f32::from(id % 16) * 8.0, 0.0, f32::from(id / 16) * 8.0))
}

fn zones() -> Vec<WorldZone> {
  (0..ZONES)
    .map(|id| WorldZone {
      id: SpawnId(u32::from(id)),
      transform: zone_place(id),
      motion: zone_motion(id),
      center: Vec3::Y,
      radius: 3.0,
    })
    .collect()
}

fn placements() -> Vec<WorldParticlePlacement> {
  (0..ZONES)
    .map(|id| WorldParticlePlacement {
      source: if id % 8 == 0 {
        WorldParticleSource::Campfire {
          id: SpawnId(u32::from(id)),
          idle: String::from("campfires\\idle"),
          disabled: String::from("campfires\\disabled"),
          enabling: String::from("campfires\\enabling"),
        }
      } else {
        WorldParticleSource::Zone {
          id: SpawnId(u32::from(id)),
          idle: format!("anomalies\\idle_{}", id % 8),
        }
      },
      transform: zone_place(id).to_cols_array(),
      motion: zone_motion(id),
    })
    .collect()
}

/// Creates the library of the effects that [`placements`] name, each without particles and playing until it is stopped.
fn particle_library() -> ParticleLibrary {
  let campfire = ["idle", "disabled", "enabling"].map(|name| format!("campfires\\{name}"));
  let zones = (1..8).map(|kind| format!("anomalies\\idle_{kind}"));

  ParticleLibrary::from(ParticlesFile {
    header: ParticlesHeaderChunk { version: 1 },
    effects: ParticlesEffectsChunk {
      effects: campfire
        .into_iter()
        .chain(zones)
        .map(|name| ParticleEffect {
          version: 1,
          name,
          max_particles: 1,
          actions: Vec::new(),
          flags: 1,
          frame: None,
          sprite: None,
          time_limit: None,
          collision: None,
          velocity_scale: None,
          description: None,
          rotation: None,
          editor_data: None,
        })
        .collect(),
    },
    groups: ParticlesGroupsChunk { groups: Vec::new() },
  })
}

/// Creates the day's keyframe at `hour`, with values that differ from every other keyframe's.
fn keyframe(hour: u32) -> WeatherDescriptor {
  let share: f32 = hour as f32 / KEYFRAMES as f32;

  WeatherDescriptor {
    time: hour * 3600,
    sky_texture: format!("sky\\sky_{hour:02}"),
    sky_texture_env: format!("sky\\sky_{hour:02}#small"),
    sky_color: [share; 3],
    sky_rotation: share,
    clouds_texture: format!("sky\\clouds_{hour:02}"),
    clouds_color: [share; 4],
    clouds_rotation: share,
    far_plane: 500.0 + share * 500.0,
    fog_color: [share; 3],
    fog_density: share,
    fog_distance: 400.0 + share * 400.0,
    rain_density: share,
    rain_color: [share; 3],
    wind_speed: share * 100.0,
    wind_direction: share,
    hemi_color: [share; 4],
    sun_color: [share; 3],
    ambient_color: [share; 3],
    ambient: Some(String::from("ambient_day")),
    sun: Some(String::from("sun_day")),
    sun_direction: Some([share, -1.0, 0.0]),
    is_sun_fixed: false,
    sun_azimuth: 0.0,
    sun_shafts_intensity: share,
    water_intensity: share,
    tree_amplitude: share,
    tree_speed: share,
    tree_rotation: share,
    tree_wave: [share; 3],
    thunderbolt_collection: None,
    thunderbolt_period: 0.0,
    thunderbolt_duration: 0.0,
    hemi_vibrance: 1.0,
    hemi_contrast: 1.0,
    wet_surface_factor: 0.0,
    volumetric_intensity_factor: 1.0,
    volumetric_distance_factor: 1.0,
    bloom_threshold: 3.5,
    bloom_exposure: 3.0,
    bloom_sky_intensity: 0.6,
  }
}

fn weather() -> WorldLevelWeather {
  WorldLevelWeather {
    modifiers: (0..MODIFIERS)
      .map(|index| WeatherModifier {
        position: [f32::from(index) * 20.0, 0.0, 0.0],
        radius: 60.0,
        power: 1.0,
        far_plane: 300.0,
        fog_color: [0.5; 3],
        fog_density: 0.5,
        ambient: [0.1; 3],
        sky_color: [0.5; 3],
        hemi_color: [0.5; 3],
        flags: WeatherModifier::ALL,
      })
      .collect(),
    ..WorldLevelWeather::default()
  }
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
        id: SpawnId(u32::from(id)),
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

/// World showing one level, at the last frame drawn.
struct Shown {
  world: World,
  now: Instant,
  options: RenderViewOptions,
}

impl Shown {
  /// Shows `level` with `host`, and plays it until everything it opens with is in place.
  fn open(level: Level, host: Host) -> Self {
    let mut world: World = World::new(LoadWorkers::new(Arc::new(create_test_pool(4))));

    world.attach(VIEWPORT, Box::new(Silent));

    let scene: RenderSceneId = world
      .show_level(VIEWPORT, Some(Arc::new(level)))
      .expect("the viewport is attached");

    world.set_object_provider(VIEWPORT, Arc::new(host));

    let mut shown: Self = Self {
      world,
      now: Instant::now(),
      options: RenderViewOptions::default(),
    };
    let started: Instant = Instant::now();
    let mut warmed: usize = 0;
    let mut posted: Vec<ProxyHandle<RenderModel>> = Vec::new();

    while warmed < WARM_FRAMES {
      assert!(started.elapsed() < WAIT, "the level never opened");

      // In play an object waits until its model's textures are reported uploaded.
      let ready: RenderSceneFeedback = RenderSceneFeedback {
        has_been_ready: true,
        settled_models: std::mem::take(&mut posted),
        ..RenderSceneFeedback::default()
      };
      let frame: RenderSceneFrame = shown.advance(HashMap::from_iter([(scene, ready)]));

      posted.extend(frame.updates.iter().filter_map(|update| match update {
        RenderSceneUpdate::AddModel { handle, .. } => Some(*handle),
        _ => None,
      }));

      if frame.streaming.done.contains(LevelPart::Spawn) {
        warmed += 1;
      }

      // Loader results arrive between frames.
      std::thread::sleep(Duration::from_millis(1));
    }

    shown
  }

  /// Advances the level by one frame.
  fn advance(&mut self, feedback: HashMap<RenderSceneId, RenderSceneFeedback>) -> RenderSceneFrame {
    self.now += STEP;
    self
      .world
      .advance_scenes(self.now, feedback)
      .into_values()
      .next()
      .expect("the level plays")
  }

  /// Shows a level playing a day of weather, and plays it until the view is lit.
  fn open_view(is_paused: bool) -> Self {
    let level: Level = Level {
      weather: Some(weather()),
      ..Level::default()
    };
    let mut shown: Self = Self::open(level, Host::new(Vec::new(), Revision::Held));

    shown.world.play_weather(
      VIEWPORT,
      WorldWeatherPlay::Cycle {
        name: String::from(CYCLE),
      },
      WorldWeatherTransition::Cut,
    );
    shown.world.set_weather_control(
      VIEWPORT,
      WorldWeatherControl {
        is_paused,
        ..WorldWeatherControl::default()
      },
    );

    let started: Instant = Instant::now();

    while shown.advance_view().lighting.fog.is_none() {
      assert!(started.elapsed() < WAIT, "the weather never played");
      std::thread::sleep(Duration::from_millis(1));
    }

    shown
  }

  /// Advances the viewport by one frame.
  fn advance_view(&mut self) -> RenderViewFrame {
    self.now += STEP;
    self.world.advance_view(
      VIEWPORT,
      RenderViewInput {
        now: self.now,
        delta: STEP,
        height: 1080.0,
        options: &self.options,
        skies: &mut Skies,
        sequence: None,
      },
    )
  }
}

/// Counts the objects a frame poses, and the objects it moves.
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
  let mut posed: Shown = Shown::open(Level::default(), Host::new(creatures(), Revision::Held));
  let mut standing: Shown = Shown::open(Level::default(), Host::new(props(), Revision::Held));
  let mut merged: Shown = Shown::open(Level::default(), Host::new(props(), Revision::Running));
  let mut churning: Shown = Shown::open(Level::default(), Host::new(props(), Revision::Churning));
  let mut orphaned: Shown = Shown::open(Level::default(), Host::new(orphaned(), Revision::Held));
  let mut playing: Shown = Shown::open(
    Level {
      zones: zones(),
      placements: placements(),
      ..Level::default()
    },
    Host::new(Vec::new(), Revision::Held),
  );
  let mut sounding: Shown = Shown::open(
    Level {
      sounds: sounds(),
      ..Level::default()
    },
    Host::new(Vec::new(), Revision::Held),
  );
  let creatures: usize = CREATURES as usize;

  assert_eq!(
    count_posed(&posed.advance(HashMap::new())),
    (creatures, creatures * 2),
    "every creature is posed and moved, the weapon it holds with it"
  );
  assert!(
    [&mut standing, &mut merged, &mut orphaned]
      .into_iter()
      .all(|shown| shown.advance(HashMap::new()).updates.is_empty()),
    "nothing at rest is posted"
  );
  assert_eq!(
    playing.advance(HashMap::new()).motion_positions.len(),
    usize::from(ZONE_MOTIONS),
    "every motion of the zones plays"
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
    ("churning", &mut churning),
    ("orphaned", &mut orphaned),
    ("playing", &mut playing),
    ("sounding", &mut sounding),
  ] {
    group.bench_function(name, |bencher| {
      bencher.iter(|| black_box(shown.advance(HashMap::new())));
    });
  }

  group.finish();
}

fn bench_view(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("view");

  for (name, is_paused) in [("running", false), ("still", true)] {
    let mut shown: Shown = Shown::open_view(is_paused);

    group.bench_function(name, |bencher| {
      bencher.iter(|| black_box(shown.advance_view()));
    });
  }

  group.finish();
}

bench_main!(bench_frame, bench_view);
