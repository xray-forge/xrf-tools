use std::io::Write;

use xrf_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;
use xrf_math::{Aabb, Vector3d};
use xrf_testing::GeneratedResources;

use crate::cform::level_cform_face::LevelCformFace;
use crate::cform::level_cform_file::{LevelCformFile, LevelCformHeader};
use crate::cform::level_cform_geometry::LevelCformGeometry;

fn sample() -> LevelCformHeader {
  LevelCformHeader {
    version: 4,
    vertex_count: 420_690,
    face_count: 810_223,
    bounds: Aabb {
      min: Vector3d::new(-600.0, -20.5, -615.0),
      max: Vector3d::new(600.0, 80.25, 585.0),
    },
  }
}

#[test]
fn test_read_write() -> XrfResult {
  let filename: String = String::from("read_write.cform");
  let mut writer: ChunkWriter = ChunkWriter::new();
  let original: LevelCformHeader = sample();

  original.write(&mut writer)?;

  assert_eq!(writer.bytes_written() as u64, LevelCformHeader::SIZE);

  writer.flush_raw_into(&mut GeneratedResources::overwrite(&GeneratedResources::sample_name(
    file!(),
    &filename,
  ))?)?;

  let read: LevelCformFile = LevelCformFile::read_from_file(GeneratedResources::open(
    &GeneratedResources::sample_name(file!(), &filename),
  )?)?;

  assert_eq!(read.header, original);

  Ok(())
}

#[test]
fn writes_a_form_back_byte_for_byte_its_header_derived_from_its_geometry() -> XrfResult {
  let geometry: LevelCformGeometry = LevelCformGeometry::new(
    vec![
      Vector3d::new(0.0, -1.0, 0.0),
      Vector3d::new(2.0, 0.0, 0.0),
      Vector3d::new(0.0, 3.0, 1.0),
    ],
    vec![LevelCformFace {
      vertices: [0, 2, 1],
      material: 0x2ABC,
      is_shadow_suppressed: true,
      is_wallmark_suppressed: false,
      sector: 513,
    }],
  )?;
  let file: LevelCformFile = LevelCformFile {
    header: LevelCformHeader::of(&geometry)?,
  };
  let mut writer: ChunkWriter = ChunkWriter::new();

  assert_eq!(
    file.header,
    LevelCformHeader {
      version: LevelCformHeader::CURRENT_VERSION,
      vertex_count: 3,
      face_count: 1,
      bounds: Aabb {
        min: Vector3d::new(0.0, -1.0, 0.0),
        max: Vector3d::new(2.0, 3.0, 1.0),
      },
    }
  );

  file.write_with_geometry(&geometry, &mut writer)?;

  let bytes: Vec<u8> = writer.into_bytes();
  let (read, read_geometry) = LevelCformFile::read_with_geometry_from_bytes(bytes.clone())?;
  let mut again: ChunkWriter = ChunkWriter::new();

  assert_eq!((read.clone(), read_geometry.clone()), (file, geometry));
  read.write_with_geometry(&read_geometry, &mut again)?;
  assert_eq!(again.into_bytes(), bytes);
  assert_eq!(bytes.len(), LevelCformHeader::SIZE as usize + 3 * 12 + 16);

  Ok(())
}

#[test]
fn refuses_to_write_a_header_counting_other_than_its_geometry() -> XrfResult {
  let geometry: LevelCformGeometry = LevelCformGeometry::new(vec![Vector3d::new(0.0, 0.0, 0.0)], Vec::new())?;
  let mut header: LevelCformHeader = LevelCformHeader::of(&geometry)?;

  header.face_count = 1;

  assert!(
    LevelCformFile { header }
      .write_with_geometry(&geometry, &mut ChunkWriter::new())
      .is_err()
  );
  assert!(LevelCformHeader::of(&LevelCformGeometry::new(Vec::new(), Vec::new())?).is_err());

  Ok(())
}

#[test]
fn reads_the_vertices_and_faces_the_header_counts() -> XrfResult {
  let mut writer: ChunkWriter = ChunkWriter::new();
  let header: LevelCformHeader = LevelCformHeader {
    version: 4,
    vertex_count: 3,
    face_count: 1,
    bounds: Aabb {
      min: Vector3d::new(0.0, 0.0, 0.0),
      max: Vector3d::new(1.0, 0.0, 1.0),
    },
  };

  header.write(&mut writer)?;

  let mut bytes: Vec<u8> = writer.into_bytes();

  for value in [0.0_f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0] {
    bytes.extend_from_slice(&value.to_le_bytes());
  }

  for index in [0_u32, 2, 1] {
    bytes.extend_from_slice(&index.to_le_bytes());
  }

  // Material 5, shadows suppressed, sector 7.
  bytes.extend_from_slice(&(5_u32 | (1 << 14) | (7 << 16)).to_le_bytes());

  let (file, geometry) = LevelCformFile::read_with_geometry_from_bytes(bytes)?;
  let face: LevelCformFace = geometry.get_faces()[0];

  assert_eq!(file.header, header);
  assert_eq!(geometry.get_vertices()[1], Vector3d::new(1.0, 0.0, 0.0));
  assert_eq!(face.vertices, [0, 2, 1]);
  assert_eq!(face.material, 5);
  assert!(face.is_shadow_suppressed);
  assert!(!face.is_wallmark_suppressed);
  assert_eq!(face.sector, 7);
  assert_eq!(geometry.get_triangle(&face)[1], Vector3d::new(0.0, 0.0, 1.0));

  Ok(())
}

#[test]
fn a_face_naming_a_vertex_past_the_count_is_an_error() -> XrfResult {
  let mut writer: ChunkWriter = ChunkWriter::new();

  LevelCformHeader {
    version: 4,
    vertex_count: 1,
    face_count: 1,
    bounds: Aabb {
      min: Vector3d::new(0.0, 0.0, 0.0),
      max: Vector3d::new(0.0, 0.0, 0.0),
    },
  }
  .write(&mut writer)?;

  let mut bytes: Vec<u8> = writer.into_bytes();

  bytes.extend_from_slice(&[0; 12]);

  for index in [0_u32, 0, 3, 0] {
    bytes.extend_from_slice(&index.to_le_bytes());
  }

  assert!(LevelCformFile::read_with_geometry_from_bytes(bytes).is_err());

  Ok(())
}

/// A collision form of the given corners and faces, each face of material nought.
fn new_form(vertices: &[[f32; 3]], faces: &[[u32; 3]]) -> XrfResult<Vec<u8>> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  LevelCformHeader {
    version: 4,
    vertex_count: vertices.len() as u32,
    face_count: faces.len() as u32,
    bounds: Aabb {
      min: Vector3d::new(0.0, 0.0, 0.0),
      max: Vector3d::new(0.0, 0.0, 0.0),
    },
  }
  .write(&mut writer)?;

  let mut bytes: Vec<u8> = writer.into_bytes();

  for value in vertices.iter().flatten() {
    bytes.extend_from_slice(&value.to_le_bytes());
  }

  for face in faces {
    for index in face.iter().copied().chain([0]) {
      bytes.extend_from_slice(&index.to_le_bytes());
    }
  }

  Ok(bytes)
}

// A floor at nought over the corner x + z < 10, a roof at ten over x + z < 5, and a wall along x = 20.
#[test]
fn tells_which_points_have_nothing_straight_above_them() -> XrfResult {
  let bytes: Vec<u8> = new_form(
    &[
      [0.0, 0.0, 0.0],
      [10.0, 0.0, 0.0],
      [0.0, 0.0, 10.0],
      [0.0, 10.0, 0.0],
      [5.0, 10.0, 0.0],
      [0.0, 10.0, 5.0],
      [20.0, 0.0, 0.0],
      [20.0, 10.0, 0.0],
      [20.0, 0.0, 10.0],
    ],
    &[[0, 1, 2], [3, 5, 4], [6, 7, 8]],
  )?;
  let points: [Vector3d<f32>; 4] = [
    Vector3d::new(2.0, 1.7, 2.0),
    Vector3d::new(2.0, 11.0, 2.0),
    Vector3d::new(4.0, 1.7, 4.0),
    Vector3d::new(20.0, 1.7, 5.0),
  ];

  // Under the roof; over it; over the floor alone; beside a wall seen edge-on from above.
  assert_eq!(
    LevelCformFile::read_geometry_from_bytes(bytes)?.list_open_above(&points),
    vec![false, true, true, true]
  );

  Ok(())
}

// A form is looked through in blocks of faces, so a roof covers whichever block it falls in. Two roofs, over x + z < 5
// and the same twenty metres along x, stand at either end of faces that cover nothing.
#[test]
fn finds_a_roof_wherever_it_falls_among_a_large_forms_faces() -> XrfResult {
  let mut faces: Vec<[u32; 3]> = vec![[0, 0, 0]; 40_000];

  faces[0] = [0, 1, 2];
  faces[39_999] = [3, 4, 5];

  let bytes: Vec<u8> = new_form(
    &[
      [0.0, 10.0, 0.0],
      [5.0, 10.0, 0.0],
      [0.0, 10.0, 5.0],
      [20.0, 10.0, 0.0],
      [25.0, 10.0, 0.0],
      [20.0, 10.0, 5.0],
    ],
    &faces,
  )?;
  let points: [Vector3d<f32>; 3] = [
    Vector3d::new(1.0, 1.7, 1.0),
    Vector3d::new(10.0, 1.7, 1.0),
    Vector3d::new(21.0, 1.7, 1.0),
  ];

  assert_eq!(
    LevelCformFile::read_geometry_from_bytes(bytes)?.list_open_above(&points),
    vec![false, true, false]
  );

  Ok(())
}

#[test]
fn reads_each_material_the_faces_name_once() -> XrfResult {
  let mut writer: ChunkWriter = ChunkWriter::new();

  LevelCformHeader {
    version: 4,
    vertex_count: 3,
    face_count: 3,
    bounds: Aabb {
      min: Vector3d::new(0.0, 0.0, 0.0),
      max: Vector3d::new(1.0, 0.0, 1.0),
    },
  }
  .write(&mut writer)?;

  let mut bytes: Vec<u8> = writer.into_bytes();

  bytes.extend_from_slice(&[0; 36]);

  // The flag and sector bits beside the material must not leak into it.
  for packed in [9_u32 | (1 << 15), 5 | (3 << 16), 9] {
    for index in [0_u32, 1, 2] {
      bytes.extend_from_slice(&index.to_le_bytes());
    }

    bytes.extend_from_slice(&packed.to_le_bytes());
  }

  let (file, materials) = LevelCformFile::read_with_materials_from_chunk(&mut ChunkReader::from_vec(bytes)?)?;

  assert_eq!(file.header.face_count, 3);
  assert_eq!(materials.get_ids().iter().copied().collect::<Vec<u16>>(), [5, 9]);

  Ok(())
}

// A file's window seeks past the vertices rather than lending them, so both sources are read.
#[test]
fn reads_the_edge_material_ids_from_memory_and_from_a_file() -> XrfResult {
  let vertices: Vec<[f32; 3]> = vec![[0.0, 0.0, 0.0]; 5];
  let mut bytes: Vec<u8> = new_form(&vertices, &[[0, 1, 2], [2, 3, 4], [4, 0, 1]])?;
  let faces: usize = bytes.len() - 3 * LevelCformFace::SERIALIZED_SIZE;

  for (face, packed) in [0xFFFF_u32 << 16, 0x3FFF | (0xFFFF << 16), 0x3FFF].iter().enumerate() {
    let at: usize = faces + face * LevelCformFace::SERIALIZED_SIZE + 12;

    bytes[at..at + 4].copy_from_slice(&packed.to_le_bytes());
  }

  let path = GeneratedResources::write("cform/edge_materials.cform", &bytes)?;
  let from_file =
    LevelCformFile::read_with_materials_from_chunk(&mut ChunkReader::from_file(xrf_fs::File::open(&path)?)?)?;
  let from_memory = LevelCformFile::read_with_materials_from_chunk(&mut ChunkReader::from_vec(bytes)?)?;

  xrf_fs::remove_file(path)?;

  assert_eq!(
    from_memory.1.get_ids().iter().copied().collect::<Vec<u16>>(),
    [0, 0x3FFF]
  );
  assert_eq!(from_file, from_memory);

  Ok(())
}

#[test]
fn a_form_holding_fewer_faces_than_it_counts_is_an_error_when_reading_materials() -> XrfResult {
  let mut bytes: Vec<u8> = new_form(&[[0.0, 0.0, 0.0]], &[[0, 0, 0]])?;

  bytes.truncate(bytes.len() - 4);

  assert!(LevelCformFile::read_with_materials_from_chunk(&mut ChunkReader::from_vec(bytes)?).is_err());

  Ok(())
}

#[test]
fn truncated_header_is_an_error_and_not_a_panic() -> XrfResult {
  let filename: String = String::from("truncated.cform");
  let mut writer: ChunkWriter = ChunkWriter::new();

  sample().write(&mut writer)?;

  let mut bytes: Vec<u8> = writer.into_bytes();

  bytes.truncate(LevelCformHeader::SIZE as usize - 1);

  GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), &filename))?.write_all(&bytes)?;

  assert!(
    LevelCformFile::read_from_file(GeneratedResources::open(&GeneratedResources::sample_name(
      file!(),
      &filename
    ))?)
    .is_err(),
    "Expected truncated collision form header to fail reading"
  );

  Ok(())
}

// A form is keyed by what was read: equal values key alike, and a moved vertex or any field of a face keys afresh.
#[test]
fn keys_a_form_by_each_value_it_read() -> XrfResult {
  let face: LevelCformFace = LevelCformFace {
    vertices: [0, 2, 1],
    material: 7,
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    sector: 3,
  };
  let vertices: Vec<Vector3d<f32>> = vec![
    Vector3d::new(0.0, -1.0, 0.0),
    Vector3d::new(2.0, 0.0, 0.0),
    Vector3d::new(0.0, 3.0, 1.0),
  ];
  let key = |vertices: Vec<Vector3d<f32>>, face: LevelCformFace| -> XrfResult<[u8; 16]> {
    Ok(LevelCformGeometry::new(vertices, vec![face])?.hash_content())
  };
  let base: [u8; 16] = key(vertices.clone(), face)?;
  let mut moved: Vec<Vector3d<f32>> = vertices.clone();

  moved[1].y = 0.5;

  assert_eq!(key(vertices.clone(), face)?, base);
  assert_ne!(key(moved, face)?, base, "a moved vertex");
  assert_ne!(
    key(
      vertices.clone(),
      LevelCformFace {
        vertices: [0, 1, 2],
        ..face
      }
    )?,
    base,
    "the winding"
  );
  assert_ne!(
    key(vertices.clone(), LevelCformFace { material: 8, ..face })?,
    base,
    "the material"
  );
  assert_ne!(
    key(vertices.clone(), LevelCformFace { sector: 4, ..face })?,
    base,
    "the sector"
  );
  assert_ne!(
    key(
      vertices.clone(),
      LevelCformFace {
        is_shadow_suppressed: true,
        ..face
      }
    )?,
    key(
      vertices,
      LevelCformFace {
        is_wallmark_suppressed: true,
        ..face
      }
    )?,
    "each flag apart"
  );

  Ok(())
}
