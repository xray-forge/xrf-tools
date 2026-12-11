use xrf_chunk::{ChunkReader, ChunkWriter, InMemoryChunkDataSource};
use xrf_error::XrfResult;
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_ogf::{OgfGeometryContainerChunk, OgfHeaderChunk, OgfModelType};

use crate::level::level_file::LevelFile;
use crate::level::level_header_chunk::LevelHeaderChunk;
use crate::level::level_record::LevelRecord;
use crate::level::sectors::level_sector::LevelSector;
use crate::level::sectors::level_sectors_chunk::LevelSectorsChunk;
use crate::level::shaders::level_shader_entry::LevelShaderEntry;
use crate::level::shaders::level_shaders_chunk::LevelShadersChunk;
use crate::level::visuals::level_visual_record::LevelVisualRecord;
use crate::level::visuals::level_visuals_chunk::LevelVisualsChunk;

fn header(model_type: OgfModelType) -> OgfHeaderChunk {
  OgfHeaderChunk {
    version: 4,
    model_type: model_type.to_raw(),
    shader_id: 1,
    bounding_box: Aabb {
      min: Vector3d::new(-1.0, 0.0, -1.0),
      max: Vector3d::new(1.0, 2.0, 1.0),
    },
    bounding_sphere: Sphere {
      center: Vector3d::new(0.0, 1.0, 0.0),
      radius: 2.0,
    },
  }
}

fn geometry() -> OgfGeometryContainerChunk {
  OgfGeometryContainerChunk {
    vertex_buffer_id: 0,
    vertex_base: 4,
    vertex_count: 8,
    index_buffer_id: 1,
    index_base: 12,
    index_count: 6,
  }
}

/// A visual of geometry or of children, with nothing else.
fn visual(
  model_type: OgfModelType,
  geometry: Option<OgfGeometryContainerChunk>,
  children: Option<Vec<u32>>,
) -> LevelVisualRecord {
  LevelVisualRecord {
    header: header(model_type),
    geometry,
    swi: None,
    fastpath: None,
    tree: None,
    swi_container: None,
    children,
    lod: None,
  }
}

/// A level of one mesh under a hierarchy, without portals, lights or glows.
fn record() -> LevelRecord {
  LevelRecord {
    header: LevelHeaderChunk {
      xrlc_version: 14,
      xrlc_quality: 0,
    },
    portals: None,
    lights: None,
    glows: None,
    visuals: Some(vec![
      visual(OgfModelType::Normal, Some(geometry()), None),
      visual(OgfModelType::Hierarchy, None, Some(vec![0])),
    ]),
    shaders: Some(LevelShadersChunk {
      entries: vec![LevelShaderEntry::Empty, LevelShaderEntry::parse("default/brick")],
    }),
    sectors: Some(vec![
      LevelSector {
        portals: vec![0, 1],
        root: 7,
      },
      LevelSector {
        portals: vec![],
        root: 9,
      },
    ]),
  }
}

fn write(record: &LevelRecord) -> XrfResult<Vec<u8>> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  record.write(&mut writer)?;

  Ok(writer.into_bytes())
}

#[test]
fn a_written_record_reads_back_and_a_chunk_left_out_stays_absent() -> XrfResult {
  let bytes: Vec<u8> = write(&record())?;
  let read: LevelFile = LevelFile::read_from_bytes(bytes.clone())?;

  assert_eq!(read.header, record().header);
  assert_eq!(read.shaders, record().shaders);
  assert_eq!(read.sectors.map(|chunk| chunk.sectors), record().sectors);
  assert!(read.portals.is_none() && read.lights.is_none() && read.glows.is_none());

  let visuals: LevelVisualsChunk = LevelFile::read_visuals_from_bytes(bytes)?.expect("the visuals written");

  assert_eq!(visuals.visuals.len(), 2);
  assert_eq!(visuals.visuals[0].header.model_type, OgfModelType::Normal.to_raw());
  assert_eq!(visuals.visuals[0].geometry, Some(geometry()));
  assert_eq!(visuals.visuals[1].header.model_type, OgfModelType::Hierarchy.to_raw());
  assert_eq!(visuals.visuals[1].children, [0]);

  let empty: LevelRecord = LevelRecord {
    visuals: None,
    ..record()
  };

  assert!(LevelFile::read_visuals_from_bytes(write(&empty)?)?.is_none());

  Ok(())
}

#[test]
fn chunks_go_in_xrlc_order_and_a_sector_writes_its_root_first() -> XrfResult {
  let chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_vec(write(&record())?)?.read_children()?;

  assert_eq!(
    chunks.iter().map(|chunk| chunk.id).collect::<Vec<u32>>(),
    vec![
      LevelHeaderChunk::CHUNK_ID,
      LevelVisualsChunk::CHUNK_ID,
      LevelShadersChunk::CHUNK_ID,
      LevelSectorsChunk::CHUNK_ID
    ]
  );

  let sector: Vec<ChunkReader<InMemoryChunkDataSource>> =
    chunks[3].clone().read_children()?[0].clone().read_children()?;

  assert_eq!(
    sector.iter().map(|chunk| chunk.id).collect::<Vec<u32>>(),
    vec![LevelSector::ROOT_CHUNK_ID, LevelSector::PORTALS_CHUNK_ID]
  );

  Ok(())
}
