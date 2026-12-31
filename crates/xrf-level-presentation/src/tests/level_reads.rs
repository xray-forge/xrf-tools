//! Every level read run over an in-memory level, using exactly the parts it declares.

use std::path::PathBuf;
use std::sync::Arc;

use xray_level::{LevelFile, LevelSector, LevelSectorsChunk, LevelVisualsChunk};
use xray_particles::{ParticlesEffectsChunk, ParticlesFile, ParticlesGroupsChunk, ParticlesHeaderChunk};
use xrf_audio::{AudioEngineParts, AudioEngineSettings, AudioEvent, AudioServer};
use xrf_collections::{HashMap, HashSet};
use xrf_engine_target::{XrayEngine, XrayEngineResolution};
use xrf_environment::{LevelWeather, WeatherGraphs};
use xrf_level_source::fixtures::{new_catalog, new_level};
use xrf_level_source::{
  LevelEnvironment, LevelEnvironmentPart, LevelSectionsPart, LevelSource, LevelSpawn, LevelSpawnPart,
  LevelSurfacesPart, LevelTexturesPart, SelectedLevel,
};
use xrf_ltx::{Ltx, LtxStandardDialect};
use xrf_math::Vector3d;
use xrf_renderer_contract::RenderLevelHelpers;
use xrf_session::{SessionId, SessionPartId, SessionParts, SessionSnapshot};
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayInputRecord, XrayMountMode, XrayRoots, XrayVfs, XrayVfsHost};
use xrf_visual::{LightDescription, LightKind, LightVolumetric, ObjectLight};
use xrf_world::{WorldLevelRead, WorldLevelSounds, WorldLevelSource, WorldObjectLight};

use crate::render::{LevelAudio, LevelRenderSource};

fn silent_server() -> AudioServer {
  let AudioEngineParts { engine, .. } = AudioEngineParts::new(AudioEngineSettings::default());

  AudioServer::start_on(engine, None, |_: AudioEvent| {}).expect("the audio control starts")
}

/// Opens a level under a root of its own, named `name`, since tests run side by side.
///
/// Shared parts are held as values and the root holds only an empty particle library, so every other part fails to
/// read.
fn open_level(name: &str) -> LevelRenderSource {
  let root: PathBuf = GeneratedResources::create_dir(&format!("level_reads/{name}")).expect("the root is created");
  let library: ParticlesFile = ParticlesFile {
    header: ParticlesHeaderChunk { version: 1 },
    effects: ParticlesEffectsChunk::default(),
    groups: ParticlesGroupsChunk::default(),
  };

  library
    .write_to_path(&root.join(ParticlesFile::FILE_NAME))
    .expect("the particle library is written");

  let mut level: LevelFile = new_level(&[]);

  level.sectors = Some(LevelSectorsChunk {
    sectors: vec![LevelSector {
      portals: Vec::new(),
      root: 0,
    }],
  });

  let selected: SelectedLevel = SelectedLevel {
    source: LevelSource::Asset {
      logical_path: String::from("levels\\fixture"),
    },
    roots: XrayRoots::one(root, XrayMountMode::Directory),
    dialect: Arc::new(LtxStandardDialect),
    engine: XrayEngineResolution::named(XrayEngine::Vanilla),
    level,
    visuals: LevelVisualsChunk { visuals: Vec::new() },
    outlines: Vec::new(),
    derived_data: None,
  };
  let mut snapshot: SessionSnapshot<SelectedLevel> = SessionSnapshot::new(SessionId::generate(), selected);

  snapshot.parts = SessionParts::new()
    .with::<LevelSpawnPart>(
      Ok(Arc::new(LevelSpawn {
        arrivals: Vec::new(),
        objects: Vec::new(),
        releases: HashMap::new(),
      })),
      XrayInputRecord::new(),
    )
    .with::<LevelSectionsPart>(Ok(Arc::new(Ltx::default())), XrayInputRecord::new())
    .with::<LevelEnvironmentPart>(
      Ok(Arc::new(LevelEnvironment {
        catalog: Arc::new(new_catalog()),
        weather: LevelWeather::resolve("fixture", "default", &WeatherGraphs::default()),
      })),
      XrayInputRecord::new(),
    )
    .with::<LevelSurfacesPart>(Arc::new(Vec::new()), XrayInputRecord::new())
    .with::<LevelTexturesPart>(Arc::new(Vec::new()), XrayInputRecord::new());

  LevelRenderSource::new(
    Arc::new(snapshot),
    Arc::new(XrayVfsHost::new(XrayVfs::new())),
    LevelAudio::new(silent_server()),
  )
}

fn run(source: &LevelRenderSource, read: WorldLevelRead) {
  let names: [String; 1] = [String::from("fixture")];

  match read {
    WorldLevelRead::Sectors => drop(source.pack_sector(0)),
    WorldLevelRead::Lights => drop(source.read_lights()),
    WorldLevelRead::Weather => {
      drop(source.read_weather());
      drop(source.read_weather_cycle("fixture"));
    }
    WorldLevelRead::Spawn => drop(source.read_spawn()),
    WorldLevelRead::Helpers => drop(source.read_helpers()),
    WorldLevelRead::Models => {
      drop(source.read_spawn_models(&names, None));
      drop(source.read_skinned_models(&names));
      drop(source.read_visual_bounds("fixture"));
    }
    WorldLevelRead::Details => drop(source.read_details()),
    WorldLevelRead::AiMap => drop(source.read_ai_map()),
    WorldLevelRead::Particles => drop(source.read_particles()),
    WorldLevelRead::Zones => drop(source.read_zones()),
    WorldLevelRead::Hemi => drop(source.read_hemi()),
    WorldLevelRead::Animations => drop(source.read_animations("fixture")),
    WorldLevelRead::ObjectMotions => drop(source.read_object_motion("fixture")),
    WorldLevelRead::Sounds => {
      drop(source.read_sounds());
      drop(source.read_sound("fixture"));
    }
  }
}

#[test]
fn each_read_asks_for_every_part_it_declares_and_no_other() {
  let source: LevelRenderSource = open_level("declared_parts");

  for read in WorldLevelRead::ALL {
    run(&source, read);

    let requested: HashSet<SessionPartId> = source
      .get_level()
      .parts
      .take_requested()
      .into_iter()
      .filter(|request| request.reader == read.get_name())
      .map(|request| request.part)
      .collect();
    let declared: HashSet<SessionPartId> = LevelRenderSource::list_dependencies(read).iter().copied().collect();
    let missed: Vec<&str> = declared.difference(&requested).map(|part| part.get_name()).collect();

    assert!(
      missed.is_empty(),
      "the {} read never asked for {missed:?}",
      read.get_name()
    );
  }
}

#[test]
fn leaves_the_ai_map_unread_when_asked_to() {
  let source: LevelRenderSource = open_level("unread_ai_map");

  // No AI map is this short, so a read of it fails.
  GeneratedResources::write("level_reads/unread_ai_map/levels/fixture/level.ai", [1]).expect("the map is written");

  assert!(source.read_ai_map().is_err());
  assert!(
    source
      .without_ai_map()
      .read_ai_map()
      .expect("nothing is read")
      .is_none()
  );
}

#[test]
fn leaves_the_helpers_unread_when_asked_to() {
  let source: LevelRenderSource = open_level("unread_helpers").without_helpers();

  assert_eq!(
    source.read_helpers().expect("nothing is read"),
    RenderLevelHelpers::default()
  );
  assert!(source.get_level().parts.take_requested().is_empty());
}

#[test]
fn a_silent_source_reads_no_sounds() {
  let audible: LevelRenderSource = open_level("silent");
  let silent: LevelRenderSource = LevelRenderSource::new_silent(
    Arc::clone(audible.get_level()),
    Arc::new(XrayVfsHost::new(XrayVfs::new())),
  );

  assert_eq!(
    silent.read_sounds().expect("nothing is read"),
    WorldLevelSounds::default()
  );
  assert!(silent.get_level().parts.take_requested().is_empty());
}

#[test]
fn reads_the_light_of_an_object_in_the_object_s_own_space() {
  let lamp: ObjectLight = ObjectLight {
    kind: LightKind::Point,
    color: [1.0; 3],
    brightness: 1.0,
    range: 5.0,
    bone: String::new(),
    animation: String::new(),
    cone: 0.0,
    near: 0.1,
    projector: String::new(),
    is_shadowed: false,
    volumetric: LightVolumetric {
      is_asked: false,
      quality: 1.0,
      intensity: 1.0,
      distance: 1.0,
    },
    ambient: None,
  };
  let lights: Vec<Vec<LightDescription>> = open_level("object_lights")
    .read_object_lights(&[
      WorldObjectLight {
        light: Arc::new(lamp.clone()),
        visual: None,
      },
      // Its visual is not in the level's files, so it is at its object's place.
      WorldObjectLight {
        light: Arc::new(ObjectLight {
          bone: String::from("bone_lamp"),
          ..lamp
        }),
        visual: Some(Arc::from("lamp")),
      },
    ])
    .expect("the lights");

  assert_eq!(lights.len(), 2);

  for lights in lights {
    assert_eq!(lights.len(), 1);
    assert_eq!((lights[0].position, lights[0].range), (Vector3d::ZERO, 5.0));
  }
}
