//! What packing a spawned visual for the static scene costs the loader thread that read it, over a visual made here: its
//! submeshes' vertices laid out as the scene's arena holds them, their indices moved past one another, and their
//! clusters or, where it moves with bones, its vertices' links.
//!
//! A visual is [`SUBMESHES`] sheets of [`SIDE`] by [`SIDE`] vertices, a detailed creature's or weapon's order of size.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_renderer_contract::StaticModel;
use xrf_visual::{
  VisualBounds, VisualBufferBuilder, VisualClusterTable, VisualDescription, VisualDrawRange, VisualGeometry,
  VisualPackage, VisualSkin, VisualSubmesh,
};

/// Submeshes of the visual, and vertices along a side of each.
const SUBMESHES: u32 = 3;
const SIDE: u32 = 64;

fn bounds() -> VisualBounds {
  VisualBounds {
    bounding_box: Aabb {
      min: Vector3d::new(0.0, 0.0, 0.0),
      max: Vector3d::new(1.0, 1.0, 1.0),
    },
    bounding_sphere: Sphere {
      center: Vector3d::new(0.5, 0.5, 0.5),
      radius: 1.0,
    },
  }
}

/// A sheet of two triangles a cell, its clusters cut as a rigid visual's are, or its vertices each hung from four bones.
fn sheet(builder: &mut VisualBufferBuilder, is_skinned: bool) -> VisualGeometry {
  let count: u32 = SIDE * SIDE;
  let positions: Vec<[f32; 3]> = (0..count)
    .map(|vertex| {
      let (x, y): (f32, f32) = ((vertex % SIDE) as f32, (vertex / SIDE) as f32);

      [x / SIDE as f32, y / SIDE as f32, (x * 0.3).sin() * (y * 0.2).cos()]
    })
    .collect();
  let directions: Vec<f32> = positions
    .iter()
    .flat_map(|[x, y, z]| {
      let length: f32 = (x * x + y * y + z * z).sqrt().max(1e-3);

      [x / length, y / length, z / length]
    })
    .collect();
  let uvs: Vec<f32> = positions.iter().flat_map(|[x, y, _]| [*x, *y]).collect();
  let indices: Vec<u16> = (0..SIDE - 1)
    .flat_map(|y| (0..SIDE - 1).map(move |x| y * SIDE + x))
    .flat_map(|corner| {
      [
        corner,
        corner + 1,
        corner + SIDE,
        corner + 1,
        corner + SIDE + 1,
        corner + SIDE,
      ]
      .map(|index| index as u16)
    })
    .collect();
  let level: VisualDrawRange = VisualDrawRange {
    start: 0,
    count: indices.len() as u32,
  };

  VisualGeometry {
    vertex_count: count,
    index_count: level.count,
    positions: builder.push_f32_section(positions.as_flattened()),
    normals: builder.push_f32_section(&directions),
    tangents: builder.push_f32_section(&directions),
    binormals: builder.push_f32_section(&directions),
    uvs: builder.push_f32_section(&uvs),
    indices: builder.push_u16_section(&indices),
    skin: is_skinned.then(|| VisualSkin {
      indices: builder.push_u16_section(
        &(0..count)
          .flat_map(|vertex| [vertex % 45, (vertex + 1) % 45, 0, 0].map(|bone| bone as u16))
          .collect::<Vec<u16>>(),
      ),
      weights: builder.push_f32_section(&(0..count).flat_map(|_| [0.75, 0.25, 0.0, 0.0]).collect::<Vec<f32>>()),
    }),
    detail_levels: vec![level],
    clusters: (!is_skinned).then(|| VisualClusterTable::of_levels(&indices, &positions, &[level]).write_into(builder)),
    bounds: bounds(),
  }
}

fn visual(is_skinned: bool) -> VisualPackage {
  let mut builder: VisualBufferBuilder = VisualBufferBuilder::new();
  let submeshes: Vec<VisualSubmesh> = (0..SUBMESHES)
    .map(|index| VisualSubmesh {
      index,
      model_type: 5,
      model_type_label: String::new(),
      texture_name: Some(format!("act\\act_{index}")),
      shader_name: Some(String::from("models\\model")),
      content: sheet(&mut builder, is_skinned).into(),
    })
    .collect();

  VisualPackage {
    description: VisualDescription {
      version: 4,
      model_type: 0,
      model_type_label: String::new(),
      shader_id: 0,
      source_file: None,
      declared_bounds: bounds(),
      computed_bounds: None,
      submeshes,
      bones: Vec::new(),
      motion_refs: Vec::new(),
      embedded_motions: Vec::new(),
      buffer_length: builder.length(),
    },
    buffer: builder.into_buffer(),
  }
}

fn bench(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("static_model");

  group.sample_size(20).measurement_time(Duration::from_secs(3));
  group.throughput(Throughput::Elements(u64::from(SUBMESHES * SIDE * SIDE)));

  for (name, is_skinned) in [("rigid", false), ("skinned", true)] {
    let package: VisualPackage = visual(is_skinned);
    let packed: StaticModel = StaticModel::pack_at(&package, &[], 0, 0.0);

    assert_eq!(packed.parts.len(), SUBMESHES as usize, "every submesh packs");
    assert_eq!(
      packed.skin.is_some(),
      is_skinned,
      "only a skinned visual keeps its links"
    );

    group.bench_function(BenchmarkId::new("pack", name), |bencher| {
      bencher.iter(|| StaticModel::pack_at(black_box(&package), &[], 0, 0.0));
    });
  }

  group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
