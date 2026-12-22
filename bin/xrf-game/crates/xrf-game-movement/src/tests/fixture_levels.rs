use xrf_gamemtl::GameMtlFile;
use xrf_level::{LevelCformFace, LevelCformGeometry};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_physics::{PhysicsLevel, PhysicsWorld};

/// Creates a world with a 40 m floor at `y = 0`, faces wound clockwise from above as in X-Ray.
pub(crate) fn floor() -> PhysicsWorld {
  let corner = |x: f32, z: f32| Vector3d { x, y: 0.0, z };
  let face = |vertices: [u32; 3]| LevelCformFace {
    vertices,
    material: 0,
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    sector: 0,
  };
  let geometry: LevelCformGeometry = LevelCformGeometry::new(
    vec![
      corner(-20.0, -20.0),
      corner(-20.0, 20.0),
      corner(20.0, 20.0),
      corner(20.0, -20.0),
    ],
    vec![face([0, 2, 1]), face([0, 3, 2])],
  )
  .expect("a floor");

  let materials: GameMtlFile = GameMtlFile::new(Vec::new(), Vec::new());

  PhysicsWorld::with_level(&PhysicsLevel::of_cform(&geometry, &materials).expect("the floor")).expect("a world")
}

/// Creates a world of steep rough ground around `origin`: two by two 0.5 m cells whose corners lie up to 0.7 m off
/// it, most faces too steep to stand on, with a pit between them about 0.5 m under `origin + (0.1, 0, 0.8)`.
pub(crate) fn steep_rough_ground(origin: Vec3) -> PhysicsWorld {
  const HEIGHTS: [[f32; 3]; 3] = [
    [-0.0544, -0.692, 0.1896],
    [0.284, -0.584, -0.552],
    [-0.316, 0.6176, 0.4744],
  ];
  const SIDE: usize = HEIGHTS.len();

  let vertices: Vec<Vector3d<f32>> = (0..SIDE * SIDE)
    .map(|index: usize| {
      let (x, z): (usize, usize) = (index % SIDE, index / SIDE);

      Vector3d {
        x: origin.x + x as f32 * 0.5 - 0.5,
        y: origin.y + HEIGHTS[z][x],
        z: origin.z + z as f32 * 0.5 + 0.5,
      }
    })
    .collect();
  let face = |vertices: [usize; 3]| LevelCformFace {
    vertices: vertices.map(|vertex: usize| u32::try_from(vertex).expect("a small grid")),
    material: 0,
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    sector: 0,
  };
  // Two faces a cell, wound clockwise from above.
  let faces: Vec<LevelCformFace> = (0..(SIDE - 1) * (SIDE - 1))
    .flat_map(|cell: usize| {
      let corner: usize = cell / (SIDE - 1) * SIDE + cell % (SIDE - 1);

      [
        face([corner, corner + SIDE + 1, corner + SIDE]),
        face([corner, corner + 1, corner + SIDE + 1]),
      ]
    })
    .collect();
  let geometry: LevelCformGeometry = LevelCformGeometry::new(vertices, faces).expect("the ground");
  let materials: GameMtlFile = GameMtlFile::new(Vec::new(), Vec::new());

  PhysicsWorld::with_level(&PhysicsLevel::of_cform(&geometry, &materials).expect("the ground")).expect("a world")
}

/// Creates a world of one side through the origin, 40 m wide and rising 2 m a metre along `+x`, too steep to stand on.
pub(crate) fn steep_wall() -> PhysicsWorld {
  let corner = |x: f32, y: f32, z: f32| Vector3d { x, y, z };
  let face = |vertices: [u32; 3]| LevelCformFace {
    vertices,
    material: 0,
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    sector: 0,
  };
  let geometry: LevelCformGeometry = LevelCformGeometry::new(
    vec![
      corner(-1.0, -2.0, -20.0),
      corner(-1.0, -2.0, 20.0),
      corner(1.0, 2.0, 20.0),
      corner(1.0, 2.0, -20.0),
    ],
    vec![face([0, 2, 1]), face([0, 3, 2])],
  )
  .expect("a wall");
  let materials: GameMtlFile = GameMtlFile::new(Vec::new(), Vec::new());

  PhysicsWorld::with_level(&PhysicsLevel::of_cform(&geometry, &materials).expect("the wall")).expect("a world")
}
