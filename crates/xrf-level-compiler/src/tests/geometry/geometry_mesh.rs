use xrf_error::XrfResult;
use xrf_geometry::PackGrid;
use xrf_level::{
  BuildCformFile, BuildPrjFace, BuildPrjFile, BuildPrjMaterial, BuildPrjMuModel, BuildPrjMuReference, BuildPrjName,
  BuildPrjParams, BuildPrjShader, BuildPrjTexture, LevelCformFace, LevelCformGeometry,
};
use xrf_math::{Aabb, EPS_L, Matrix4x4, Vector2d, Vector3d};
use xrf_shaders::{ShaderCompilerFile, ShaderCompilerShader};

use crate::geometry::collision::geometry_collector::GeometryCollector;
use crate::geometry::collision::geometry_collision::GeometryCollision;
use crate::geometry::collision::geometry_ray_model::GeometryRayModel;
use crate::geometry::mesh::geometry_face::GeometryFace;
use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::geometry::mesh::geometry_optimization::GeometryOptimization;
use crate::geometry::surface::geometry_base_coordinates::GeometryBaseCoordinates;
use crate::geometry::surface::geometry_normals::GeometryNormals;
use crate::input::compiler_shaders::CompilerShaders;

const SOFT: u32 = 0;

pub(crate) fn project(vertices: &[[f32; 3]], faces: &[([u32; 3], u32)]) -> XrfResult<BuildPrjFile> {
  let material = |compiler_shader: u16| BuildPrjMaterial {
    texture: 0,
    shader: 0,
    compiler_shader,
    sector: 0,
    reserved: 0,
    area_padding: 0,
    internal_max_area: 0,
  };

  Ok(BuildPrjFile {
    version: BuildPrjFile::CURRENT_VERSION,
    params: BuildPrjParams {
      smooth_angle: 75.0,
      weld_distance: 0.005,
      lightmap_pixels_per_meter: 0.0,
      lightmap_jitter_samples: 0,
      lightmap_rms_zero: 0,
      lightmap_rms: 0,
      quality: 0,
      quality_reserved: 0,
      reserved: [0.0; 6],
    },
    vertices: vertices.iter().map(|vertex| Vector3d::from(*vertex)).collect(),
    faces: faces
      .iter()
      .map(|(corners, _)| BuildPrjFace {
        vertices: *corners,
        texture_coordinates: [
          Vector2d::new(0.0, 0.0),
          Vector2d::new(1.0, 0.0),
          Vector2d::new(0.0, 1.0),
        ],
        material: 0,
        material_padding: 0,
        game_material: 0,
      })
      .collect(),
    smoothing_groups: Some(faces.iter().map(|(_, flags)| *flags).collect()),
    // The second material has no compiler shader, as a glow's; the third is drawn and does not collide.
    materials: vec![material(0), material(u16::MAX), material(1)],
    render_shaders: vec![BuildPrjShader {
      name: BuildPrjName::new("default", BuildPrjName::LONG_SIZE)?,
    }],
    compiler_shaders: vec![
      BuildPrjShader {
        name: BuildPrjName::new("default", BuildPrjName::LONG_SIZE)?,
      },
      BuildPrjShader {
        name: BuildPrjName::new("ghost", BuildPrjName::LONG_SIZE)?,
      },
    ],
    textures: vec![BuildPrjTexture {
      name: BuildPrjName::new("ground", BuildPrjName::LONG_SIZE)?,
      width: 0,
      height: 0,
      has_alpha: 0,
      surface: 0,
    }],
    glows: Vec::new(),
    portals: Vec::new(),
    light_controls: Vec::new(),
    static_lights: Vec::new(),
    dynamic_lights: Vec::new(),
    lods: Vec::new(),
    mu_models: Vec::new(),
    mu_references: Vec::new(),
  })
}

pub(crate) fn library() -> ShaderCompilerFile {
  let shader = |name: &str, flags: u32| ShaderCompilerShader {
    name: String::from(name),
    name_trailing: vec![0; ShaderCompilerShader::NAME_SIZE - name.len()],
    flags,
    vertex_translucency: 0.5,
    vertex_ambient: 0.0,
    lightmap_density: 1.0,
  };

  ShaderCompilerFile {
    shaders: vec![
      shader(
        "default",
        ShaderCompilerShader::COLLISION | ShaderCompilerShader::RENDERING | ShaderCompilerShader::CASTS_SHADOW,
      ),
      shader("ghost", ShaderCompilerShader::RENDERING),
    ],
  }
}

// `0 1 2 3` round its edge, two faces over the diagonal `0 2`.
fn square(first: u32, second: u32) -> XrfResult<BuildPrjFile> {
  project(
    &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0], [0.0, 0.0, 1.0]],
    &[([0, 2, 1], first), ([0, 3, 2], second)],
  )
}

fn error_of<T>(result: XrfResult<T>) -> String {
  result.err().map(|error| error.to_string()).unwrap_or_default()
}

#[test]
fn loads_a_project_and_refuses_one_xrlc_would_stop_on_or_read_past() -> XrfResult {
  let mesh: GeometryMesh = GeometryMesh::load(&square(SOFT, SOFT)?)?;

  assert_eq!((mesh.vertices.len(), mesh.faces.len()), (4, 2));
  assert_eq!(mesh.faces[1].source, 1);
  assert_eq!(mesh.bounds.max, Vector3d::new(1.0, 0.0, 1.0));

  let mut without_flags: BuildPrjFile = square(SOFT, SOFT)?;
  let mut past_vertices: BuildPrjFile = square(SOFT, SOFT)?;
  let mut of_a_glow: BuildPrjFile = square(SOFT, SOFT)?;

  without_flags.smoothing_groups = None;
  past_vertices.faces[0].vertices[2] = 9;
  of_a_glow.faces[1].material = 1;

  assert!(error_of(GeometryMesh::load(&without_flags)).contains("faces without smoothing flags"));
  assert!(
    error_of(GeometryMesh::load(&past_vertices)).contains("faces naming a vertex the project lacks: #0: vertex 9 of 4")
  );
  assert!(error_of(GeometryMesh::load(&of_a_glow)).contains("faces of a material with no compiler shader"));

  Ok(())
}

#[test]
fn welds_vertices_within_the_distance_strictly_and_drops_the_faces_it_closes() -> XrfResult {
  // Vertex 4 stands 0.4 mm from vertex 1, in the grid cell vertex 1 is filed under: within the 5 mm asked it welds,
  // and the face it closes against vertex 1 goes.
  let vertices: [[f32; 3]; 5] = [
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [1.0, 0.0, 1.0],
    [0.0, 0.0, 1.0],
    [1.0004, 0.0, 0.0],
  ];
  let faces: [([u32; 3], u32); 3] = [([0, 2, 1], SOFT), ([0, 3, 2], SOFT), ([1, 2, 4], SOFT)];
  let mut mesh: GeometryMesh = GeometryMesh::load(&project(&vertices, &faces)?)?;
  let optimization: GeometryOptimization = mesh.optimize(0.005)?;

  assert_eq!(
    optimization,
    GeometryOptimization {
      welded_vertices: 1,
      degenerate_faces: 1,
      isolated_vertices: 1,
    }
  );
  assert_eq!((mesh.vertices.len(), mesh.faces.len()), (4, 2));

  // A distance of 0 welds nothing, the test being strict.
  let mut apart: GeometryMesh = GeometryMesh::load(&project(&vertices, &faces)?)?;

  assert_eq!(apart.optimize(0.0)?.welded_vertices, 0);
  assert_eq!(apart.faces.len(), 3);

  Ok(())
}

#[test]
fn welds_no_further_than_the_grid_reaches_across_a_cell_border() -> XrfResult {
  // Vertex 4 stands 4 mm past vertex 1, in the next of the grid's cells: vertex 1 reaches only 1 mm into it, so even a
  // 5 mm weld leaves them apart, as xrLC does.
  let vertices: [[f32; 3]; 5] = [
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [1.0, 0.0, 1.0],
    [0.0, 0.0, 1.0],
    [1.004, 0.0, 0.0],
  ];
  let faces: [([u32; 3], u32); 3] = [([0, 2, 1], SOFT), ([0, 3, 2], SOFT), ([1, 2, 4], SOFT)];
  let mut mesh: GeometryMesh = GeometryMesh::load(&project(&vertices, &faces)?)?;

  assert_eq!(mesh.optimize(0.005)?.welded_vertices, 0);

  Ok(())
}

#[test]
fn refuses_a_face_of_no_area_and_one_mapped_to_a_point() -> XrfResult {
  // Three corners on one line.
  let mut flat: GeometryMesh = GeometryMesh::load(&project(
    &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
    &[([0, 1, 2], SOFT)],
  )?)?;

  assert!(error_of(flat.optimize(0.0)).contains("face 0 of no area"));

  let mut point: BuildPrjFile = square(SOFT, SOFT)?;

  point.faces[1].texture_coordinates = [Vector2d::new(0.5, 0.5); 3];

  assert!(error_of(GeometryMesh::load(&point)?.optimize(0.0)).contains("face 1 mapped to a point"));

  Ok(())
}

#[test]
fn cuts_a_long_edge_in_every_face_sharing_it_until_none_is_left() -> XrfResult {
  // A 10 m square over its 14.1 m diagonal: both faces are cut at the diagonal's middle, every edge then under 12.8 m.
  let mut mesh: GeometryMesh = GeometryMesh::load(&project(
    &[[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 0.0, 10.0], [0.0, 0.0, 10.0]],
    &[([0, 2, 1], SOFT), ([0, 3, 2], 0b001)],
  )?)?;

  mesh.optimize(0.0)?;

  assert_eq!(mesh.tessellate(), 2);
  assert_eq!((mesh.vertices.len(), mesh.faces.len()), (5, 4));
  assert_eq!(mesh.vertices[4], Vector3d::new(5.0, 0.0, 5.0));
  assert!(mesh.faces.iter().all(|face| {
    GeometryFace::EDGES.iter().all(|[from, to]| {
      mesh.vertices[face.vertices[*from] as usize].distance(&mesh.vertices[face.vertices[*to] as usize])
        < GeometryMesh::LONGEST_EDGE
    })
  }));
  // Each half keeps its face's material and source; the second face's hard edge `0 3` stays hard in its half, and the
  // new edge to the middle is soft.
  assert_eq!(
    mesh.faces.iter().map(|face| face.source).collect::<Vec<_>>(),
    [0, 0, 1, 1]
  );

  let holding = |first: u32, second: u32| {
    mesh
      .faces
      .iter()
      .find(|face| face.vertices.contains(&first) && face.vertices.contains(&second) && face.source == 1)
      .expect("a half holds the edge")
  };
  let edge_of = |face: &GeometryFace, first: u32, second: u32| {
    GeometryFace::EDGES
      .iter()
      .position(|[from, to]| {
        let ends: [u32; 2] = [face.vertices[*from], face.vertices[*to]];

        ends == [first, second] || ends == [second, first]
      })
      .expect("the face holds the edge")
  };
  let outer: &GeometryFace = holding(0, 3);
  let inner: &GeometryFace = holding(3, 4);

  assert!(!outer.is_soft_edge(edge_of(outer, 0, 3)));
  assert!(inner.is_soft_edge(edge_of(inner, 3, 4)));
  assert!(!inner.is_back_face());

  Ok(())
}

#[test]
fn shares_a_vertex_across_a_soft_edge_and_splits_it_across_a_hard_one_or_a_back_face() -> XrfResult {
  let normals = |first: u32, second: u32| -> XrfResult<GeometryNormals> {
    let mut mesh: GeometryMesh = GeometryMesh::load(&square(first, second)?)?;

    mesh.optimize(0.0)?;

    Ok(GeometryNormals::of(&mesh))
  };

  // The diagonal `0 2` is the first face's edge 0 and the second face's edge 2.
  let soft: GeometryNormals = normals(SOFT, SOFT)?;
  let hard: GeometryNormals = normals(0b001, SOFT)?;
  let back: GeometryNormals = normals(SOFT, GeometryFace::BACK_FACE)?;

  assert_eq!(soft.positions.len(), 4);
  assert_eq!(hard.positions.len(), 6);
  assert_eq!(back.positions.len(), 6);
  // `(v1 - v0) × (v2 - v1)` points up for both faces of the floor.
  assert!(
    soft
      .normals
      .iter()
      .all(|normal| *normal == Vector3d::new(0.0, 1.0, 0.0))
  );

  Ok(())
}

#[test]
fn packs_a_point_into_a_vertex_strictly_within_a_millimetre_found_in_its_own_cell() {
  // Cells along x are 10/24 m, the first border at 0.41667 m.
  let bounds: Aabb = Aabb {
    min: Vector3d::new(0.0, 0.0, 0.0),
    max: Vector3d::new(10.0, 10.0, 10.0),
  };
  let mut collector: GeometryCollector = GeometryCollector::new(&bounds);

  assert_eq!(collector.pack(&Vector3d::new(5.0, 5.0, 5.0)), 0);
  assert_eq!(collector.pack(&Vector3d::new(5.0005, 5.0, 5.0)), 0);
  assert_eq!(collector.pack(&Vector3d::new(5.002, 5.0, 5.0)), 1);

  // A vertex just below a border is filed in the cell above too, so a point just past the border finds it; one just
  // past it is filed only there, and a point just below does not.
  assert_eq!(collector.pack(&Vector3d::new(0.4163, 5.0, 5.0)), 2);
  assert_eq!(collector.pack(&Vector3d::new(0.4168, 5.0, 5.0)), 2);
  assert_eq!(collector.pack(&Vector3d::new(0.8338, 5.0, 5.0)), 3);
  assert_eq!(collector.pack(&Vector3d::new(0.8333, 5.0, 5.0)), 4);

  // A point below the box lands in the last cell, so it misses a vertex just inside the box's first.
  assert_eq!(collector.pack(&Vector3d::new(0.0004, 5.0, 5.0)), 5);
  assert_eq!(collector.pack(&Vector3d::new(-0.0001, 5.0, 5.0)), 6);
  assert_eq!(collector.into_vertices().len(), 7);
}

#[test]
fn packs_every_point_as_a_scan_of_its_grid_cell_does() {
  // A box 2.4 m wide, its cells 0.1 or 0.15 m: points crowd the borders on every axis, some outside the box.
  let bounds: Aabb = Aabb {
    min: Vector3d::new(-1.2, -1.2, -1.2),
    max: Vector3d::new(1.2, 1.2, 1.2),
  };
  let size: Vector3d = &bounds.max - &bounds.min;
  let cells: [usize; 3] = GeometryCollector::CELLS;
  let get_cell = |point: &Vector3d| {
    let axis = |value: f32, minimum: f32, size: f32, cells: usize| {
      let cell: f32 = ((value - minimum) / size * cells as f32).floor();

      if cell < 0.0 { cells } else { (cell as usize).min(cells) }
    };

    [
      axis(point.x, bounds.min.x, size.x, cells[0]),
      axis(point.y, bounds.min.y, size.y, cells[1]),
      axis(point.z, bounds.min.z, size.z, cells[2]),
    ]
  };
  let mut grid: PackGrid = PackGrid::new(cells);
  let reach: Vector3d = grid.get_reach(&size);
  let mut scanned: Vec<Vector3d> = Vec::new();
  let mut collector: GeometryCollector = GeometryCollector::new(&bounds);
  let mut state: u32 = 1;
  let mut next = |count: u32| {
    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (state >> 8) % count
  };

  for _ in 0..40_000 {
    // One of a few borders on each axis, then up to 2 mm to either side of it in steps of a fifth of a millimetre.
    let mut axis = |width: f32| [-1.2, 0.0, 0.3, 1.2][next(4) as usize] + width * (next(21) as f32 - 10.0);
    let point: Vector3d = Vector3d::new(axis(0.0002), axis(0.0002), axis(0.0002));
    let cell: [usize; 3] = get_cell(&point);
    let expected: u32 = grid
      .get_filed(cell)
      .iter()
      .copied()
      .find(|vertex| scanned[*vertex as usize].similar(&point, EPS_L))
      .unwrap_or_else(|| {
        let index: u32 = scanned.len() as u32;

        scanned.push(point);
        grid.file(index, cell, get_cell(&(&point + &reach)));
        index
      });

    assert_eq!(collector.pack(&point), expected, "{point:?}");
  }

  assert_eq!(collector.into_vertices(), scanned);
}

#[test]
fn collides_static_faces_of_a_colliding_shader_then_each_reference_placed_in_its_sector() -> XrfResult {
  // The square on the floor collides; a wall face of the `ghost` shader is only drawn.
  let mut file: BuildPrjFile = project(
    &[
      [0.0, 0.0, 0.0],
      [1.0, 0.0, 0.0],
      [1.0, 0.0, 1.0],
      [0.0, 0.0, 1.0],
      [0.0, 1.0, 0.0],
    ],
    &[([0, 2, 1], SOFT), ([0, 3, 2], SOFT), ([0, 1, 4], SOFT)],
  )?;
  let model_face = |material: u16, game_material: u32| BuildPrjFace {
    vertices: [0, 1, 2],
    texture_coordinates: [
      Vector2d::new(0.0, 0.0),
      Vector2d::new(1.0, 0.0),
      Vector2d::new(0.0, 1.0),
    ],
    material,
    material_padding: 0,
    game_material,
  };
  // A quarter turn about y, `x` to `-z` and `z` to `x`, then 2 m along x.
  let mut turn: Matrix4x4 = Matrix4x4::IDENTITY;

  turn.values[0] = 0.0;
  turn.values[2] = -1.0;
  turn.values[8] = 1.0;
  turn.values[10] = 0.0;
  turn.values[12] = 2.0;

  file.faces[2].material = 2;
  file.faces[1].game_material = 3;
  file.materials[0].sector = 4;
  file.mu_models = vec![BuildPrjMuModel {
    name: String::from("crate"),
    vertices: vec![
      Vector3d::new(0.0, 0.0, 0.0),
      Vector3d::new(1.0, 0.0, 0.0),
      Vector3d::new(0.0, 0.0, 1.0),
    ],
    // The game material keeps its low 14 bits; the ghost face is dropped.
    faces: vec![model_face(0, 0x4005), model_face(2, 0)],
    lod: u16::MAX,
    smoothing_groups: Some(vec![SOFT, SOFT]),
  }];
  file.mu_references = vec![BuildPrjMuReference {
    model: 0,
    transform: turn,
    flags: 0,
    sector: 7,
    sector_padding: 0,
    reserved: [0; 8],
  }];

  let shaders: CompilerShaders = CompilerShaders::resolve(&file, &library())?;
  let form: LevelCformGeometry = GeometryCollision::build(&GeometryMesh::load(&file)?, &file, &shaders)?;
  let face = |vertices: [u32; 3], material: u16, sector: u16| LevelCformFace {
    vertices,
    material,
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    sector,
  };

  assert_eq!(
    form.get_faces(),
    [face([0, 1, 2], 0, 4), face([0, 3, 1], 3, 4), face([4, 5, 6], 5, 7)]
  );
  assert_eq!(
    form.get_vertices()[4..],
    [
      Vector3d::new(2.0, 0.0, 0.0),
      Vector3d::new(2.0, 0.0, -1.0),
      Vector3d::new(3.0, 0.0, 0.0)
    ]
  );

  let mut astray: BuildPrjFile = file.clone();
  let mut ghostly: BuildPrjFile = file.clone();

  astray.mu_references[0].model = 9;
  ghostly.faces.iter_mut().for_each(|face| face.material = 2);

  assert!(
    error_of(GeometryCollision::build(
      &GeometryMesh::load(&astray)?,
      &astray,
      &shaders
    ))
    .contains("multi-use reference 0 names model 9 of 1")
  );
  assert!(
    error_of(GeometryCollision::build(
      &GeometryMesh::load(&ghostly)?,
      &ghostly,
      &shaders
    ))
    .contains("no static face to collide with")
  );

  Ok(())
}

#[test]
fn snaps_a_corner_to_a_coordinate_its_split_vertex_already_holds_within_eps() -> XrfResult {
  // Both faces meet at vertex 0, the second's coordinate there 5e-6 off the first's; at vertex 2 the second's is 2e-5
  // off, past `EPS`.
  let coordinates = |first: u32| -> XrfResult<GeometryBaseCoordinates> {
    let mut file: BuildPrjFile = square(first, SOFT)?;

    file.faces[1].texture_coordinates = [
      Vector2d::new(0.000_005, 0.0),
      Vector2d::new(1.0, 1.0),
      Vector2d::new(1.000_02, 0.0),
    ];

    let mut mesh: GeometryMesh = GeometryMesh::load(&file)?;

    mesh.optimize(0.0)?;

    Ok(GeometryBaseCoordinates::of(&mesh, &GeometryNormals::of(&mesh)))
  };
  let shared: GeometryBaseCoordinates = coordinates(SOFT)?;

  assert_eq!(
    shared.faces[0],
    [
      Vector2d::new(0.0, 0.0),
      Vector2d::new(1.0, 0.0),
      Vector2d::new(0.0, 1.0)
    ]
  );
  assert_eq!(
    shared.faces[1],
    [
      Vector2d::new(0.0, 0.0),
      Vector2d::new(1.0, 1.0),
      Vector2d::new(1.000_02, 0.0)
    ]
  );
  // Across a hard diagonal the faces hold vertex 0 apart, and each keeps its own.
  assert_eq!(coordinates(0b001)?.faces[1][0], Vector2d::new(0.000_005, 0.0));

  Ok(())
}

#[test]
fn casts_static_and_model_faces_once_a_split_corner_set() -> XrfResult {
  // The square, a drawn-only wall, the first face again wound the other way, and again as a back face.
  let mut file: BuildPrjFile = project(
    &[
      [0.0, 0.0, 0.0],
      [1.0, 0.0, 0.0],
      [1.0, 0.0, 1.0],
      [0.0, 0.0, 1.0],
      [0.0, 1.0, 0.0],
    ],
    &[
      ([0, 2, 1], SOFT),
      ([0, 3, 2], SOFT),
      ([0, 1, 4], SOFT),
      ([0, 1, 2], SOFT),
      ([0, 1, 2], GeometryFace::BACK_FACE),
    ],
  )?;
  let model_face = |material: u16| BuildPrjFace {
    vertices: [0, 1, 2],
    texture_coordinates: [
      Vector2d::new(0.0, 0.0),
      Vector2d::new(1.0, 0.0),
      Vector2d::new(0.0, 1.0),
    ],
    material,
    material_padding: 0,
    game_material: 9,
  };

  file.faces[2].material = 2;
  file.faces[4].game_material = 6;
  // A model's repeated face is left out, its back face kept apart by the model's own smoothing split, and its
  // drawn-only face left out.
  file.mu_models = vec![BuildPrjMuModel {
    name: String::from("crate"),
    vertices: vec![
      Vector3d::new(0.0, 0.0, 0.0),
      Vector3d::new(1.0, 0.0, 0.0),
      Vector3d::new(0.0, 0.0, 1.0),
    ],
    faces: vec![model_face(0), model_face(0), model_face(0), model_face(2)],
    lod: u16::MAX,
    smoothing_groups: Some(vec![SOFT, SOFT, GeometryFace::BACK_FACE, SOFT]),
  }];
  file.mu_references = vec![BuildPrjMuReference {
    model: 0,
    transform: Matrix4x4::from_translation(&Vector3d::new(5.0, 0.0, 0.0)),
    flags: 0,
    sector: 7,
    sector_padding: 0,
    reserved: [0; 8],
  }];

  let shaders: CompilerShaders = CompilerShaders::resolve(&file, &library())?;
  let mut mesh: GeometryMesh = GeometryMesh::load(&file)?;

  mesh.optimize(0.0)?;

  let normals: GeometryNormals = GeometryNormals::of(&mesh);
  let coordinates: GeometryBaseCoordinates = GeometryBaseCoordinates::of(&mesh, &normals);
  let form: BuildCformFile = GeometryRayModel::build(&mesh, &normals, &coordinates, &file, &shaders)?;

  assert_eq!(form.version, BuildCformFile::CURRENT_VERSION);
  assert_eq!(form.bounds, mesh.bounds);
  assert_eq!(
    form.faces.iter().map(|face| face.vertices).collect::<Vec<_>>(),
    [[0, 1, 2], [0, 3, 1], [0, 2, 1], [4, 5, 6], [4, 5, 6]]
  );
  assert_eq!(
    form.faces.iter().map(|face| face.face_handle).collect::<Vec<_>>(),
    [0, 1, 2, 3, 4]
  );

  // Before the smoothing split the model's back face shares its front's vertices, and is left out with the repeat.
  let welded: BuildCformFile = GeometryRayModel::build_welded(&mesh, &file, &shaders)?;

  assert_eq!(
    welded.faces.iter().map(|face| face.vertices).collect::<Vec<_>>(),
    [[0, 1, 2], [0, 3, 1], [4, 5, 6]]
  );
  assert_eq!(
    form
      .raycast_faces
      .iter()
      .map(|record| (record.material, record.game_material))
      .collect::<Vec<_>>(),
    [(0, 0), (0, 0), (0, 6), (0, 9), (0, 9)]
  );
  assert_eq!(form.raycast_faces[1].texture_coordinates, coordinates.faces[1]);
  assert_eq!(
    form.vertices[4..],
    [
      Vector3d::new(5.0, 0.0, 0.0),
      Vector3d::new(6.0, 0.0, 0.0),
      Vector3d::new(5.0, 0.0, 1.0)
    ]
  );

  let mut unshaded: BuildPrjFile = file.clone();

  unshaded.mu_models[0].faces[0].material = 1;

  assert!(
    error_of(GeometryRayModel::build(
      &mesh,
      &normals,
      &coordinates,
      &unshaded,
      &shaders
    ))
    .contains("Multi-use model crate face 0 is of material 1, which has no compiler shader")
  );

  Ok(())
}

#[test]
fn averages_the_normals_of_faces_joined_across_a_fold() -> XrfResult {
  // Two faces folded at a right angle along `1 2`, both facing out of the fold.
  let mut mesh: GeometryMesh = GeometryMesh::load(&project(
    &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0], [1.0, 1.0, 0.0]],
    &[([0, 1, 2], SOFT), ([1, 3, 2], SOFT)],
  )?)?;

  mesh.optimize(0.0)?;

  let normals: GeometryNormals = GeometryNormals::of(&mesh);
  let shared: Vector3d = normals.normals[normals.faces[0][1] as usize];

  assert_eq!(normals.positions.len(), 4);
  assert!((shared.length() - 1.0).abs() < 1e-6);
  assert!((shared.x.abs() - shared.y.abs()).abs() < 1e-6 && shared.z == 0.0);

  Ok(())
}
