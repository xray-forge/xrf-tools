//! Levels written from a spawn: the graph parted into one for each, and its edges between levels as links.

use std::path::PathBuf;

use uuid::Uuid;
use xray_spawn::{GameVertexId, GraphEdge, GraphLevel, GraphVertex, SpawnPlacedObjects, U32Bytes};
use xrf_error::XrfResult;
use xrf_game_config::ConfigFile;
use xrf_game_graph::{LevelGraph, LevelGraphEdge, LevelGraphVertex};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_testing::GeneratedTree;

use crate::import::definition_import_directory::DefinitionImportDirectory;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;
use crate::import::xray_spawn::XraySpawn;
use crate::level::imported_levels::ImportedLevels;
use crate::level::level_import::LevelImport;
use crate::tests::fixtures::create_spawn;

const SHORE: u8 = 108;
const HILLTOP: u8 = 115;

fn vertex(level_id: u8, x: f32, edges_count: u8) -> GraphVertex {
  GraphVertex {
    level_point: Vector3d::new(x, 1.0, 0.0),
    game_point: Vector3d::new(x + 1000.0, 1.0, 0.0),
    level_id,
    level_vertex_id: 7,
    vertex_type: U32Bytes(1, 2, 3, 4),
    edges_offset: 0,
    level_points_offset: 0,
    edges_count,
    level_points_count: 0,
  }
}

fn edge(to: u32, distance: f32) -> GraphEdge {
  GraphEdge {
    game_vertex_id: GameVertexId(to),
    distance,
  }
}

/// Creates a spawn whose graph joins a vertex on Shore, one on Hilltop and another on Shore, in this order.
fn spawn() -> XraySpawn {
  let level = |id: u8, name: &str| GraphLevel {
    name: String::from(name),
    offset: Vector3d::new(1000.0, 0.0, 0.0),
    id,
    section: String::new(),
    guid: Uuid::nil(),
  };
  let mut spawn: XraySpawn = create_spawn(
    SpawnPlacedObjects {
      levels: vec![level(SHORE, "Shore"), level(HILLTOP, "Hilltop")],
      objects: Vec::new(),
      total: 0,
      skipped: Vec::new(),
    },
    Vec::new(),
  );

  spawn.graph.vertices = vec![vertex(SHORE, 0.0, 1), vertex(HILLTOP, 5.0, 1), vertex(SHORE, 30.0, 2)];
  spawn.graph.edges = vec![edge(2, 31.5), edge(2, 80.0), edge(1, 80.5), edge(0, 31.5)];
  spawn.graph.derive_layout().expect("the test graph lays out");
  spawn
}

fn import(spawn: &XraySpawn) -> XrfResult<XrayDefinitionImport> {
  let system: ConfigFile = ConfigFile::parse("system.ltx", "")?;

  XrayDefinitionImport::read(&system, &XrayConfigFiles::default(), Some(spawn))
}

fn refuse(spawn: &XraySpawn) -> String {
  LevelImport::read_all(spawn, &mut Vec::new())
    .expect_err("refused")
    .to_string()
}

#[test]
fn parts_the_graph_into_one_for_each_level_and_links_between_them() {
  let mut spawn: XraySpawn = spawn();
  let mut notes: Vec<DefinitionImportNote> = Vec::new();

  spawn.graph.vertices[1].game_point.y = 50.0;

  let ImportedLevels { texts, graphs } = LevelImport::read_all(&spawn, &mut notes).expect("the levels import");
  let files: Vec<(String, String)> = texts
    .into_iter()
    .map(DefinitionText::into_file)
    .map(|file| file.expect("the text formats"))
    .map(|file| (file.path, file.text.replace("\r\n", "\n")))
    .collect();

  assert_eq!(
    files,
    [
      (
        String::from("levels/hilltop.ltx"),
        String::from(
          "[level.hilltop]\noffset = 1000, 0, 0\nlinks.1 = { position = [5, 1, 0], level = shore, arrival = [30, 1, 0], \
           distance = 80 }\n"
        )
      ),
      (
        String::from("levels/shore.ltx"),
        String::from(
          "[level.shore]\noffset = 1000, 0, 0\nlinks.1 = { position = [30, 1, 0], level = hilltop, arrival = [5, 1, 0], \
           distance = 80.5 }\n"
        )
      ),
    ]
  );
  assert_eq!(graphs[0].path, "levels/shore.graph");
  assert_eq!(graphs[1].vertices, 1);
  assert_eq!(
    LevelGraph::decode(&graphs[0].bytes).expect("the graph decodes"),
    LevelGraph {
      vertices: [(0.0, 1), (30.0, 0)]
        .map(|(x, to)| LevelGraphVertex {
          position: Vec3::new(x, 1.0, 0.0),
          kind: [1, 2, 3, 4],
          edges: vec![LevelGraphEdge { to, distance: 31.5 }],
        })
        .to_vec(),
    }
  );
  assert_eq!(notes.len(), 1, "{notes:?}");
  assert!(
    notes[0].to_string().contains("level hilltop") && notes[0].to_string().contains("1 vertices off its offset"),
    "{notes:?}"
  );
}

#[test]
fn refuses_a_graph_that_contradicts_itself() {
  let mut off_the_graph: XraySpawn = spawn();
  let mut off_the_table: XraySpawn = spawn();
  let mut on_no_level: XraySpawn = spawn();
  let mut twice: XraySpawn = spawn();

  off_the_graph.graph.edges[0] = edge(9, 1.0);
  off_the_table.graph.edges.pop();
  on_no_level.graph.vertices[0].level_id = 9;
  twice.graph.levels[1].id = SHORE;
  twice.graph.vertices[1].level_id = SHORE;

  assert!(refuse(&off_the_graph).contains("game vertex 0 has an edge to vertex 9"));
  assert!(refuse(&off_the_table).contains("game vertex 2's edges lie off the edge table"));
  assert!(refuse(&on_no_level).contains("game vertex 0 lies on level 9"));
  assert!(refuse(&twice).contains("or two of the id 108"));
}

#[test]
fn stops_at_a_graph_that_the_game_would_refuse() {
  let mut nowhere: XraySpawn = spawn();
  let mut backwards: XraySpawn = spawn();

  nowhere.graph.vertices[0].level_point.x = f32::NAN;
  backwards.graph.edges[0].distance = -1.0;

  assert!(import(&spawn()).is_ok());

  for refused in [nowhere, backwards] {
    let error: String = import(&refused).expect_err("refused").to_string();

    assert!(error.contains("the game would refuse the spawn's graph"), "{error}");
  }
}

#[test]
fn lists_the_files_of_levels_and_sounds_that_the_import_does_not_write() {
  let root: PathBuf = GeneratedTree::fill(
    "definition-import/other-levels",
    &[
      ("levels/marsh.graph", ""),
      ("levels/marsh.ltx", ""),
      ("levels/notes.txt", ""),
      ("levels/shore.graph", ""),
      ("levels/shore.ltx", ""),
      ("levels/marsh/patrols.ltx", ""),
      ("levels/shore/mended.ltx", ""),
      ("sounds/Mended.LTX", ""),
    ],
  )
  .expect("the tree is written");

  assert_eq!(
    DefinitionImportDirectory::new(&root)
      .list_other_files(&import(&spawn()).expect("imported"))
      .expect("listed"),
    [
      "levels/marsh.graph",
      "levels/marsh.ltx",
      "levels/marsh/patrols.ltx",
      "levels/shore/mended.ltx",
      "sounds/Mended.LTX"
    ]
  );
}
