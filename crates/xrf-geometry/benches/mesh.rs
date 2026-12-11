//! What preparing one split costs as an object compiles, each step once per split in the export's order: its corners
//! packed into vertices, the tangent pass, the cut into children 16-bit indices reach, the vertex cache order, and a
//! progressive object's coarser levels.
//!
//! The split is a character's body: a tube 80 quads around and 39 up, its seam column doubled for the texture, 3,240
//! corners standing for 3,200 places, 6,240 faces, each vertex following two bones.

use std::hint::black_box;

use xrf_bench::{BatchSize, Criterion, Throughput, bench_main};
use xrf_geometry::{
  LevelTolerance, Mesh, MeshLevels, MeshVertex, MeshVertexBone, SplitPartition, TangentBasis, VertexCacheOrder,
  VertexPacker, VertexPacking,
};
use xrf_math::{Aabb, Vector2d, Vector3d};

/// Quads around the tube, and rings up it.
const AROUND: usize = 80;
const RINGS: usize = 40;

/// What three coarser levels of a body may stray by: half a pixel where the engine takes each over.
const TOLERANCES: [LevelTolerance; 3] = [
  LevelTolerance {
    distance: 0.014,
    normal: 0.36,
    weight: 0.24,
  },
  LevelTolerance {
    distance: 0.021,
    normal: 0.55,
    weight: 0.37,
  },
  LevelTolerance {
    distance: 0.039,
    normal: 1.0,
    weight: 0.67,
  },
];

fn corner(column: usize, ring: usize) -> MeshVertex {
  let angle: f32 = column as f32 / AROUND as f32 * std::f32::consts::TAU;
  let radius: f32 = 0.2 + (ring as f32 * 0.3).sin() * 0.03;
  let normal: Vector3d = Vector3d::new(angle.cos(), 0.0, angle.sin());

  MeshVertex {
    position: Vector3d::new(normal.x * radius, ring as f32 * 0.045, normal.z * radius),
    normal,
    tangent: Vector3d::ZERO,
    binormal: Vector3d::ZERO,
    texture_coordinate: Vector2d::new(column as f32 / AROUND as f32, ring as f32 / RINGS as f32),
    bones: vec![
      MeshVertexBone {
        bone: (ring / 10) as u16,
        weight: 0.75,
      },
      MeshVertexBone {
        bone: (ring / 10 + 1) as u16,
        weight: 0.25,
      },
    ],
  }
}

/// Each face's corners, as the export hands them to the packer.
fn faces() -> Vec<[MeshVertex; 3]> {
  let mut faces: Vec<[MeshVertex; 3]> = Vec::with_capacity(AROUND * (RINGS - 1) * 2);

  for column in 0..AROUND {
    for ring in 0..RINGS - 1 {
      let (a, b, c, d) = (
        corner(column, ring),
        corner(column + 1, ring),
        corner(column + 1, ring + 1),
        corner(column, ring + 1),
      );

      faces.push([a.clone(), c.clone(), b]);
      faces.push([a, d, c]);
    }
  }

  faces
}

fn pack(faces: &[[MeshVertex; 3]]) -> VertexPacker {
  let bounds: Aabb = Aabb::from_points(faces.iter().flatten().map(|corner| corner.position)).expect("has corners");
  let mut packer: VertexPacker = VertexPacker::new(&bounds, &VertexPacking::SKELETON);

  for face in faces {
    packer.add_face(&mut face.clone()).expect("packs");
  }

  packer
}

fn bench_mesh(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("mesh");
  let faces: Vec<[MeshVertex; 3]> = faces();
  let packed: Mesh<u32> = pack(&faces).into_mesh();
  let mended: Mesh<u32> = TangentBasis::mend(packed.clone()).expect("mends");
  let child: Mesh<u16> = SplitPartition::cut(mended.clone()).remove(0);

  assert_eq!(packed.faces.len(), faces.len(), "packing drops no face of the tube");
  assert_eq!(
    packed.vertices.len(),
    (AROUND + 1) * RINGS,
    "the seam packs apart, by its texture coordinate"
  );

  let levels: MeshLevels = MeshLevels::build(child.clone(), &TOLERANCES, |_| false);

  assert!(
    levels.windows.len() == 4 && levels.coarser_faces.len() < child.faces.len(),
    "the tube is drawn from coarser levels"
  );

  group.sample_size(20);
  group.throughput(Throughput::Elements(faces.len() as u64));
  group.bench_function("vertex_packer/add_face", |bencher| {
    bencher.iter(|| black_box(pack(black_box(&faces))).get_dropped_faces());
  });
  group.bench_function("tangent_basis/mend", |bencher| {
    bencher.iter_batched(
      || packed.clone(),
      |mesh| black_box(TangentBasis::mend(mesh).expect("mends")),
      BatchSize::LargeInput,
    );
  });
  group.bench_function("split_partition/cut", |bencher| {
    bencher.iter_batched(
      || mended.clone(),
      |mesh| black_box(SplitPartition::cut(mesh)),
      BatchSize::LargeInput,
    );
  });
  group.bench_function("vertex_cache_order/apply", |bencher| {
    bencher.iter_batched(
      || child.clone(),
      |mesh| black_box(VertexCacheOrder::apply(mesh)),
      BatchSize::LargeInput,
    );
  });
  group.bench_function("mesh_levels/build", |bencher| {
    bencher.iter_batched(
      || child.clone(),
      |mesh| black_box(MeshLevels::build(mesh, &TOLERANCES, |_| false)),
      BatchSize::LargeInput,
    );
  });

  group.finish();
}

bench_main!(bench_mesh);
