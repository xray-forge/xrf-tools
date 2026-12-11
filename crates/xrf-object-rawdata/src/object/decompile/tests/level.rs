use xrf_editable_object::{EditableMesh, EditableObjectFile, EditableSurface, EditableVMap};
use xrf_error::XrfResult;
use xrf_level::LevelVertex;
use xrf_math::{Vector2d, Vector3d};

use crate::object::decompile::geometry::source::level_visual_geometry::LevelVisualGeometry;
use crate::object::decompile::geometry::source::surface_dress::SurfaceDress;
use crate::object::decompile::object_decompiler::ObjectDecompiler;

// The normal stored as xrLC stores it, a byte a component, `(n + 1) * 127.5` truncated.
fn vertex(position: [f32; 3], normal: [f32; 3]) -> LevelVertex {
  let byte = |component: f32| ((component + 1.0) * 127.5) as u8;
  let normal: Vector3d =
    LevelVertex::decode_direction([byte(normal[2]), byte(normal[1]), byte(normal[0]), 0]).direction;

  LevelVertex {
    position: Vector3d::from(position),
    normal,
    tangent: None,
    binormal: None,
    texture_coordinate: Vector2d::new(position[0], position[2]),
    lightmap_coordinate: None,
    color: None,
    hemi: 0,
  }
}

fn visual(texture: &str, vertices: Vec<LevelVertex>, indices: Vec<u16>) -> LevelVisualGeometry {
  LevelVisualGeometry {
    texture: String::from(texture),
    shader: String::from("def_shaders\\def_vertex"),
    dress: SurfaceDress::default(),
    vertices,
    indices,
  }
}

fn decompile(geometry: &[LevelVisualGeometry]) -> XrfResult<EditableObjectFile> {
  Ok(ObjectDecompiler::decompile_level_geometry(geometry)?.object)
}

fn mesh(object: &EditableObjectFile) -> &EditableMesh {
  &object.meshes.as_ref().expect("Expect a mesh")[0]
}

const UP: [f32; 3] = [0.0, 1.0, 0.0];
const DOWN: [f32; 3] = [0.0, -1.0, 0.0];

#[test]
fn folds_a_mirror_one_quantisation_step_off_into_a_two_sided_face() -> XrfResult {
  // Up stores as (127, 255, 127), down as (127, 0, 127): each zero truncates to the step below it, so the mirror's
  // normal turned around stands one step from the face's, as every mirrored corner of the vanilla levels does.
  let [a, b, c] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
  let object: EditableObjectFile = decompile(&[visual(
    "wood\\wood_plank6",
    vec![
      vertex(a, UP),
      vertex(b, UP),
      vertex(c, UP),
      vertex(a, DOWN),
      vertex(b, DOWN),
      vertex(c, DOWN),
    ],
    vec![0, 1, 2, 5, 4, 3],
  )])?;
  let surfaces: &[EditableSurface] = object.surfaces.as_deref().expect("Expect surfaces");

  // One two-sided face, which a mesh of nothing else gives back halved for the Level Editor.
  assert_eq!(mesh(&object).faces.len(), 2);
  assert!(surfaces.len() == 1 && surfaces[0].is_two_sided());

  Ok(())
}

#[test]
fn smooths_a_seam_one_step_apart_and_keeps_a_hard_edge_hard() -> XrfResult {
  // A quad split along `a c` at a seam, each half its own vertices: one smoothed normal stored a step apart on either
  // side, or two faces meeting at a hard edge.
  let [a, b, c, d] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0], [0.0, 0.0, 1.0]];
  let seam = |other: [f32; 3]| {
    visual(
      "wood\\wood_plank6",
      vec![
        vertex(a, UP),
        vertex(b, UP),
        vertex(c, UP),
        vertex(a, other),
        vertex(c, other),
        vertex(d, other),
      ],
      vec![0, 1, 2, 3, 4, 5],
    )
  };
  // One step off up in x and z, as two corners of one smoothed normal can come back.
  let step_off: [f32; 3] = [1.0 / 127.5, 1.0, 1.0 / 127.5];
  let soft: EditableObjectFile = decompile(&[seam(step_off)])?;

  assert_eq!(mesh(&soft).points.len(), 4);
  assert_eq!(mesh(&soft).smoothing_groups, Some(vec![0b011, 0b110]));

  let hard: EditableObjectFile = decompile(&[seam([0.0, 0.0, 1.0])])?;

  assert_eq!(
    mesh(&hard).smoothing_groups,
    Some(vec![
      EditableMesh::FLAT_FACE_SMOOTHING,
      EditableMesh::FLAT_FACE_SMOOTHING
    ])
  );

  Ok(())
}

#[test]
fn takes_the_visuals_of_one_texture_and_shader_as_one_surface_welded_across_them() -> XrfResult {
  // Two halves of a quad in two visuals of one texture, and a third visual of another texture beside them.
  let [a, b, c, d, e] = [
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [1.0, 0.0, 1.0],
    [0.0, 0.0, 1.0],
    [2.0, 0.0, 0.0],
  ];
  let object: EditableObjectFile = decompile(&[
    visual(
      "wood\\wood_plank6",
      vec![vertex(a, UP), vertex(b, UP), vertex(c, UP)],
      vec![0, 1, 2],
    ),
    visual(
      "ston\\ston_stena",
      vec![vertex(b, UP), vertex(e, UP), vertex(c, UP)],
      vec![0, 1, 2],
    ),
    visual(
      "wood\\wood_plank6",
      vec![vertex(a, UP), vertex(c, UP), vertex(d, UP)],
      vec![0, 1, 2],
    ),
  ])?;
  let mesh: &EditableMesh = mesh(&object);

  assert_eq!(
    object
      .surfaces
      .iter()
      .flatten()
      .map(|surface| surface.texture.as_str())
      .collect::<Vec<_>>(),
    ["wood\\wood_plank6", "ston\\ston_stena"]
  );
  assert_eq!(
    mesh
      .surface_faces
      .iter()
      .map(|faces| faces.faces.len())
      .collect::<Vec<_>>(),
    [2, 1]
  );
  assert_eq!(mesh.points.len(), 5);
  assert_eq!(object.flags, 0);
  assert!(object.bones.is_none());

  Ok(())
}

#[test]
fn refuses_an_index_past_a_visuals_vertices() {
  let error: String = ObjectDecompiler::decompile_level_geometry(&[visual(
    "wood\\wood_plank6",
    vec![vertex([0.0; 3], UP)],
    vec![0, 0, 7],
  )])
  .expect_err("Expect the visual refused")
  .to_string();

  assert!(error.contains("Index 7"), "{error}");
}

// The Level Editor refuses a mesh of fewer than 4 points and 2 faces.
#[test]
fn halves_a_lone_triangle_the_level_editor_would_refuse() -> XrfResult {
  let [a, b, c] = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
  let area = |mesh: &EditableMesh| -> f32 {
    mesh
      .faces
      .iter()
      .map(|face| {
        let [p, q, r] = face.corners.map(|corner| mesh.points[corner.point as usize]);

        0.5 * (&q - &p).cross(&(&r - &p)).length()
      })
      .sum()
  };

  let one_sided: EditableObjectFile = decompile(&[visual(
    "wood\\wood_plank6",
    vec![vertex(a, UP), vertex(b, UP), vertex(c, UP)],
    vec![0, 2, 1],
  )])?;

  assert_eq!((mesh(&one_sided).points.len(), mesh(&one_sided).faces.len()), (4, 2));
  assert!(
    mesh(&one_sided).points.contains(&Vector3d::new(1.0, 0.0, 0.5)),
    "halved through the longest edge's middle"
  );
  assert!((area(mesh(&one_sided)) - 1.0).abs() < 1e-6);

  let two_sided: EditableObjectFile = decompile(&[visual(
    "wood\\wood_plank6",
    vec![
      vertex(a, UP),
      vertex(b, UP),
      vertex(c, UP),
      vertex(a, DOWN),
      vertex(b, DOWN),
      vertex(c, DOWN),
    ],
    vec![0, 2, 1, 3, 4, 5],
  )])?;

  assert_eq!((mesh(&two_sided).points.len(), mesh(&two_sided).faces.len()), (4, 2));
  assert!(
    two_sided
      .surfaces
      .as_deref()
      .unwrap_or_default()
      .iter()
      .all(EditableSurface::is_two_sided)
  );

  Ok(())
}

// Two-sided faces of the plane running to vanilla pripyat's eastern edge, as `level.geom` stores them: every corner at
// one base coordinate, which xrLC refuses as a face mapped to a point.
#[test]
fn spreads_the_base_coordinates_of_a_face_stored_mapped_to_a_point() -> XrfResult {
  let points: [[f32; 3]; 5] = [
    [700.0, -9.46222, 1.259_250_2],
    [694.625, -9.46222, 5.571_75],
    [700.0, -9.46222, 11.1111],
    [694.625, -9.46222, -4.2801],
    [700.0, -9.46222, -8.5926],
  ];
  let stored: Vector2d = Vector2d::new(1.0 / 1024.0, 31.75);
  let corner = |point: usize, normal: [f32; 3]| LevelVertex {
    texture_coordinate: stored,
    ..vertex(points[point], normal)
  };
  let object: EditableObjectFile = decompile(&[visual(
    "terrain\\terrain_pripyat",
    (0..5)
      .map(|point| corner(point, UP))
      .chain((0..5).map(|point| corner(point, DOWN)))
      .collect(),
    vec![0, 1, 2, 3, 0, 4, 7, 6, 5, 9, 5, 8],
  )])?;
  let mesh: &EditableMesh = mesh(&object);
  let vmaps: &[EditableVMap] = mesh.vmaps.as_deref().unwrap_or_default();
  let uv = |reference: u32| -> Vector2d {
    let entry = &mesh.vmap_references[reference as usize].points[0];
    let values: &[f32] = &vmaps[entry.vmap as usize].values;

    Vector2d::new(values[entry.index as usize * 2], values[entry.index as usize * 2 + 1])
  };

  assert_eq!(mesh.faces.len(), 2, "each face folded with its mirror");
  assert!(
    object
      .surfaces
      .as_deref()
      .unwrap_or_default()
      .iter()
      .all(EditableSurface::is_two_sided)
  );

  for face in &mesh.faces {
    let [a, b, c] = face.corners.map(|corner| uv(corner.vmap_reference));
    let distance = |first: &Vector2d, second: &Vector2d| (first.x - second.x).hypot(first.y - second.y);
    let span: f32 = distance(&a, &b) + distance(&b, &c) + distance(&c, &a);

    assert!(span >= 0.5 / 4096.0, "a span xrLC takes, not {span}");
    assert!(span <= 1.0 / 1024.0, "a span of a texel at most, not {span}");
    assert!(
      [a, b, c].iter().all(|uv| distance(uv, &stored) <= 1.0 / 1024.0),
      "near the stored coordinate"
    );
  }

  Ok(())
}

#[test]
fn folds_a_bare_triangle_with_its_mirror_whichever_corner_either_starts_at() -> XrfResult {
  let [a, b, c] = [[3.0, 0.0, 1.0], [0.0, 2.0, 0.0], [3.0, 0.0, 0.0]].map(Vector3d::from);

  for (face, mirror) in [([a, b, c], [a, c, b]), ([b, c, a], [c, b, a]), ([c, a, b], [b, a, c])] {
    let object: EditableObjectFile = decompile(&LevelVisualGeometry::of_triangles(
      "prop\\prop_fake_occ",
      "default",
      &SurfaceDress::default(),
      &[face, mirror],
    ))?;

    let sides: Vec<bool> = object
      .surfaces
      .iter()
      .flatten()
      .map(EditableSurface::is_two_sided)
      .collect();

    assert_eq!(sides, [true], "{face:?} with {mirror:?}");
  }

  Ok(())
}
