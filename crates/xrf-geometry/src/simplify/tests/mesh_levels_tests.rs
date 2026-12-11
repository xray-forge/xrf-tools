use xrf_math::glam::Vec3;
use xrf_math::{Vector2d, Vector3d};

use crate::mesh::mesh::Mesh;
use crate::mesh::mesh_vertex::MeshVertex;
use crate::mesh::mesh_vertex_bone::MeshVertexBone;
use crate::progressive::progressive_window::ProgressiveWindow;
use crate::simplify::level_tolerance::LevelTolerance;
use crate::simplify::mesh_levels::MeshLevels;
use crate::simplify::surface::surface_point::SurfacePoint;

/// Quads along each side of a sheet.
const QUADS: u16 = 16;

const TOLERANCES: [LevelTolerance; 2] = [tolerance(0.05), tolerance(0.2)];

const fn tolerance(distance: f32) -> LevelTolerance {
  LevelTolerance {
    distance,
    normal: 0.5,
    weight: 0.25,
  }
}

/// A sheet of unit quads raised to `height`, its texture two units a tile.
fn sheet(height: impl Fn(f32, f32) -> f32) -> Mesh<u16> {
  let side: u16 = QUADS + 1;

  Mesh {
    vertices: (0..side * side)
      .map(|index| {
        let (x, z) = (f32::from(index % side), f32::from(index / side));

        MeshVertex {
          position: Vector3d::new(x, height(x, z), z),
          normal: Vector3d::Y,
          tangent: Vector3d::X,
          binormal: Vector3d::Z,
          texture_coordinate: Vector2d::new(x / 2.0, z / 2.0),
          bones: vec![MeshVertexBone { bone: 0, weight: 1.0 }],
        }
      })
      .collect(),
    faces: (0..QUADS * QUADS)
      .flat_map(|quad| {
        let a: u16 = quad / QUADS * side + quad % QUADS;

        [[a, a + side, a + 1], [a + 1, a + side, a + side + 1]]
      })
      .collect(),
  }
}

/// `mesh` cut along `x = QUADS / 2`, the vertices on the line standing twice and `far` applied to the far side's.
fn cut(mut mesh: Mesh<u16>, far: impl Fn(&mut MeshVertex)) -> Mesh<u16> {
  let line: f32 = f32::from(QUADS / 2);
  let mut copies: Vec<u16> = (0..mesh.vertices.len() as u16).collect();

  for index in 0..mesh.vertices.len() {
    let x: f32 = mesh.vertices[index].position.x;

    if x == line {
      copies[index] = mesh.vertices.len() as u16;
      mesh.vertices.push(mesh.vertices[index].clone());
      far(mesh.vertices.last_mut().expect("the copy was pushed"));
    } else if x > line {
      far(&mut mesh.vertices[index]);
    }
  }

  for face in &mut mesh.faces {
    if face
      .iter()
      .any(|vertex| mesh.vertices[usize::from(*vertex)].position.x > line)
    {
      *face = face.map(|vertex| copies[usize::from(vertex)]);
    }
  }

  mesh
}

fn levels_of(mesh: Mesh<u16>) -> MeshLevels {
  MeshLevels::build(mesh, &TOLERANCES, |_| false)
}

/// Each level's faces as corners.
fn corners(levels: &MeshLevels) -> Vec<Vec<[&MeshVertex; 3]>> {
  let faces: Vec<[u16; 3]> = [&levels.mesh.faces[..], &levels.coarser_faces].concat();

  levels
    .windows
    .iter()
    .map(|window| {
      let start: usize = window.offset as usize / 3;

      faces[start..start + usize::from(window.triangles)]
        .iter()
        .map(|face| {
          assert!(
            face.iter().all(|vertex| *vertex < window.vertices),
            "a level reads a prefix"
          );

          face.map(|vertex| &levels.mesh.vertices[usize::from(vertex)])
        })
        .collect()
    })
    .collect()
}

fn positions(face: &[&MeshVertex; 3]) -> [Vec3; 3] {
  face.map(|vertex| Vec3::from(vertex.position))
}

/// The area `faces` cover, each counted by how far it faces up.
fn area(faces: &[[&MeshVertex; 3]]) -> f32 {
  faces
    .iter()
    .map(|face| {
      let [a, b, c] = positions(face);

      (b - a).cross(c - a).y / 2.0
    })
    .sum()
}

#[test]
fn draws_a_flat_sheet_from_two_faces() {
  let mesh: Mesh<u16> = sheet(|_, _| 0.0);
  let levels: MeshLevels = levels_of(mesh.clone());

  // The second level has no face left to drop, so it draws the first one's run.
  assert_eq!(
    levels.windows,
    [
      ProgressiveWindow {
        offset: 0,
        triangles: 512,
        vertices: 289
      },
      ProgressiveWindow {
        offset: 1536,
        triangles: 2,
        vertices: 4
      },
      ProgressiveWindow {
        offset: 1536,
        triangles: 2,
        vertices: 4
      }
    ]
  );
  assert_eq!(area(&corners(&levels)[1]), 256.0);

  let before: Vec<[Vector3d; 3]> = mesh
    .faces
    .iter()
    .map(|face| face.map(|vertex| mesh.vertices[usize::from(vertex)].position))
    .collect();
  let whole: Vec<[Vector3d; 3]> = corners(&levels)[0]
    .iter()
    .map(|face| face.map(|vertex| vertex.position))
    .collect();

  assert_eq!(whole, before, "the whole child's faces stand as they came");
}

#[test]
fn keeps_every_vertex_of_a_wave_within_the_levels_tolerance() {
  let levels: MeshLevels = levels_of(sheet(|x, z| (x * 0.7).sin() * 0.4 + (z * 0.4).cos() * 0.6));
  let drawn: Vec<Vec<[&MeshVertex; 3]>> = corners(&levels);

  assert!(
    drawn[0].len() > drawn[1].len() && drawn[1].len() > drawn[2].len(),
    "{:?}",
    levels.windows
  );

  for (faces, tolerance) in drawn[1..].iter().zip(TOLERANCES) {
    for vertex in &levels.mesh.vertices {
      let place: Vec3 = Vec3::from(vertex.position);
      let distance: f32 = faces
        .iter()
        .map(|face| SurfacePoint::nearest(positions(face), place).position.distance(place))
        .fold(f32::MAX, f32::min);

      assert!(distance <= tolerance.distance, "{place} stands {distance} off");
    }
  }
}

#[test]
fn collapses_the_sides_of_a_texture_seam_apart() {
  let levels: MeshLevels = levels_of(cut(sheet(|_, _| 0.0), |vertex| {
    vertex.texture_coordinate.x = vertex.texture_coordinate.x * -0.5 + 9.3;
  }));

  for faces in &corners(&levels)[1..] {
    assert_eq!((faces.len(), area(faces)), (4, 256.0));

    for face in faces {
      let is_far = |vertex: &MeshVertex| vertex.texture_coordinate.x > 4.0;

      assert!(face.iter().all(|vertex| is_far(vertex) == is_far(face[0])), "{face:?}");
    }
  }
}

#[test]
fn keeps_what_follows_another_bone_apart() {
  let levels: MeshLevels = levels_of(cut(sheet(|_, _| 0.0), |vertex| vertex.bones[0].bone = 1));

  for faces in &corners(&levels)[1..] {
    assert_eq!(faces.len(), 4);

    for face in faces {
      assert!(
        face.iter().all(|vertex| vertex.bones == face[0].bones),
        "{face:?} follows two bones"
      );
    }
  }
}

#[test]
fn keeps_every_vertex_another_child_goes_on_from() {
  let levels: MeshLevels = MeshLevels::build(sheet(|_, _| 0.0), &TOLERANCES, |vertex| vertex.position.x == 0.0);

  for faces in corners(&levels) {
    for z in 0..=QUADS {
      let edge: Vector3d = Vector3d::new(0.0, 0.0, f32::from(z));

      assert!(faces.iter().flatten().any(|vertex| vertex.position == edge), "{edge:?}");
    }
  }
}

#[test]
fn leaves_a_mesh_no_level_is_worth_as_it_came() {
  let mut mesh: Mesh<u16> = sheet(|_, _| 0.0);

  // Four corners of one quad, its other vertices unused.
  mesh.faces.truncate(2);

  let levels: MeshLevels = levels_of(mesh.clone());

  assert_eq!(levels.mesh, mesh);
  assert!(levels.windows.is_empty() && levels.coarser_faces.is_empty());
}
