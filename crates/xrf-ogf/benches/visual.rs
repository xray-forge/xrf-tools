//! What reading a visual costs: whole, as the gamedata verifier, the editor and the decompiler read one per mesh, an
//! animated one and a static prop; its skeleton alone, as a level's spawns read theirs; its motion references; and
//! normalizing it, as `ogf fix` does per file.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_math::{Aabb, Cylinder, Obb, Sphere, Vector3d};
use xrf_ogf::{
  OgfBone, OgfBoneIkData, OgfBonesChunk, OgfChildrenChunk, OgfDescriptionChunk, OgfDescriptionTimeWidth, OgfFile,
  OgfFvf, OgfGeometry, OgfHeaderChunk, OgfIkDataChunk, OgfJointIkData, OgfKinematicsChunk, OgfModelType,
  OgfNormalization, OgfSkeleton, OgfSlideWindow, OgfStaticVertex, OgfSwiDataChunk, OgfTextureChunk,
  OgfTextureCoordinates, OgfUserDataChunk, OgfVertex, OgfVertexLink, OgfVertexLinks,
};
use xrf_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind, SkeletonJointKind, SkeletonJointLimit};

/// Bones of the bench skeleton, about the shipped animated visuals' mean (31).
const BONES: usize = 31;

/// The two children of the bench visual, as the shipped animated visuals' most common pair: a progressive mesh of
/// four-link vertices, then a static one of single-link vertices.
const PROGRESSIVE_VERTICES: usize = 3_200;
const PROGRESSIVE_INDICES: usize = 78_000;
const PROGRESSIVE_WINDOWS: usize = 720;
const STATIC_VERTICES: usize = 2_400;
const STATIC_INDICES: usize = 5_900;

/// `D3DFVF_XYZ | D3DFVF_NORMAL | D3DFVF_TEX1`, the layout a rigid object compiles to.
const STATIC_FORMAT: u32 = 0x002 | 0x010 | 0x100;

fn chunk<C: ChunkReadWrite>(writer: &mut ChunkWriter, id: u32, value: &C) {
  let mut chunk: ChunkWriter = ChunkWriter::new();

  chunk.write_xr(value).expect("writes");
  chunk.flush_chunk_into(writer, id).expect("frames");
}

fn header(model_type: OgfModelType) -> OgfHeaderChunk {
  OgfHeaderChunk {
    version: 4,
    model_type: model_type.to_raw(),
    shader_id: 0,
    bounding_box: Aabb {
      min: Vector3d::new(-1.0, 0.0, -1.0),
      max: Vector3d::new(1.0, 2.0, 1.0),
    },
    bounding_sphere: Sphere {
      center: Vector3d::new(0.0, 1.0, 0.0),
      radius: 1.5,
    },
  }
}

/// `count` vertices of `links` links each, every float distinct.
fn vertices(count: usize, links: usize) -> Vec<OgfVertex> {
  (0..count)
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
          &(0..links)
            .map(|link| OgfVertexLink {
              bone: ((index + link) % BONES) as u16,
              weight: 1.0 / links as f32,
            })
            .collect::<Vec<OgfVertexLink>>(),
        ),
      }
    })
    .collect()
}

/// One child visual's chunks: its header, texture, geometry and, for a progressive one, its slide windows.
fn child(model_type: OgfModelType, vertices: &[OgfVertex], indices: usize, windows: usize) -> Vec<u8> {
  let mut writer: ChunkWriter = ChunkWriter::new();
  let indices: Vec<u16> = (0..indices).map(|index| (index % vertices.len()) as u16).collect();

  chunk(&mut writer, OgfHeaderChunk::CHUNK_ID, &header(model_type));
  chunk(
    &mut writer,
    OgfTextureChunk::CHUNK_ID,
    &OgfTextureChunk {
      texture_name: String::from("act\\act_stalker_head_mask"),
      shader_name: String::from("models\\model"),
      trailing: Vec::new(),
    },
  );
  OgfGeometry::write_skinned(&mut writer, vertices, &indices).expect("writes geometry");

  if windows > 0 {
    chunk(
      &mut writer,
      OgfSwiDataChunk::CHUNK_ID,
      &OgfSwiDataChunk {
        reserved: [0; 4],
        windows: (0..windows)
          .map(|window| OgfSlideWindow {
            offset: (window * 3) as u32,
            num_tris: (indices.len() / 3 - window) as u16,
            num_verts: (vertices.len() - window) as u16,
          })
          .collect(),
      },
    );
  }

  writer.into_bytes()
}

fn bone_ik_data(bone: usize) -> OgfBoneIkData {
  let at: f32 = bone as f32 * 0.1;
  let limit = |axis: f32| SkeletonJointLimit {
    min: -axis,
    max: axis,
    spring_factor: 1.0,
    damping_factor: 1.0,
  };

  OgfBoneIkData {
    version: 1,
    game_material: String::from("objects\\small_box"),
    shape: SkeletonBoneShape {
      kind: SkeletonBoneShapeKind::Box,
      flags: 0,
      obb: Obb {
        rotation: [Vector3d::X, Vector3d::Y, Vector3d::Z],
        center: Vector3d::new(0.0, at, 0.0),
        half_extents: Vector3d::new(0.1, 0.1, 0.1),
      },
      sphere: Sphere {
        center: Vector3d::new(0.0, at, 0.0),
        radius: 0.1,
      },
      cylinder: Cylinder {
        center: Vector3d::new(0.0, at, 0.0),
        direction: Vector3d::Y,
        height: 0.2,
        radius: 0.1,
      },
    },
    joint: OgfJointIkData {
      kind: SkeletonJointKind::Joint,
      limits: [limit(0.5), limit(0.4), limit(0.3)],
      spring_factor: 1.0,
      damping_factor: 1.0,
      ik_flags: 0,
      break_force: 0.0,
      break_torque: 0.0,
      friction: Some(0.0),
    },
    bind_rotation: Vector3d::new(at, 0.0, 0.0),
    bind_position: Vector3d::new(0.0, at, 0.0),
    mass: 10.0,
    center_of_mass: Vector3d::new(0.0, at, 0.0),
  }
}

/// An animated visual shaped like the shipped ones' mean (478 KB): description, two children, `BONES` bones with
/// their physics, two motion references and user data.
fn visual() -> Vec<u8> {
  let mut writer: ChunkWriter = ChunkWriter::new();
  let bones: Vec<OgfBone> = (0..BONES)
    .map(|bone| OgfBone {
      name: format!("bip01_bone_{bone}"),
      parent: if bone == 0 {
        String::new()
      } else {
        format!("bip01_bone_{}", bone - 1)
      },
      obb: bone_ik_data(bone).shape.obb,
    })
    .collect();

  chunk(
    &mut writer,
    OgfHeaderChunk::CHUNK_ID,
    &header(OgfModelType::SkeletonAnim),
  );
  chunk(
    &mut writer,
    OgfDescriptionChunk::CHUNK_ID,
    &OgfDescriptionChunk {
      source_file: String::from("actors\\stalker_neutral\\stalker_neutral_1.object"),
      convertor: String::from("xrf"),
      built_at: 1_000,
      creator: String::from("author"),
      created_at: 1_000,
      editor: String::from("author"),
      edited_at: 1_000,
      time_width: OgfDescriptionTimeWidth::Narrow,
    },
  );
  OgfChildrenChunk::write_nested(
    &mut writer,
    &[
      child(
        OgfModelType::SkeletonGeomdefPm,
        &vertices(PROGRESSIVE_VERTICES, 4),
        PROGRESSIVE_INDICES,
        PROGRESSIVE_WINDOWS,
      ),
      child(
        OgfModelType::SkeletonGeomdefSt,
        &vertices(STATIC_VERTICES, 1),
        STATIC_INDICES,
        0,
      ),
    ],
  )
  .expect("writes children");
  chunk(&mut writer, OgfBonesChunk::CHUNK_ID, &OgfBonesChunk { bones });

  let mut ik_data: ChunkWriter = ChunkWriter::new();

  OgfIkDataChunk {
    bones: (0..BONES).map(bone_ik_data).collect(),
  }
  .write(&mut ik_data)
  .expect("writes ik data");
  ik_data
    .flush_chunk_into(&mut writer, OgfIkDataChunk::CHUNK_ID)
    .expect("frames");

  let mut kinematics: ChunkWriter = ChunkWriter::new();

  OgfKinematicsChunk {
    source_chunk_id: OgfKinematicsChunk::CHUNK_ID,
    motion_refs: vec![
      String::from("actors\\stalker_animation"),
      String::from("actors\\stalker_scripts_animation"),
    ],
    trailing: Vec::new(),
  }
  .write(&mut kinematics)
  .expect("writes kinematics");
  kinematics
    .flush_chunk_into(&mut writer, OgfKinematicsChunk::CHUNK_ID)
    .expect("frames");
  chunk(
    &mut writer,
    OgfUserDataChunk::CHUNK_ID,
    &OgfUserDataChunk {
      user_data: String::from("[collide]\r\nignore_static\r\n"),
    },
  );

  writer.into_bytes()
}

/// A static prop: header, texture, and `STATIC_VERTICES` vertices of one texture coordinate set.
fn static_visual() -> Vec<u8> {
  let mut writer: ChunkWriter = ChunkWriter::new();
  let format: OgfFvf = OgfFvf::from_raw(STATIC_FORMAT).expect("decodes the format");
  let vertices: Vec<OgfStaticVertex> = (0..STATIC_VERTICES)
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
    .collect();
  let indices: Vec<u16> = (0..STATIC_INDICES)
    .map(|index| (index % STATIC_VERTICES) as u16)
    .collect();

  chunk(&mut writer, OgfHeaderChunk::CHUNK_ID, &header(OgfModelType::Normal));
  OgfGeometry::write_static(&mut writer, &format, &vertices, &indices).expect("writes geometry");

  writer.into_bytes()
}

fn bench_visual(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("visual");
  let bytes: Vec<u8> = visual();
  let file: OgfFile = OgfFile::read_from_bytes(bytes.clone()).expect("reads");
  let children: &OgfChildrenChunk = file.children.as_ref().expect("has children");

  assert_eq!(children.nested.len(), 2);
  assert_eq!(
    children.nested[0]
      .geometry
      .as_ref()
      .and_then(OgfGeometry::get_skinned_vertices)
      .map(<[_]>::len),
    Some(PROGRESSIVE_VERTICES)
  );
  assert_eq!(file.ik_data.as_ref().map(|it| it.bones.len()), Some(BONES));
  assert!(OgfNormalization::normalize(&bytes).expect("normalizes").bytes == bytes);

  let prop: Vec<u8> = static_visual();

  assert_eq!(
    OgfFile::read_from_bytes(prop.clone())
      .expect("reads")
      .geometry
      .as_ref()
      .and_then(OgfGeometry::get_static_vertices)
      .map(<[_]>::len),
    Some(STATIC_VERTICES)
  );

  group.throughput(Throughput::Bytes(bytes.len() as u64));
  group.bench_function("read_from_bytes", |bencher| {
    bencher.iter(|| black_box(OgfFile::read_from_bytes(black_box(bytes.clone())).expect("reads")));
  });
  group.bench_function("static/read_from_bytes", |bencher| {
    bencher.iter(|| black_box(OgfFile::read_from_bytes(black_box(prop.clone())).expect("reads")));
  });
  group.bench_function("skeleton/read_from_bytes", |bencher| {
    bencher.iter(|| black_box(OgfSkeleton::read_from_bytes(black_box(bytes.clone())).expect("reads")));
  });
  group.bench_function("read_motion_refs_from_chunk", |bencher| {
    bencher.iter(|| {
      let mut reader: ChunkReader<_> = ChunkReader::from_bytes(black_box(&bytes)).expect("opens");

      black_box(OgfFile::read_motion_refs_from_chunk(&mut reader).expect("reads"))
    });
  });
  group.bench_function("normalize", |bencher| {
    bencher.iter(|| black_box(OgfNormalization::normalize(black_box(&bytes)).expect("normalizes")));
  });

  group.finish();
}

criterion_group! {
  name = benches;
  config = Criterion::default().sample_size(20);
  targets = bench_visual
}
criterion_main!(benches);
