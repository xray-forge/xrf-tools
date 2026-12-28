use std::sync::Arc;

use xray_gamemtl::GameMtlFile;
use xray_level::fixtures::LevelCollisionFixture;
use xray_level::{LevelCformFace, LevelCformGeometry};
use xrf_math::glam::{Vec2, Vec3};
use xrf_navigation_mesh::{NavigationMesh, NavigationMeshBuilder, WalkableCell, WalkableHeightfield};
use xrf_physics::PhysicsLevel;

/// Flat level 1.4 km a side, walled into yards of 45 m with a door through each wall.
///
/// Its ground is of 4 million cells, over twice the largest shipped level's, and its floor of 2 million faces.
pub(crate) struct CrowdLevel {
  pub(crate) mesh: Arc<NavigationMesh>,
  pub(crate) physics: PhysicsLevel,
}

impl CrowdLevel {
  /// Side of the ground, in cells.
  pub(crate) const SIDE: u32 = 2_048;

  /// Side of a cell in metres, as in every shipped level.
  pub(crate) const CELL: f32 = 0.7;

  /// Side of a yard in cells, including the wall on its two lower sides.
  pub(crate) const YARD: u32 = 64;

  /// Side of the floor in cells of two faces each.
  const FLOOR_SIDE: u32 = 1_024;

  /// Widths of a wall and of a door, in cells.
  const WALL: u32 = 2;
  const DOOR: u32 = 4;

  pub(crate) fn render() -> Self {
    let materials: GameMtlFile = GameMtlFile::new(Vec::new(), Vec::new());

    Self {
      mesh: Arc::new(Self::render_mesh()),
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

  fn render_mesh() -> NavigationMesh {
    let mut count: u32 = 0;
    let indices: Vec<u32> = (0..Self::SIDE * Self::SIDE)
      .map(|cell| {
        if Self::is_open(cell % Self::SIDE, cell / Self::SIDE) {
          count += 1;
          count - 1
        } else {
          WalkableCell::NO_LINK
        }
      })
      .collect();
    let find = |column: u32, row: u32| {
      if column < Self::SIDE && row < Self::SIDE {
        indices[(row * Self::SIDE + column) as usize]
      } else {
        WalkableCell::NO_LINK
      }
    };
    let cells: Vec<WalkableCell> = (0..Self::SIDE * Self::SIDE)
      .map(|cell| (cell % Self::SIDE, cell / Self::SIDE))
      .filter(|(column, row)| find(*column, *row) != WalkableCell::NO_LINK)
      .map(|(column, row)| WalkableCell {
        column,
        row,
        height: 0.0,
        links: WalkableCell::DIRECTIONS
          .map(|(columns, rows)| find(column.wrapping_add_signed(columns), row.wrapping_add_signed(rows))),
      })
      .collect();
    let ground: WalkableHeightfield =
      WalkableHeightfield::new(Vec2::splat(-Self::CELL / 2.0), Self::CELL, cells).expect("the ground's cells");

    NavigationMeshBuilder::build(&ground).expect("a mesh")
  }
}
