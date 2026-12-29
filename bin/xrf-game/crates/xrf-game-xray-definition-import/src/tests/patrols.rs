//! Patrols written from a spawn: what the spawn says of each point, and notes of what is left out.

use uuid::Uuid;
use xray_spawn::{
  GameVertexId, GraphLevel, GraphVertex, Patrol, PatrolLink, PatrolPoint, SpawnPlacedObjects, U32Bytes,
};
use xrf_math::Vector3d;

use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::xray_spawn::XraySpawn;
use crate::patrol::patrol_import::PatrolImport;
use crate::tests::fixtures::create_spawn;

fn point(name: &str, x: f32, vertex: u32) -> PatrolPoint {
  PatrolPoint {
    name: String::from(name),
    position: Vector3d::new(x, 2.0, -0.0),
    flags: 0,
    level_vertex_id: 40,
    game_vertex_id: GameVertexId(vertex),
  }
}

/// Creates a point above no ground, whose vertex is one of another level.
fn in_the_air(x: f32) -> PatrolPoint {
  PatrolPoint {
    level_vertex_id: u32::MAX,
    ..point("wp00", x, 1)
  }
}

fn patrol(name: &str, points: Vec<PatrolPoint>, links: &[(u32, &[(u32, f32)])]) -> Patrol {
  Patrol {
    name: String::from(name),
    points,
    links: links
      .iter()
      .map(|(index, links)| PatrolLink {
        index: *index,
        links: links.to_vec(),
      })
      .collect(),
  }
}

/// Imports `patrols` of a spawn with vertex 0 on the level Shore and vertex 1 on Hilltop. Returns the path and the text
/// of each file, and the notes.
fn import(patrols: Vec<Patrol>) -> (Vec<(String, String)>, Vec<String>) {
  let level = |id: u8, name: &str| GraphLevel {
    name: String::from(name),
    offset: Vector3d::ZERO,
    id,
    section: String::new(),
    guid: Uuid::nil(),
  };
  let vertex = |level_id: u8| GraphVertex {
    level_point: Vector3d::ZERO,
    game_point: Vector3d::ZERO,
    level_id,
    level_vertex_id: 0,
    vertex_type: U32Bytes(0, 0, 0, 0),
    edges_offset: 0,
    level_points_offset: 0,
    edges_count: 0,
    level_points_count: 0,
  };
  let mut spawn: XraySpawn = create_spawn(
    SpawnPlacedObjects {
      levels: vec![level(108, "Shore"), level(115, "Hilltop")],
      objects: Vec::new(),
      total: 0,
      skipped: Vec::new(),
    },
    patrols,
  );
  let mut notes: Vec<DefinitionImportNote> = Vec::new();

  spawn.graph.vertices = vec![vertex(108), vertex(115)];

  let files: Vec<(String, String)> = PatrolImport::read_all(&spawn, &mut notes)
    .into_iter()
    .map(DefinitionText::into_file)
    .map(|file| file.expect("the text formats"))
    .map(|file| (file.path, file.text.replace("\r\n", "\n")))
    .collect();

  (files, notes.iter().map(ToString::to_string).collect())
}

#[test]
fn writes_each_patrol_into_the_file_of_its_level() {
  let (files, notes) = import(vec![
    patrol(
      "camp_walk",
      vec![
        in_the_air(1.0),
        PatrolPoint {
          flags: 0b101,
          ..point("wp01|a=guard", 5.5, 0)
        },
        point("wp02", 9.0, 0),
      ],
      &[(0, &[(1, 1.0), (2, 1.0)]), (2, &[(0, 1.0), (1, 0.25)])],
    ),
    patrol("top", vec![point("wp00", 3.0, 1)], &[]),
  ]);

  assert_eq!(
    files,
    [
      (
        String::from("levels/hilltop/patrols.ltx"),
        String::from("[patrol.hilltop.top]\npoints.1.position = 3, 2, 0\n")
      ),
      (
        String::from("levels/shore/patrols.ltx"),
        String::from(
          "[patrol.shore.camp_walk]\npoints.1 = { position = [1, 2, 0], links = [2, 3] }\npoints.2 = { position = [5.5, \
           2, 0], name = wp01|a=guard, flags = [0, 2] }\npoints.3 = { position = [9, 2, 0], links = [1, 2], link_weights = \
           [1, 0.25] }\n"
        )
      ),
    ]
  );
  assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn puts_a_patrol_above_no_ground_on_the_level_that_its_name_shares_with_others() {
  let on = |name: &str, vertex: u32| patrol(name, vec![point("wp00", 1.0, vertex)], &[]);
  let in_the_air = |name: &str| patrol(name, vec![in_the_air(5.0)], &[]);
  let (files, notes) = import(vec![
    in_the_air("top_heli"),
    in_the_air("way_heli"),
    on("top_walk", 1),
    on("way_one", 0),
    on("way_two", 1),
  ]);

  assert!(
    files[0]
      .1
      .starts_with("[patrol.hilltop.top_heli]\npoints.1.position = 5, 2, 0"),
    "{files:?}"
  );
  assert_eq!(
    notes,
    [
      "[patrol top_heli]: stands on no ground, so it is put on 'hilltop', as every other patrol named top_* is",
      "[patrol way_heli]: is left out: it stands on no ground, and its name tells no level",
    ]
  );
}

#[test]
fn leaves_out_only_the_patrols_that_the_game_would_refuse() {
  let on_shore = || vec![point("wp00", 1.0, 0), point("wp01", 2.0, 0)];
  let (files, notes) = import(vec![
    patrol("Old Walk", on_shore(), &[(0, &[(0, 1.0), (1, 1.0)])]),
    patrol("old_walk", on_shore(), &[]),
    patrol("nowhere", vec![in_the_air(1.0)], &[]),
    patrol("torn", vec![point("wp00", 1.0, 0), point("wp01", 2.0, 1)], &[]),
    patrol("points", on_shore(), &[]),
    patrol("odd", on_shore(), &[(0, &[(1, -1.0)])]),
  ]);

  assert_eq!(
    files,
    [(
      String::from("levels/shore/patrols.ltx"),
      String::from(
        "[patrol.shore.old_walk]\npoints.1 = { position = [1, 2, 0], links = [2] }\npoints.2.position = 2, 2, 0\n"
      )
    )]
  );

  let (odd, others) = notes.split_last().expect("notes");

  assert_eq!(
    others,
    [
      "[patrol Old Walk] points.1: loses a link that leads to the point itself",
      "[patrol Old Walk]: is 'old_walk' here, and nothing finds it by its old name",
      "[patrol old_walk]: is left out: another patrol of 'shore' takes the name 'old_walk'",
      "[patrol nowhere]: is left out: it stands on no ground, and its name tells no level",
      "[patrol torn]: is left out: it has points on hilltop and shore",
      "[patrol points]: is left out: its name is that of a part of a patrol, so give it another",
    ]
  );
  assert!(
    odd.starts_with("[patrol odd]: is left out: points.1.link_weights"),
    "{odd}"
  );
}
