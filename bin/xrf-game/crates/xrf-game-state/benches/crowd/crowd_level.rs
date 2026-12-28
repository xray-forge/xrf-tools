use uuid::Uuid;
use xray_gamemtl::GameMtlFile;
use xray_level::fixtures::LevelCollisionFixture;
use xray_level::{LevelAiHeader, LevelAiNode, LevelAiNodes, LevelAiVersion, LevelCformFace, LevelCformGeometry};
use xrf_game_navigation::NavigationGrid;
use xrf_math::glam::Vec3;
use xrf_math::{Aabb, Vector3d};
use xrf_physics::PhysicsLevel;

/// Flat level 1.4 km a side, walled into yards of 45 m with a door through each wall.
///
/// Its AI map has 4 million nodes, over twice the largest shipped one, and its floor 2 million faces.
pub(crate) struct CrowdLevel {
  pub(crate) grid: NavigationGrid,
  pub(crate) physics: PhysicsLevel,
}

impl CrowdLevel {
  /// Side of the AI map, in cells.
  pub(crate) const SIDE: u32 = 2_048;

  /// Side of a cell in metres, as in every shipped map.
  pub(crate) const CELL: f32 = 0.7;

  /// Side of a yard in cells, including the wall on its two lower sides.
  pub(crate) const YARD: u32 = 64;

  /// Side of the floor in cells of two faces each.
  const FLOOR_SIDE: u32 = 1_024;

  /// Widths of a wall and of a door, in cells.
  const WALL: u32 = 2;
  const DOOR: u32 = 4;

  const VERSION: LevelAiVersion = LevelAiVersion::CsCop;

  pub(crate) fn render() -> Self {
    let materials: GameMtlFile = GameMtlFile::new(Vec::new(), Vec::new());

    Self {
      grid: Self::render_grid(),
      physics: PhysicsLevel::of_cform(&Self::render_floor(), &materials).expect("a level"),
    }
  }

  /// Returns the middle of the cell at `column` and `row`.
  pub(crate) fn get_position(column: u32, row: u32) -> Vec3 {
    Vec3::new(column as f32 * Self::CELL, 0.0, row as f32 * Self::CELL)
  }

  /// Returns whether the cell at `column` and `row` is ground rather than wall.
  fn is_open(column: u32, row: u32) -> bool {
    // Doors are offset from yard to yard, so no path runs straight through many.
    let is_door = |along: u32, yard: u32| {
      let door: u32 = Self::WALL + yard * 23 % (Self::YARD - Self::WALL - Self::DOOR);

      (door..door + Self::DOOR).contains(&(along % Self::YARD))
    };
    let yard: u32 = column / Self::YARD * 7 + row / Self::YARD * 3;

    (column % Self::YARD >= Self::WALL || is_door(row, yard))
      && (row % Self::YARD >= Self::WALL || is_door(column, yard))
  }

  /// Renders the floor with one material per yard, as shipped ground changes by area rather than by face.
  fn render_floor() -> LevelCformGeometry {
    let floor: LevelCformGeometry = LevelCollisionFixture {
      cells: Self::FLOOR_SIDE,
      cell_size: Self::SIDE as f32 * Self::CELL / Self::FLOOR_SIDE as f32,
      origin: 0.0,
    }
    .render();
    let yard: u32 = Self::YARD * Self::FLOOR_SIDE / Self::SIDE;
    let faces: Vec<LevelCformFace> = floor
      .get_faces()
      .iter()
      .enumerate()
      .map(|(index, face)| {
        let cell: u32 = index as u32 / 2;
        let (column, row): (u32, u32) = (cell / Self::FLOOR_SIDE / yard, cell % Self::FLOOR_SIDE / yard);

        LevelCformFace {
          material: ((column * 7 + row * 3) % 40) as u16,
          ..*face
        }
      })
      .collect();

    LevelCformGeometry::new(floor.get_vertices().to_vec(), faces).expect("the floor's own vertices")
  }

  fn render_grid() -> NavigationGrid {
    let none: u32 = (1 << Self::VERSION.get_link_bits()) - 1;
    let mut count: u32 = 0;
    let indices: Vec<u32> = (0..Self::SIDE * Self::SIDE)
      .map(|cell| {
        if Self::is_open(cell / Self::SIDE, cell % Self::SIDE) {
          count += 1;
          count - 1
        } else {
          none
        }
      })
      .collect();
    let find = |column: u32, row: u32| indices[(column * Self::SIDE + row) as usize];
    let plane: u16 = Vector3d::new(0.0, 1.0, 0.0).to_compressed_normal();
    let nodes: Vec<LevelAiNode> = (0..Self::SIDE * Self::SIDE)
      .map(|cell| (cell / Self::SIDE, cell % Self::SIDE))
      .filter(|(column, row)| find(*column, *row) != none)
      .map(|(column, row)| LevelAiNode {
        links: [
          if column > 0 { find(column - 1, row) } else { none },
          if row + 1 < Self::SIDE {
            find(column, row + 1)
          } else {
            none
          },
          if column + 1 < Self::SIDE {
            find(column + 1, row)
          } else {
            none
          },
          if row > 0 { find(column, row - 1) } else { none },
        ],
        high_cover: [0; 4],
        low_cover: [0; 4],
        plane,
        packed_xz: column * Self::SIDE + row,
        packed_y: 0,
        light: 0,
      })
      .collect();
    let extent: f32 = (Self::SIDE - 1) as f32 * Self::CELL;
    let header: LevelAiHeader = LevelAiHeader {
      version: Self::VERSION as u32,
      count,
      size: Self::CELL,
      size_y: 40.0,
      bounds: Aabb {
        min: Vector3d::ZERO,
        max: Vector3d::new(extent, 40.0, extent),
      },
      guid: Uuid::nil(),
    };
    let packed: LevelAiNodes = LevelAiNodes::from_nodes(Self::VERSION, &nodes).expect("the nodes pack");

    NavigationGrid::new(header, packed).expect("a grid")
  }
}
