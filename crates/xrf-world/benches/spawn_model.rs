//! Loader-thread cost of packing a spawned visual for the static scene, over a generated visual.
//!
//! The visual is [`SUBMESHES`] sheets of [`SIDE`] by [`SIDE`] vertices, about the size of a detailed creature or
//! weapon.
//!
//! `stand` measures a spawned object's whole path: a progressive visual of [`LEVELS`] detail levels is posed from its
//! bind pose, then packed at its finest level.

use std::hint::black_box;
use std::sync::Arc;
use std::time::Duration;

use xrf_bench::{BenchmarkId, Criterion, Throughput, bench_main};
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_mesh::MeshSkin;
use xrf_renderer_contract::StaticModel;
use xrf_visual::{
  VisualBone, VisualBounds, VisualDescription, VisualDrawRange, VisualGeometry, VisualMesh, VisualPackage, VisualPoser,
  VisualRestPose, VisualSubmesh, VisualTransform,
};
use xrf_world::WorldSpawnModel;

/// Submeshes of the visual, and vertices along a side of each in `SIDE`.
const SUBMESHES: u32 = 3;
const SIDE: u32 = 64;

/// Detail levels of a progressive sheet, each one triangle fewer than the one before.
const LEVELS: u32 = 100;

/// Bones of a skinned sheet.
const BONES: u32 = 45;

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

/// Builds a sheet of two triangles a cell, either rigid or with each vertex linked to four bones.
fn sheet(is_skinned: bool, levels: u32) -> (VisualGeometry, VisualMesh) {
  let count: u32 = SIDE * SIDE;
  let positions: Vec<[f32; 3]> = (0..count)
    .map(|vertex| {
      let (x, y): (f32, f32) = ((vertex % SIDE) as f32, (vertex / SIDE) as f32);

      [x / SIDE as f32, y / SIDE as f32, (x * 0.3).sin() * (y * 0.2).cos()]
    })
    .collect();
  let directions: Vec<[f32; 3]> = positions
    .iter()
    .map(|[x, y, z]| {
      let length: f32 = (x * x + y * y + z * z).sqrt().max(1e-3);

      [x / length, y / length, z / length]
    })
    .collect();
  let uvs: Vec<[f32; 2]> = positions.iter().map(|[x, y, _]| [*x, *y]).collect();
  let indices: Vec<u32> = (0..SIDE - 1)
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
    })
    .collect();
  let levels: Vec<VisualDrawRange> = (0..levels)
    .map(|level| VisualDrawRange {
      start: level * 3,
      count: indices.len() as u32 - level * 3,
    })
    .collect();

  (
    VisualGeometry {
      vertex_count: count,
      index_count: indices.len() as u32,
      is_skinned,
      detail_levels: levels,
      bounds: bounds(),
    },
    VisualMesh {
      positions,
      normals: directions.clone(),
      tangents: directions.clone(),
      binormals: directions,
      uvs,
      skin: is_skinned.then(|| MeshSkin {
        bones: (0..count)
          .map(|vertex| [vertex % BONES, (vertex + 1) % BONES, 0, 0].map(|bone| bone as u16))
          .collect(),
        weights: vec![[0.75, 0.25, 0.0, 0.0]; count as usize],
      }),
      indices,
    },
  )
}

fn model(package: VisualPackage) -> WorldSpawnModel {
  WorldSpawnModel {
    name: String::new(),
    package,
    materials: Vec::new(),
    skeleton: None,
  }
}

fn visual(is_skinned: bool, levels: u32) -> VisualPackage {
  // Each part has arrays of its own, as those of a real model do.
  let (geometries, meshes): (Vec<VisualGeometry>, Vec<VisualMesh>) =
    (0..SUBMESHES).map(|_| sheet(is_skinned, levels)).unzip();
  let submeshes: Vec<VisualSubmesh> = (0..SUBMESHES)
    .zip(geometries)
    .map(|(index, geometry)| VisualSubmesh {
      index,
      model_type: 5,
      model_type_label: String::new(),
      texture_name: Some(format!("act\\act_{index}")),
      shader_name: Some(String::from("models\\model")),
      content: geometry.into(),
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
      bones: bones(),
      motion_refs: Vec::new(),
      embedded_motions: Vec::new(),
    },
    meshes: meshes.into_iter().map(|it| Some(Arc::new(it))).collect(),
  }
}

/// Returns the bones of a skinned sheet, each bound where the visual stands.
fn bones() -> Vec<VisualBone> {
  (0..BONES)
    .map(|bone| VisualBone {
      bind_transform: Some(VisualTransform::of_spawn(&Vector3d::ZERO, &Vector3d::ZERO)),
      name: format!("bone_{bone}"),
      parent: String::new(),
      parent_index: None,
    })
    .collect()
}

/// Returns a pose that turns and raises every bone differently.
fn pose() -> VisualRestPose {
  let transforms: Vec<VisualTransform> = (0..BONES)
    .map(|bone| {
      let turn: f32 = bone as f32 * 0.05;

      VisualTransform::of_spawn(&Vector3d::new(0.0, turn, 0.0), &Vector3d::new(turn, 0.0, turn))
    })
    .collect();

  VisualRestPose {
    names: (0..BONES).map(|bone| format!("bone_{bone}")).collect(),
    transforms,
  }
}

fn bench(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("spawn_model");

  group.sample_size(20).measurement_time(Duration::from_secs(3));
  group.throughput(Throughput::Elements(u64::from(SUBMESHES * SIDE * SIDE)));

  for (name, is_skinned) in [("rigid", false), ("skinned", true)] {
    let model: WorldSpawnModel = model(visual(is_skinned, 1));
    let packed: StaticModel = model.pack(0, 0.0);

    assert_eq!(packed.parts.len(), SUBMESHES as usize, "every submesh packs");
    assert_eq!(
      packed.skin.is_some(),
      is_skinned,
      "only a skinned visual keeps its links"
    );

    group.bench_function(BenchmarkId::new("pack", name), |bencher| {
      bencher.iter(|| black_box(&model).pack(0, 0.0));
    });
  }

  let progressive: VisualPackage = visual(true, LEVELS);
  let pose: VisualRestPose = pose();
  let stand = || model(VisualPoser::pose(black_box(&progressive), Some(&pose))).pack(0, 0.0);
  let stood: StaticModel = stand();

  assert!(stood.skin.is_none(), "a posed visual's skin is baked away");
  assert_ne!(
    stood.words,
    model(progressive.clone()).pack(0, 0.0).words,
    "the pose to move its vertices"
  );

  group.bench_function("stand", |bencher| bencher.iter(stand));
  group.finish();
}

bench_main!(bench);
