//! Cost of reading and writing an `.object`.
//!
//! The object is one static mesh of 200² quads, 40,401 points and 80,000 faces, the size of a large prop or a level
//! chunk. Each point has its own UV entry and vertex map reference and lists the faces around it; each face has a
//! smoothing group and corner normals.

use std::hint::black_box;

use xray_chunk::ChunkLayout;
use xray_editable_object::{
  EditableFace, EditableFaceCorner, EditableMesh, EditableObjectFile, EditableSurfaceFaces, EditableVMap,
  EditableVMapKind, EditableVMapPoint, EditableVMapReference,
};
use xrf_bench::{BatchSize, Criterion, Throughput, bench_main};
use xrf_math::{Aabb, Vector3d};

/// Quads along one side of the mesh.
const SIDE: u32 = 200;

fn corner(point: u32) -> EditableFaceCorner {
  EditableFaceCorner {
    point,
    vmap_reference: point,
  }
}

fn mesh() -> EditableMesh {
  let side: u32 = SIDE + 1;
  let points: Vec<Vector3d> = (0..side * side)
    .map(|index| {
      let (x, z): (f32, f32) = ((index / side) as f32, (index % side) as f32);

      Vector3d::new(x * 0.1, (x * 0.3).sin() * (z * 0.2).cos(), z * 0.1)
    })
    .collect();
  let faces: Vec<EditableFace> = (0..SIDE * SIDE)
    .flat_map(|quad| {
      let first: u32 = quad / SIDE * side + quad % SIDE;

      [
        [first, first + 1, first + side],
        [first + side, first + 1, first + side + 1],
      ]
      .map(|corners| EditableFace {
        corners: corners.map(corner),
      })
    })
    .collect();
  let count: u32 = side * side;

  EditableMesh {
    name: String::from("terrain"),
    bounds: Aabb {
      min: Vector3d::new(0.0, -1.0, 0.0),
      max: Vector3d::new(SIDE as f32 * 0.1, 1.0, SIDE as f32 * 0.1),
    },
    flags: EditableMesh::VISIBLE_FLAG,
    options: Some([0, 0]),
    points,
    has_point_faces: true,
    smoothing_groups: Some((0..faces.len() as u32).map(|face| face % 4).collect()),
    corner_normals: Some(vec![[Vector3d::new(0.0, 1.0, 0.0); 3]; faces.len()]),
    vmap_references: (0..count)
      .map(|point| EditableVMapReference {
        points: vec![EditableVMapPoint { vmap: 0, index: point }],
      })
      .collect(),
    surface_faces: vec![EditableSurfaceFaces {
      surface: String::from("default"),
      faces: (0..faces.len() as u32).collect(),
    }],
    vmaps: Some(vec![EditableVMap {
      name: String::from("Texture"),
      dimension: 2,
      kind: EditableVMapKind::Uv,
      values: (0..count)
        .flat_map(|point| [(point / side) as f32 / SIDE as f32, (point % side) as f32 / SIDE as f32])
        .collect(),
      vertex_indices: (0..count).collect(),
      polygon_indices: None,
    }]),
    faces,
    layout: ChunkLayout::default(),
  }
}

fn object() -> EditableObjectFile {
  EditableObjectFile {
    flags: 0,
    flags_size: EditableObjectFile::FLAGS_SIZE,
    class_script: Some(String::new()),
    lods: Some(String::new()),
    meshes: Some(vec![mesh()]),
    surfaces: Some(Vec::new()),
    bones: None,
    embedded_motions: None,
    motion_references: None,
    bone_parts: None,
    actor_transform: None,
    description: None,
    layout: ChunkLayout::default(),
  }
}

fn bench_object(criterion: &mut Criterion) {
  let object: EditableObjectFile = object();
  let bytes: Vec<u8> = object.write_to_bytes().expect("a written object");
  let read: EditableObjectFile = EditableObjectFile::read_from_bytes(bytes.clone()).expect("a readable object");

  assert_eq!(
    read.write_to_bytes().expect("a rewritten object"),
    bytes,
    "the object to come back byte for byte"
  );

  let mesh: &EditableMesh = &object.meshes.as_ref().expect("meshes")[0];
  let mut group = criterion.benchmark_group("object");

  group.throughput(Throughput::Elements(mesh.faces.len() as u64));
  // The read takes the bytes by value, so they are cloned outside the measurement.
  group.bench_function("read", |bencher| {
    bencher.iter_batched(
      || bytes.clone(),
      |bytes| black_box(EditableObjectFile::read_from_bytes(bytes).expect("a readable object")),
      BatchSize::LargeInput,
    );
  });
  group.bench_function("write", |bencher| {
    bencher.iter(|| black_box(black_box(&object).write_to_bytes().expect("a written object").len()));
  });
  group.bench_function("point_faces", |bencher| {
    bencher.iter(|| black_box(black_box(mesh).get_point_faces().expect("point faces").len()));
  });
  group.finish();
}

bench_main!(bench_object);
