//! What writing a visual's geometry costs, once per child as an object compiles: a skinned child's vertices, and a
//! rigid visual's static ones.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::ChunkWriter;
use xrf_math::Vector3d;
use xrf_ogf::{OgfFvf, OgfGeometry, OgfStaticVertex, OgfTextureCoordinates, OgfVertex, OgfVertexLink, OgfVertexLinks};

/// Vertices and indices of the bench child, the shipped progressive children's four-link mean.
const VERTICES: usize = 3_200;
const INDICES: usize = 78_000;

/// `D3DFVF_XYZ | D3DFVF_NORMAL | D3DFVF_TEX1`, the layout a rigid object compiles to.
const STATIC_FORMAT: u32 = 0x002 | 0x010 | 0x100;

fn indices() -> Vec<u16> {
  (0..INDICES).map(|index| (index % VERTICES) as u16).collect()
}

fn skinned_vertices() -> Vec<OgfVertex> {
  (0..VERTICES)
    .map(|index| {
      let at: f32 = index as f32 * 0.001;

      OgfVertex {
        position: Vector3d::new(at, 1.0 + at, -at),
        normal: Vector3d::Y,
        tangent: Vector3d::X,
        binormal: Vector3d::Z,
        texture_u: at,
        texture_v: 1.0 - at,
        links: OgfVertexLinks::from_slice(
          &(0..4)
            .map(|link| OgfVertexLink {
              bone: ((index + link) % 31) as u16,
              weight: 0.25,
            })
            .collect::<Vec<OgfVertexLink>>(),
        ),
      }
    })
    .collect()
}

fn static_vertices() -> Vec<OgfStaticVertex> {
  (0..VERTICES)
    .map(|index| {
      let at: f32 = index as f32 * 0.001;

      OgfStaticVertex {
        position: Vector3d::new(at, 1.0 + at, -at),
        normal: Some(Vector3d::Y),
        point_size: None,
        diffuse: None,
        specular: None,
        texture_coordinates: OgfTextureCoordinates::from_sets(&[&[at, 1.0 - at]]),
      }
    })
    .collect()
}

fn bench_geometry(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("geometry");
  let indices: Vec<u16> = indices();
  let skinned: Vec<OgfVertex> = skinned_vertices();
  let format: OgfFvf = OgfFvf::from_raw(STATIC_FORMAT).expect("decodes the format");
  let statics: Vec<OgfStaticVertex> = static_vertices();

  group.throughput(Throughput::Elements(VERTICES as u64));
  group.bench_function("write_skinned", |bencher| {
    bencher.iter(|| {
      let mut writer: ChunkWriter = ChunkWriter::new();

      OgfGeometry::write_skinned(&mut writer, black_box(&skinned), black_box(&indices)).expect("writes");
      black_box(writer.into_bytes())
    });
  });
  group.bench_function("write_static", |bencher| {
    bencher.iter(|| {
      let mut writer: ChunkWriter = ChunkWriter::new();

      OgfGeometry::write_static(&mut writer, &format, black_box(&statics), black_box(&indices)).expect("writes");
      black_box(writer.into_bytes())
    });
  });

  group.finish();
}

criterion_group! {
  name = benches;
  config = Criterion::default().sample_size(20);
  targets = bench_geometry
}
criterion_main!(benches);
