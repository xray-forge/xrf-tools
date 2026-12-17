use xrf_error::XrfResult;
use xrf_fs::DirectorySource;
use xrf_job::JobHandle;
use xrf_level::{
  BuildPrjFace, BuildPrjFile, BuildPrjMuModel, LevelFile, LevelGeomSource, LevelVertex, LevelVisual, LevelVisualsChunk,
};
use xrf_math::{Aabb, Vector2d, Vector3d};

use crate::compile::compiler_output::CompilerOutput;
use crate::geometry::level::geometry_level::GeometryLevel;
use crate::geometry::level::geometry_level_request::GeometryLevelRequest;
use crate::geometry::mesh::geometry_face::GeometryFace;
use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::geometry::split::geometry_splits::GeometrySplits;
use crate::geometry::visual::geometry_visual::GeometryVisual;
use crate::input::compiler_texture::CompilerTexture;
use crate::light::bake::light_quality::LightQuality;
use crate::tests::geometry::geometry_mesh::library;
use crate::tests::geometry::level::level_project;
use crate::tests::geometry::visuals::shaders_rendering_material_zero;

/// `count` faces no two of which share a corner's place, each centred on the one point near an end of their box, so no
/// plane across an axis parts them.
fn centre_faces(count: u32) -> GeometryMesh {
  // Whole numbers, whose sums are exact.
  let mut vertices: Vec<Vector3d> = vec![
    Vector3d::new(-400.0, 0.0, 0.0),
    Vector3d::new(-400.0, 0.0, 0.0),
    Vector3d::new(800.0, 0.0, 0.0),
  ];

  for face in 1..count {
    let (x, z): (f32, f32) = ((face % 200 + 1) as f32, (face / 200 + 1) as f32);

    vertices.extend([
      Vector3d::new(x, 0.0, z),
      Vector3d::new(x, 1.0, -z),
      Vector3d::new(-2.0 * x, -1.0, 0.0),
    ]);
  }

  GeometryMesh {
    bounds: Aabb::from_points(&vertices).expect("a mesh of corners"),
    faces: (0..count)
      .map(|face| GeometryFace {
        vertices: [face * 3, face * 3 + 1, face * 3 + 2],
        texture_coordinates: [Vector2d::new(0.0, 0.0); 3],
        material: 0,
        game_material: 0,
        smoothing: 0,
        source: face,
      })
      .collect(),
    vertices,
  }
}

#[test]
fn cuts_a_split_no_plane_halves_only_past_what_one_visual_holds() {
  let limit: u32 = GeometryVisual::FACE_LIMIT as u32;
  let cut = |count: u32| GeometrySplits::of(&centre_faces(count), &shaders_rendering_material_zero()).splits;

  assert_eq!(cut(limit), vec![(0..limit).collect::<Vec<u32>>()], "left as it is");

  let parts: Vec<Vec<u32>> = cut(limit + 1);
  let mut faces: Vec<u32> = parts.concat();

  faces.sort_unstable();
  assert_eq!(parts.iter().map(Vec::len).collect::<Vec<usize>>(), [10_923, 10_923]);
  assert_eq!(faces, (0..=limit).collect::<Vec<u32>>(), "every face once");
}

#[test]
fn orders_the_faces_it_cuts_by_count_along_their_boxs_longest_axis() {
  let mut mesh: GeometryMesh = centre_faces(7);

  // Their centres' `z`, two of them alike; `z` is the longest axis once they are spread.
  for (face, place) in [6.0, 5.0, 4.0, 3.0, 3.0, 1.0, 0.0].into_iter().enumerate() {
    for corner in 0..3 {
      mesh.vertices[face * 3 + corner] = Vector3d::new(0.0, 0.0, place * 10.0);
    }
  }

  assert_eq!(
    GeometrySplits::cut_by_count(&mesh, &[6, 5, 4, 3, 2, 1, 0], 3),
    vec![vec![6, 5, 3], vec![4, 2, 1], vec![0]]
  );
  assert_eq!(GeometrySplits::cut_by_count(&mesh, &[4, 0, 2], 3), vec![vec![4, 0, 2]]);
}

// A model of one face more than a visual holds, compiled, written and read back: its placement stands two trees of its
// material under the one LOD, and every face is in one of them. Its faces share corners, so welding them is quick.
#[test]
fn compiles_a_model_past_what_one_visual_holds_into_several_trees_of_its_material() -> XrfResult {
  const SIDE: u32 = 150;

  let squares: u32 = (GeometryVisual::FACE_LIMIT as u32).div_ceil(2);
  let mut corners: Vec<[[u32; 2]; 3]> = (0..squares)
    .map(|square| [square % SIDE, square / SIDE])
    .flat_map(|[x, z]| {
      [
        [[x, z], [x, z + 1], [x + 1, z]],
        [[x + 1, z], [x, z + 1], [x + 1, z + 1]],
      ]
    })
    .collect();
  let mut file: BuildPrjFile = level_project()?;
  let lod: u16 = file.mu_models[0].lod;

  file.mu_models[0] = BuildPrjMuModel {
    name: String::from("thicket"),
    vertices: (0..=squares / SIDE + 1)
      .flat_map(|z| (0..=SIDE).map(move |x| Vector3d::new(x as f32, 0.0, z as f32)))
      .collect(),
    faces: corners
      .iter()
      .map(|corners| BuildPrjFace {
        vertices: corners.map(|[x, z]| z * (SIDE + 1) + x),
        texture_coordinates: corners.map(|[x, z]| Vector2d::new(x as f32 / 8.0, z as f32 / 8.0)),
        material: 0,
        material_padding: 0,
        game_material: 0,
      })
      .collect(),
    lod,
    smoothing_groups: Some(vec![0; corners.len()]),
  };

  let textures: Vec<CompilerTexture> = vec![CompilerTexture {
    name: String::from("ground"),
    width: 256,
    height: 256,
    has_alpha: false,
    has_image: false,
    is_implicitly_lit: false,
  }];
  let compiled: GeometryLevel = GeometryLevel::compile(
    &GeometryLevelRequest {
      project: &file,
      library: &library(),
      textures: &textures,
      texture_files: &DirectorySource::default(),
      quality: LightQuality::Draft,
      light: None,
      job: &JobHandle::inert(),
    },
    |_| Ok(()),
  )?;
  let level: Vec<u8> = CompilerOutput::encode(|writer| compiled.record.write(writer))?;
  let level: LevelVisualsChunk = LevelFile::read_visuals_from_bytes(level)?.expect("the level's visuals");
  let geometry = LevelGeomSource::open_from_bytes(CompilerOutput::encode(|writer| compiled.geometry.write(writer))?)?;
  let visuals: &[LevelVisual] = &level.visuals;
  let mut trees: Vec<u32> = Vec::new();
  let mut counts: Vec<usize> = Vec::new();
  let mut read: Vec<[[u32; 2]; 3]> = Vec::new();

  for (index, visual) in (0..).zip(visuals).filter(|(_, visual)| visual.tree.is_some()) {
    let container = visual.geometry.as_ref().expect("a tree's geometry");
    let vertices: Vec<LevelVertex> = geometry.read_vertices(
      container.vertex_buffer_id,
      container.vertex_base,
      container.vertex_count,
    )?;
    let indices: Vec<u16> = geometry.read_full_detail_indices(visual)?.expect("a tree's faces");

    trees.push(index);
    counts.push(indices.len() / 3);
    read.extend(indices.as_chunks::<3>().0.iter().map(|face| {
      face.map(|index| {
        let position: &Vector3d = &vertices[usize::from(index)].position;

        [position.x.round() as u32, position.z.round() as u32]
      })
    }));
  }

  for face in corners.iter_mut().chain(&mut read) {
    face.sort_unstable();
  }

  corners.sort_unstable();
  read.sort_unstable();

  assert_eq!(counts, [10_923, 10_923]);
  assert!(read == corners, "every face once");
  assert!(
    visuals
      .iter()
      .any(|visual| visual.lod.is_some() && visual.children == trees),
    "both under the placement's LOD"
  );

  Ok(())
}
