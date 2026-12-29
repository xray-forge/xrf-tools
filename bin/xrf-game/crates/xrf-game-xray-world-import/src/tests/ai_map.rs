use uuid::Uuid;
use xray_chunk::ChunkWriter;
use xray_level::{LevelAiFile, LevelAiHeader, LevelAiNode, LevelAiNodes, LevelAiVersion};
use xrf_error::XrfResult;
use xrf_math::glam::{Vec2, Vec3};
use xrf_math::{Aabb, Vector3d};
use xrf_navigation_mesh::{WalkableCell, WalkableHeightfield};

use crate::xray_world_import::XrayWorldImport;

/// Link of a node that leads nowhere, as the file holds it.
const NO_LINK: u32 = (1 << 23) - 1;
/// Rows of the test map, four metres of two-metre cells.
const ROWS: u32 = 3;

/// Node at a column and row, `height` thousandths of a metre over the map's box.
fn node(column: u32, row: u32, height: u16, links: [u32; 4]) -> LevelAiNode {
  LevelAiNode {
    links,
    high_cover: [0; 4],
    low_cover: [0; 4],
    plane: Vector3d::new(0.0, 1.0, 0.0).to_compressed_normal(),
    packed_xz: column * ROWS + row,
    packed_y: height,
    light: 0,
  }
}

fn read(nodes: &[LevelAiNode]) -> XrfResult<WalkableHeightfield> {
  let file: LevelAiFile = LevelAiFile {
    header: LevelAiHeader {
      version: LevelAiVersion::CsCop as u32,
      count: nodes.len() as u32,
      size: 2.0,
      size_y: 65.535,
      bounds: Aabb {
        min: Vector3d::new(-10.0, 5.0, 30.0),
        max: Vector3d::new(-8.0, 70.535, 34.0),
      },
      guid: Uuid::nil(),
    },
  };
  let mut writer: ChunkWriter = ChunkWriter::new();

  file.write(&LevelAiNodes::from_nodes(LevelAiVersion::CsCop, nodes)?, &mut writer)?;

  XrayWorldImport::read_ai_map(writer.into_bytes())
}

#[test]
fn an_ai_map_gives_its_cells_by_row_with_their_links_kept() {
  // Sorted by column, as the file sorts them: a corridor of three cells, and one beside its first.
  let ground: WalkableHeightfield = read(&[
    node(0, 0, 0, [NO_LINK, 1, 3, NO_LINK]),
    node(0, 1, 500, [NO_LINK, 2, NO_LINK, 0]),
    node(0, 2, 1000, [NO_LINK, NO_LINK, NO_LINK, 1]),
    node(1, 0, 250, [0, NO_LINK, NO_LINK, NO_LINK]),
  ])
  .expect("the map reads");
  let none: u32 = WalkableCell::NO_LINK;
  let cells: Vec<(u32, u32, [u32; 4])> = ground
    .get_cells()
    .iter()
    .map(|cell| (cell.column, cell.row, cell.links))
    .collect();

  assert_eq!(
    cells,
    [
      (0, 0, [none, 2, 1, none]),
      (1, 0, [0, none, none, none]),
      (0, 1, [none, 3, none, 0]),
      (0, 2, [none, none, none, 2]),
    ]
  );
  // The box's least corner is the middle of the first cell.
  assert_eq!(ground.get_corner(), Vec2::new(-11.0, 29.0));
  assert!(
    ground
      .get_middle(&ground.get_cells()[1])
      .abs_diff_eq(Vec3::new(-8.0, 5.25, 30.0), 1e-3)
  );
}

#[test]
fn an_ai_map_with_a_link_to_no_neighbour_is_refused() {
  let error: String = read(&[
    node(0, 0, 0, [NO_LINK, NO_LINK, 1, NO_LINK]),
    node(0, 2, 0, [NO_LINK; 4]),
  ])
  .expect_err("the link leads two cells away")
  .to_string();

  assert!(error.contains("not beside it"), "{error}");
}
