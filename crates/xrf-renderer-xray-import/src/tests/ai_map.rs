use uuid::Uuid;
use xray_level::{LevelAiHeader, LevelAiNode, LevelAiNodes, LevelAiVersion};
use xrf_error::XrfResult;
use xrf_math::{Aabb, Vector3d};
use xrf_renderer_contract::{RenderAiMapNode, RenderLevelAiMap};

use crate::XrayAiMapImport;

#[test]
fn stands_each_node_at_its_place_in_the_renderers_space() -> XrfResult {
  // Two cells along `x` and four along `z`, 0.5 m a side.
  let header: LevelAiHeader = LevelAiHeader {
    version: LevelAiVersion::CsCop as u32,
    count: 2,
    size: 0.5,
    size_y: 8.0,
    bounds: Aabb {
      min: Vector3d::new(-1.0, 3.0, 10.0),
      max: Vector3d::new(-0.5, 11.0, 11.5),
    },
    guid: Uuid::nil(),
  };
  let node = |packed_xz: u32, links: [u32; 4]| LevelAiNode {
    links,
    high_cover: [1, 2, 3, 4],
    low_cover: [5, 6, 7, 8],
    plane: 0,
    packed_xz,
    packed_y: 900,
    light: 0,
  };
  // The first column's second cell, and the second column's last.
  let nodes: [LevelAiNode; 2] = [node(1, [1, 9, 1, 9]), node(7, [0; 4])];
  let map: RenderLevelAiMap =
    XrayAiMapImport::import(&header, &LevelAiNodes::from_nodes(LevelAiVersion::CsCop, &nodes)?);

  assert_eq!((map.row_length, map.column_length), (4, 2));
  assert_eq!((map.min_x, map.min_z, map.cell_size), (-1.0, -11.5, 0.5));
  assert_eq!((map.floor, map.height), (3.0, 8.0));
  assert_eq!(
    map.nodes[0],
    RenderAiMapNode {
      cell: 2,
      height: 900,
      high_cover: 0x4321,
      low_cover: 0x8765,
      missing_links: 0b1010,
    }
  );

  for (node, shown) in nodes.iter().zip(&map.nodes) {
    let stored: Vector3d = header.get_node_position(node);
    let (column, row): (u32, u32) = (shown.cell / map.row_length, shown.cell % map.row_length);

    assert_eq!(map.min_x + column as f32 * map.cell_size, stored.x);
    assert_eq!(map.min_z + row as f32 * map.cell_size, -stored.z);
  }

  Ok(())
}
