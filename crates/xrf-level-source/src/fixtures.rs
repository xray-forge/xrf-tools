//! Shared test builders: levels, searches, catalogs and spawned objects.

use std::sync::Arc;

use xray_level::{LevelFile, LevelHeaderChunk, LevelShaderEntry, LevelShadersChunk, LevelVisualsChunk};
use xray_spawn::{
  AlifeObject, AlifeObjectAbstract, AlifeObjectDynamicVisual, AlifeObjectInherited, AlifeObjectItem,
  AlifeObjectItemArtefact, ClsId, GameVertexId, SpawnId, SpawnPacketHeader,
};
use xrf_engine_target::{XrayEngine, XrayEngineResolution};
use xrf_environment::{EnvironmentCatalog, WeatherGraphs};
use xrf_ltx::LtxStandardDialect;
use xrf_material_xray_import::fixtures::FixtureTree;
use xrf_math::Vector3d;
use xrf_vfs::{XrayLookupScope, XrayMountId, XrayRoots, XraySearch, XrayVfs};

use crate::level::{LevelSource, SelectedLevel};

/// Creates a level whose shader table holds exactly `entries`.
pub fn new_level(entries: &[&str]) -> LevelFile {
  LevelFile {
    header: LevelHeaderChunk {
      xrlc_quality: 1,
      xrlc_version: 14,
    },
    glows: None,
    lights: None,
    portals: None,
    sectors: None,
    shaders: Some(LevelShadersChunk {
      entries: entries.iter().map(|raw| LevelShaderEntry::parse(raw)).collect(),
    }),
  }
}

/// Creates the open level `levels\fixture` of `roots`, without geometry, read as the vanilla engine does.
pub fn new_selected_level(roots: XrayRoots) -> SelectedLevel {
  SelectedLevel {
    source: LevelSource::Asset {
      logical_path: String::from("levels\\fixture"),
    },
    roots,
    dialect: Arc::new(LtxStandardDialect),
    engine: XrayEngineResolution::named(XrayEngine::Vanilla),
    level: new_level(&[]),
    visuals: LevelVisualsChunk { visuals: Vec::new() },
    outlines: Vec::new(),
    derived_data: None,
  }
}

/// Mounts `tree` alone as the game's root.
pub fn mount_search(tree: &FixtureTree) -> XraySearch {
  let mut vfs: XrayVfs = XrayVfs::new();
  let id: XrayMountId = vfs.mount_directory("", tree.root()).expect("tree mounts");

  XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]))
}

/// Creates an empty vanilla catalog for a test to fill.
pub fn new_catalog() -> EnvironmentCatalog {
  EnvironmentCatalog {
    ambient_effects: Vec::new(),
    ambients: Vec::new(),
    configs: Vec::new(),
    cycles: Vec::new(),
    effects: Vec::new(),
    engine: XrayEngine::Vanilla,
    findings: Vec::new(),
    graphs: WeatherGraphs::default(),
    level_ambients: Vec::new(),
    sound_channels: Vec::new(),
    sun_table: None,
    suns: Vec::new(),
    thunderbolt_collections: Vec::new(),
    thunderbolt_settings: None,
    thunderbolts: Vec::new(),
  }
}

/// Creates an abstract part with `story_id` and no vertex.
pub fn new_abstract(story_id: u32) -> AlifeObjectAbstract {
  AlifeObjectAbstract {
    game_vertex_id: GameVertexId(0),
    distance: 0.0,
    direct_control: 1,
    level_vertex_id: 0,
    flags: 0,
    custom_data: String::new(),
    story_id,
    spawn_story_id: AlifeObjectAbstract::INVALID_STORY_ID,
  }
}

/// Creates artefact `name` of `section` at `1, 2, 3`, drawn as Medusa.
pub fn new_artefact(name: &str, section: &str) -> AlifeObject {
  new_object(
    name,
    section,
    ClsId::Artefact,
    AlifeObjectInherited::CseAlifeItemArtefact(Box::new(AlifeObjectItemArtefact {
      base: new_item_base("dynamics\\artefacts\\af_medusa"),
    })),
  )
}

/// Creates an intact item drawn as `visual`, with no story id or physics state.
pub fn new_item_base(visual: &str) -> AlifeObjectItem {
  AlifeObjectItem {
    base: AlifeObjectDynamicVisual {
      base: new_abstract(AlifeObjectAbstract::INVALID_STORY_ID),
      visual_name: String::from(visual),
      visual_flags: 0,
    },
    condition: 1.0,
    upgrades: Vec::new(),
    update_state: None,
  }
}

/// Creates spawned object `name` of `section` at `1, 2, 3`.
pub fn new_object(name: &str, section: &str, clsid: ClsId, inherited: AlifeObjectInherited) -> AlifeObject {
  AlifeObject {
    header: SpawnPacketHeader {
      id: u16::MAX,
      net_action: 1,
      section: String::from(section),
      name: String::from(name),
      script_game_id: 0,
      script_rp: 0,
      position: Vector3d::new(1.0, 2.0, 3.0),
      direction: Vector3d::new(0.0, 0.0, 0.0),
      respawn_time: 0,
      parent_id: u16::MAX,
      phantom_id: u16::MAX,
      script_flags: 0,
      version: 128,
      game_type: 0,
      script_version: 12,
      client_data: Vec::new(),
      spawn_id: SpawnId(0),
    },
    clsid,
    inherited,
  }
}
