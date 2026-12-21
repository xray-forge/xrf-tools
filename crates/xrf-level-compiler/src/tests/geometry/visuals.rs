use xrf_error::XrfResult;
use xrf_level::{BuildPrjFile, BuildPrjName, BuildPrjShader};
use xrf_math::{Aabb, Vector2d, Vector3d};
use xrf_shaders::{ShaderCompilerFile, ShaderCompilerShader};

use crate::geometry::mesh::geometry_face::GeometryFace;
use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::geometry::split::geometry_splits::GeometrySplits;
use crate::geometry::surface::geometry_basis::GeometryBasis;
use crate::geometry::visual::geometry_fast_path::GeometryFastPath;
use crate::geometry::visual::geometry_visual::GeometryVisual;
use crate::geometry::visual::geometry_visual_builder::GeometryVisualBuilder;
use crate::geometry::visual::geometry_visual_light::GeometryVisualLight;
use crate::geometry::visual::geometry_visual_vertex::GeometryVisualVertex;
use crate::input::compiler_shaders::CompilerShaders;
use crate::light::point::light_color::LightColor;
use crate::tests::geometry::geometry_mesh::project;

fn face(vertices: [u32; 3], material: u16) -> GeometryFace {
  GeometryFace {
    vertices,
    texture_coordinates: [
      Vector2d::new(0.0, 0.0),
      Vector2d::new(1.0, 0.0),
      Vector2d::new(0.0, 1.0),
    ],
    material,
    game_material: 0,
    smoothing: 0,
    source: 0,
  }
}

fn row(count: u32, spacing: f32, material: u16) -> GeometryMesh {
  let mut vertices: Vec<Vector3d> = Vec::new();
  let mut faces: Vec<GeometryFace> = Vec::new();

  for square in 0..count {
    let x: f32 = square as f32 * spacing;
    let base: u32 = vertices.len() as u32;

    vertices.extend([
      Vector3d::new(x, 0.0, 0.0),
      Vector3d::new(x + 1.0, 0.0, 0.0),
      Vector3d::new(x + 1.0, 0.0, 1.0),
      Vector3d::new(x, 0.0, 1.0),
    ]);
    faces.push(face([base, base + 2, base + 1], material));
    faces.push(face([base, base + 3, base + 2], material));
  }

  GeometryMesh {
    bounds: Aabb::from_points(&vertices).expect("a mesh of corners"),
    vertices,
    faces,
  }
}

pub(crate) fn shaders_rendering_material_zero() -> CompilerShaders {
  let shader = |name: &str, flags: u32| ShaderCompilerShader {
    name: String::from(name),
    name_trailing: vec![0; ShaderCompilerShader::NAME_SIZE - name.len()],
    flags,
    vertex_translucency: 0.5,
    vertex_ambient: 0.0,
    lightmap_density: 1.0,
  };
  let library: ShaderCompilerFile = ShaderCompilerFile {
    shaders: vec![
      shader("default", ShaderCompilerShader::RENDERING),
      shader("hidden", ShaderCompilerShader::COLLISION),
    ],
  };
  let named = |name: &str| BuildPrjShader {
    name: BuildPrjName::new(name, BuildPrjName::LONG_SIZE).expect("a name"),
  };
  let mut project: BuildPrjFile = project(&[[0.0; 3]], &[]).expect("a project");

  project.compiler_shaders = vec![named("default"), named("hidden")];
  project.materials[0].compiler_shader = 0;
  project.materials[1].compiler_shader = 1;
  project.materials[2].compiler_shader = 0;

  CompilerShaders::resolve(&project, &library).expect("resolve")
}

#[test]
fn groups_rendered_faces_by_material_in_the_order_faces_first_name_it() {
  let mut mesh: GeometryMesh = row(3, 2.0, 2);

  // Material 1 does not render; material 0 is named after material 2.
  mesh.faces[1].material = 1;
  mesh.faces[4].material = 0;

  let splits: GeometrySplits = GeometrySplits::of(&mesh, &shaders_rendering_material_zero());

  assert_eq!(splits.splits, vec![vec![0, 2, 3, 5], vec![4]]);
}

#[test]
fn cuts_a_split_wider_than_the_limit_at_its_middle_and_keeps_halves_too_wide_to_join() {
  // 160 faces over 80 m, cut once at 40 m into halves too few faces to cut again; joined they would span 80 m, past
  // four thirds of the limit.
  let wide: GeometrySplits = GeometrySplits::of(&row(80, 1.0, 0), &shaders_rendering_material_zero());

  assert_eq!(wide.splits.len(), 2);
  assert!(wide.splits.iter().all(|split| split.len() == 80));
  assert_eq!(wide.splits[0][0], 0, "the lower half holds the first square");

  // Splits of different materials never join.
  let mut mesh: GeometryMesh = row(2, 2.0, 0);

  mesh.faces[2].material = 2;
  mesh.faces[3].material = 2;

  let joined: GeometrySplits = GeometrySplits::of(&mesh, &shaders_rendering_material_zero());

  assert_eq!(
    joined.splits,
    vec![vec![0, 1], vec![2, 3]],
    "different materials stay apart"
  );
}

fn corner(position: [f32; 3], coordinate: [f32; 2], tangent: u8) -> GeometryVisualVertex {
  GeometryVisualVertex {
    position: Vector3d::from(position),
    normal: Vector3d::new(0.0, 1.0, 0.0),
    basis: GeometryBasis {
      tangent: [tangent, 127, 127],
      binormal: [127, 127, 255],
    },
    texture_coordinate: Vector2d::new(coordinate[0], coordinate[1]),
    lightmap_coordinate: None,
    light: LightColor::default(),
  }
}

fn builder(fast_path: GeometryFastPath) -> GeometryVisualBuilder {
  GeometryVisualBuilder::new(
    GeometryVisual::new(
      7,
      0,
      vec![String::from("ground")],
      String::from("default/ground"),
      GeometryVisualLight::Vertex,
    ),
    vec![Vector2d::new(1.0 / 256.0, 1.0 / 256.0)],
    fast_path,
  )
}

#[test]
fn welds_a_visuals_corners_drops_closed_and_repeated_faces_and_keeps_an_opaque_fast_path() -> XrfResult {
  let a = corner([0.0, 0.0, 0.0], [0.0, 0.0], 255);
  let b = corner([1.0, 0.0, 0.0], [1.0, 0.0], 255);
  let c = corner([1.0, 0.0, 1.0], [1.0, 1.0], 255);
  let d = corner([0.0, 0.0, 1.0], [0.0, 1.0], 255);
  let mut opaque: GeometryVisualBuilder = builder(GeometryFastPath::Joined);

  opaque.add_face([a, c, b])?;
  // Shares `a` and `c`, one within a basis step and a coordinate texel of the first `a`.
  opaque.add_face([corner([0.0005, 0.0, 0.0], [0.003, 0.0], 254), d, c])?;
  // A repeat in another order is left out; a face closing on itself takes no vertex.
  opaque.add_face([b, a, c])?;
  opaque.add_face([a, corner([3.0, 0.0, 0.0], [5.0, 5.0], 0), a])?;

  let opaque: GeometryVisual = opaque.build();

  assert_eq!(opaque.vertices.len(), 4);
  assert_eq!(opaque.faces, vec![[0, 1, 2], [0, 3, 1]]);
  assert_eq!((opaque.fast_vertices.len(), opaque.fast_faces.len()), (4, 2));

  // A corner a basis step and a half off, or a texel off, is a vertex of its own; a face with alpha has no fast path.
  let mut alpha: GeometryVisualBuilder = builder(GeometryFastPath::Left);

  alpha.add_face([a, c, b])?;
  alpha.add_face([corner([0.0, 0.0, 0.0], [0.0, 0.0], 252), b, c])?;
  alpha.add_face([corner([0.0, 0.0, 0.0], [0.004, 0.0], 255), d, c])?;

  let alpha: GeometryVisual = alpha.build();

  assert_eq!((alpha.vertices.len(), alpha.faces.len()), (6, 3));
  assert!(alpha.fast_faces.is_empty());

  Ok(())
}

#[test]
fn shifts_each_joined_groups_coordinates_by_the_whole_tiles_at_its_middle() -> XrfResult {
  let mut builder: GeometryVisualBuilder = builder(GeometryFastPath::Joined);

  // One face mapped from 3 to 4 tiles along u, another apart from it from -2 to -1.
  builder.add_face([
    corner([0.0, 0.0, 0.0], [3.0, 0.0], 255),
    corner([1.0, 0.0, 1.0], [4.0, 1.0], 255),
    corner([1.0, 0.0, 0.0], [4.0, 0.0], 255),
  ])?;
  builder.add_face([
    corner([5.0, 0.0, 0.0], [-2.0, 0.0], 255),
    corner([6.0, 0.0, 1.0], [-1.0, 1.0], 255),
    corner([6.0, 0.0, 0.0], [-1.0, 0.0], 255),
  ])?;

  let mut visual: GeometryVisual = builder.build();

  visual.shift_texture_coordinates();

  // The first group's middle is 3.5 along u, and it moves 3 tiles. The second's span reaches up from the smallest
  // positive float, not from its own -1, so its middle is -1 and it moves 1 tile.
  assert_eq!(visual.vertices[0].texture_coordinate, Vector2d::new(0.0, 0.0));
  assert_eq!(visual.vertices[3].texture_coordinate, Vector2d::new(-1.0, 0.0));
  assert_eq!(visual.vertices[4].texture_coordinate, Vector2d::new(0.0, 1.0));

  Ok(())
}

#[test]
fn shifts_groups_a_later_face_joins_as_one() -> XrfResult {
  let mut builder: GeometryVisualBuilder = builder(GeometryFastPath::Joined);
  let (left, right) = (
    corner([1.0, 0.0, 1.0], [1.0, 1.0], 255),
    corner([5.0, 0.0, 0.0], [5.0, 0.0], 255),
  );

  // A face mapped from 0 to 1 tiles along u, one from 5 to 6, then one between them.
  builder.add_face([
    corner([0.0, 0.0, 0.0], [0.0, 0.0], 255),
    left,
    corner([1.0, 0.0, 0.0], [1.0, 0.0], 255),
  ])?;
  builder.add_face([
    right,
    corner([6.0, 0.0, 1.0], [6.0, 1.0], 255),
    corner([6.0, 0.0, 0.0], [6.0, 0.0], 255),
  ])?;
  builder.add_face([left, right, corner([3.0, 0.0, 5.0], [3.0, 0.0], 255)])?;

  let mut visual: GeometryVisual = builder.build();

  visual.shift_texture_coordinates();

  // The span is 0 to 6 along u, its middle 3.
  assert_eq!(
    visual
      .vertices
      .iter()
      .map(|vertex| vertex.texture_coordinate.x)
      .collect::<Vec<_>>(),
    [-3.0, -2.0, -2.0, 2.0, 3.0, 3.0, 0.0]
  );

  Ok(())
}

#[test]
fn refuses_a_vertex_past_what_the_visuals_16_bit_indices_reach() -> XrfResult {
  let mut builder: GeometryVisualBuilder = builder(GeometryFastPath::Joined);

  // The most vertices a visual holds, 65,535, taken by faces far from the last one and from each other.
  for face in 0..u16::MAX / 3 {
    let z: f32 = f32::from(face);

    builder.add_face([
      corner([-100.0, 0.0, z], [0.0, 0.0], 255),
      corner([-101.0, 0.0, z], [0.0, 0.0], 255),
      corner([-102.0, 0.0, z], [0.0, 0.0], 255),
    ])?;
  }

  let error: String = builder
    .add_face([
      corner([0.0, 0.0, 0.0], [0.0, 0.0], 255),
      corner([1.0, 0.0, 0.0], [1.0, 0.0], 255),
      corner([1.0, 0.0, 1.0], [1.0, 1.0], 255),
    ])
    .expect_err("a vertex past the indices is refused")
    .to_string();

  assert!(error.contains("material 7 (default/ground)"), "{error}");

  Ok(())
}
