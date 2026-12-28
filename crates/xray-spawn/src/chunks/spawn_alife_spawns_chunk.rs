use std::fmt;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkIterator, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::{DeclaredCount, FormatWidth};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::UnpackedDirectory;
use xrf_ltx::{DirectoryImportExport, LtxImportExport, LtxRecordReader, LtxRecordWriter};

use crate::data::alife::alife_object::AlifeObject;

/// ALife spawns chunk, made of three child chunks:
///
/// - 0: object count.
/// - 1: objects, one child chunk each.
/// - 2: vertices, always empty.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Serialize, Deserialize)]
pub struct SpawnALifeSpawnsChunk {
  pub objects: Vec<AlifeObject>,
}

impl SpawnALifeSpawnsChunk {
  pub const CHUNK_ID: u32 = 1;

  pub const COUNT_CHUNK_ID: u32 = 0;
  pub const OBJECTS_CHUNK_ID: u32 = 1;
  pub const VERTEX_CHUNK_ID: u32 = 2;

  pub const OBJECT_INDEX_CHUNK_ID: u32 = 0;
  pub const OBJECT_DATA_CHUNK_ID: u32 = 1;

  /// Reads the objects one at a time and returns the declared count.
  ///
  /// `visit` receives each object's index with the object, or with the reason it could not be read, so a caller can
  /// skip an object of an unsupported class.
  ///
  /// # Errors
  ///
  /// Returns an error when the count, the objects chunk or an object's chunk frame cannot be read, or when the chunk
  /// holds another number of objects than it declares.
  pub fn read_each<D: ChunkDataSource>(
    reader: &mut ChunkReader<D>,
    visit: impl FnMut(u32, XrfResult<AlifeObject>),
  ) -> XrfResult<u32> {
    Self::walk(reader, visit).map(|(count, _)| count)
  }

  /// Walks the objects, returning the declared count and the objects chunk read to its end.
  fn walk<D: ChunkDataSource>(
    reader: &mut ChunkReader<D>,
    mut visit: impl FnMut(u32, XrfResult<AlifeObject>),
  ) -> XrfResult<(u32, ChunkReader<D>)> {
    let mut count_reader: ChunkReader<D> = reader.read_child_by_index(Self::COUNT_CHUNK_ID)?;
    let mut objects_reader: ChunkReader<D> = reader.read_child_by_index(Self::OBJECTS_CHUNK_ID)?;
    let count: u32 = count_reader.read_u32()?;

    count_reader.ensure_read("Expect count chunk to be ended")?;

    // The count has its own chunk, so it is checked against the size of the objects chunk.
    DeclaredCount::new(count.into(), "alife objects")
      .ensure_fits(objects_reader.read_bytes_remain(), AlifeObject::MIN_SERIALIZED_SIZE)?;

    let mut visited: u32 = 0;

    for object_reader in ChunkIterator::from_start(&mut objects_reader)? {
      let mut object_reader: ChunkReader<D> = object_reader?;

      visit(object_reader.id, Self::read_object(&mut object_reader));
      visited += 1;
    }

    // Callers take the count as the number of objects, so it must match what the chunk holds.
    if visited != count {
      return Err(XrfError::invalid(format!(
        "Unexpected ALife spawns chunk holding {visited} objects, its count chunk declares {count}"
      )));
    }

    Ok((count, objects_reader))
  }

  /// Reads one object's chunk: the index, equal to the chunk's id, then the data.
  fn read_object<D: ChunkDataSource>(object_reader: &mut ChunkReader<D>) -> XrfResult<AlifeObject> {
    let mut index_reader: ChunkReader<D> = object_reader.read_child_by_index(Self::OBJECT_INDEX_CHUNK_ID)?;
    let index: u16 = index_reader.read_u16()?;

    XrfError::ensure_equal(object_reader.id, u32::from(index), "ALife object chunk ID")?;
    index_reader.ensure_read("Expect ALife object index to be read")?;

    let mut data_reader: ChunkReader<D> = object_reader.read_child_by_index(Self::OBJECT_DATA_CHUNK_ID)?;
    let data: AlifeObject = data_reader.read_xr()?;

    data_reader.ensure_read("Expect ALife object data to be read")?;

    Ok(data)
  }
}

impl ChunkReadWrite for SpawnALifeSpawnsChunk {
  /// Reads the ALife spawns chunk.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    log::debug!("Reading ALife spawns chunk, {} bytes", reader.read_bytes_remain());

    let mut objects: Vec<AlifeObject> = Vec::new();
    let mut failure: Option<XrfError> = None;
    let (count, objects_reader): (u32, ChunkReader<D>) = Self::walk(reader, |_, object| match object {
      Ok(object) => objects.push(object),
      Err(error) => {
        failure.get_or_insert(error);
      }
    })?;

    if let Some(error) = failure {
      return Err(error);
    }

    let vertex_reader: ChunkReader<D> = reader.read_child_by_index(Self::VERTEX_CHUNK_ID)?;

    XrfError::ensure_length(&objects, count as usize, "ALife objects")?;

    objects_reader.ensure_read("Expect objects chunk to be ended")?;
    vertex_reader.ensure_read("Parsing of edges in spawn chunk is not implemented")?;
    reader.ensure_read("Expect ALife spawns chunk to be ended")?;

    Ok(Self { objects })
  }

  /// Writes the ALife spawns chunk.
  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    let mut count_writer: ChunkWriter = ChunkWriter::new();
    let mut objects_writer: ChunkWriter = ChunkWriter::new();
    let vertex_writer: ChunkWriter = ChunkWriter::new();

    count_writer.write_u32(u32::narrow(self.objects.len(), "alife objects")?)?;

    for (index, object) in self.objects.iter().enumerate() {
      let mut object_writer: ChunkWriter = ChunkWriter::new();

      let mut index_writer: ChunkWriter = ChunkWriter::new();
      index_writer.write_u16(u16::narrow(index, "alife object index")?)?;
      index_writer.flush_chunk_into(&mut object_writer, Self::OBJECT_INDEX_CHUNK_ID)?;

      let mut data_writer: ChunkWriter = ChunkWriter::new();
      object.write(&mut data_writer)?;
      data_writer.flush_chunk_into(&mut object_writer, Self::OBJECT_DATA_CHUNK_ID)?;

      object_writer.flush_chunk_into(&mut objects_writer, u32::narrow(index, "alife object chunk id")?)?;
    }

    count_writer.flush_chunk_into(writer, Self::COUNT_CHUNK_ID)?;
    objects_writer.flush_chunk_into(writer, Self::OBJECTS_CHUNK_ID)?;
    vertex_writer.flush_chunk_into(writer, Self::VERTEX_CHUNK_ID)?;

    log::debug!("Written ALife spawns chunk, {} bytes", writer.bytes_written());

    Ok(())
  }
}

impl DirectoryImportExport for SpawnALifeSpawnsChunk {
  /// Imports the ALife spawns from the unpacked directory.
  fn import(directory: &UnpackedDirectory) -> XrfResult<Self> {
    let objects: Vec<AlifeObject> = LtxRecordReader::import_all(directory, "alife_spawns.ltx")?;

    log::debug!("Imported ALife spawns chunk");

    Ok(Self { objects })
  }

  /// Exports the ALife spawns into the unpacked directory.
  fn export(&self, directory: &mut UnpackedDirectory) -> XrfResult {
    let mut ltx: LtxRecordWriter = LtxRecordWriter::new();

    for (index, object) in self.objects.iter().enumerate() {
      object.export(&index.to_string(), &mut ltx)?;
    }

    directory.insert("alife_spawns.ltx", ltx.into_bytes()?);

    log::debug!("Exported ALife spawns chunk");

    Ok(())
  }
}

impl fmt::Debug for SpawnALifeSpawnsChunk {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(
      formatter,
      "ALifeObjectsChunk {{ objects: Vector[{}] }}",
      self.objects.len(),
    )
  }
}

#[cfg(test)]
mod tests {
  use std::io::Write;

  use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource, XrayWrite};
  use xrf_error::XrfResult;
  use xrf_math::Vector3d;
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::chunks::spawn_alife_spawns_chunk::SpawnALifeSpawnsChunk;
  use crate::data::alife::alife_object::AlifeObject;
  use crate::data::alife::alife_object_inherited::AlifeObjectInherited;
  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_dynamic_visual::AlifeObjectDynamicVisual;
  use crate::data::alife::inherited::alife_object_item::AlifeObjectItem;
  use crate::data::alife::inherited::alife_object_item_custom_outfit::AlifeObjectItemCustomOutfit;
  use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
  use crate::data::alife::packet::spawn_packet_header::SpawnPacketHeader;
  use crate::data::alife::spawn_id::SpawnId;
  use crate::data::graph::game_vertex_id::GameVertexId;
  use crate::data::meta::cls_id::ClsId;

  fn restrictor() -> AlifeObject {
    AlifeObject {
      header: SpawnPacketHeader {
        id: 7,
        net_action: 1,
        section: String::from("space_restrictor"),
        name: String::from("readable-restrictor"),
        script_game_id: 5,
        script_rp: 52,
        position: Vector3d::new(1.0, 2.0, 4.0),
        direction: Vector3d::new(5.0, 2.0, 1.0),
        respawn_time: 50000,
        parent_id: 2463,
        phantom_id: 0,
        script_flags: 33,
        version: 128,
        game_type: 1,
        script_version: 10,
        client_data: Vec::new(),
        spawn_id: SpawnId(2354),
      },
      clsid: ClsId::SpcRsS,
      inherited: AlifeObjectInherited::CseAlifeSpaceRestrictor(Box::new(AlifeObjectSpaceRestrictor {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(5473),
          distance: 45.5,
          direct_control: 373574,
          level_vertex_id: 253,
          flags: 0,
          custom_data: String::new(),
          story_id: 3564,
          spawn_story_id: 38754,
        },
        shape: vec![],
        restrictor_type: 0,
      })),
    }
  }

  fn object_chunk(index: u16, data: &mut ChunkWriter) -> XrfResult<Vec<u8>> {
    let mut index_writer: ChunkWriter = ChunkWriter::new();
    let mut object_writer: ChunkWriter = ChunkWriter::new();

    index_writer.write_u16(index)?;
    index_writer.flush_chunk_into(&mut object_writer, 0)?;
    data.flush_chunk_into(&mut object_writer, 1)?;
    object_writer.flush_chunk_into_buffer(u32::from(index))
  }

  #[test]
  fn reads_each_object_it_can_and_names_the_one_it_cannot() -> XrfResult {
    let mut readable: ChunkWriter = ChunkWriter::new();
    let mut unreadable: ChunkWriter = ChunkWriter::new();
    let mut count_writer: ChunkWriter = ChunkWriter::new();
    let mut objects_writer: ChunkWriter = ChunkWriter::new();
    let mut spawns_writer: ChunkWriter = ChunkWriter::new();

    restrictor().write(&mut readable)?;
    unreadable.write_all(&[0xFF; 4])?;
    count_writer.write_u32(2)?;
    objects_writer.write_all(&object_chunk(0, &mut readable)?)?;
    objects_writer.write_all(&object_chunk(1, &mut unreadable)?)?;
    count_writer.flush_chunk_into(&mut spawns_writer, 0)?;
    objects_writer.flush_chunk_into(&mut spawns_writer, 1)?;
    ChunkWriter::new().flush_chunk_into(&mut spawns_writer, 2)?;

    let mut reader: ChunkReader<InMemoryChunkDataSource> =
      ChunkReader::from_vec(spawns_writer.flush_chunk_into_buffer(0)?)?.read_child_by_index(0)?;
    let mut read: Vec<(u32, Option<AlifeObject>)> = Vec::new();
    let count: u32 = SpawnALifeSpawnsChunk::read_each(&mut reader, |index, object| {
      read.push((index, object.ok()));
    })?;

    assert_eq!(count, 2);
    assert_eq!(read, vec![(0, Some(restrictor())), (1, None)]);

    Ok(())
  }

  #[test]
  fn refuses_to_answer_a_count_the_objects_do_not_add_up_to() -> XrfResult {
    let mut readable: ChunkWriter = ChunkWriter::new();
    let mut count_writer: ChunkWriter = ChunkWriter::new();
    let mut objects_writer: ChunkWriter = ChunkWriter::new();
    let mut spawns_writer: ChunkWriter = ChunkWriter::new();

    restrictor().write(&mut readable)?;
    count_writer.write_u32(2)?;
    // One object is large enough to pass the count's size check.
    objects_writer.write_all(&object_chunk(0, &mut readable)?)?;
    count_writer.flush_chunk_into(&mut spawns_writer, 0)?;
    objects_writer.flush_chunk_into(&mut spawns_writer, 1)?;
    ChunkWriter::new().flush_chunk_into(&mut spawns_writer, 2)?;

    let mut reader: ChunkReader<InMemoryChunkDataSource> =
      ChunkReader::from_vec(spawns_writer.flush_chunk_into_buffer(0)?)?.read_child_by_index(0)?;

    let error: String = SpawnALifeSpawnsChunk::read_each(&mut reader, |_, _| {})
      .expect_err("a count the objects fall short of")
      .to_string();

    assert!(error.contains("holding 1 objects"), "{error}");

    Ok(())
  }

  #[test]
  fn test_read_write_empty() -> XrfResult {
    let filename: String = GeneratedResources::sample_name(file!(), "read_write_empty.chunk");

    let original: SpawnALifeSpawnsChunk = SpawnALifeSpawnsChunk { objects: vec![] };

    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 28);

    let bytes_written: usize = writer.flush_chunk_into(&mut GeneratedResources::overwrite(&filename)?, 0)?;

    assert_eq!(bytes_written, 28);

    let file: FileSlice = GeneratedResources::open_slice(&filename)?;

    assert_eq!(file.bytes_remaining(), 28 + 8);

    let mut reader: ChunkReader = ChunkReader::from_slice(file)?
      .read_child_by_index(0)
      .expect("0 index chunk to exist");

    let read: SpawnALifeSpawnsChunk = SpawnALifeSpawnsChunk::read(&mut reader)?;

    assert_eq!(read.objects.len(), original.objects.len());

    Ok(())
  }

  #[test]
  fn test_read_write() -> XrfResult {
    let filename: String = GeneratedResources::sample_name(file!(), "read_write.chunk");

    let original: SpawnALifeSpawnsChunk = SpawnALifeSpawnsChunk {
      objects: vec![
        AlifeObject {
          header: SpawnPacketHeader {
            id: 2334,
            net_action: 1,
            section: String::from("exo_outfit"),
            name: String::from("test-outfit-object"),
            script_game_id: 2,
            script_rp: 3,
            position: Vector3d::new(1.4, 2.0, 3.0),
            direction: Vector3d::new(3.0, 2.5, 1.0),
            respawn_time: 50000,
            parent_id: 2143,
            phantom_id: 0,
            script_flags: 33,
            version: 128,
            game_type: 1,
            script_version: 10,
            client_data: Vec::new(),
            spawn_id: SpawnId(2354),
          },
          clsid: ClsId::EStlk,
          inherited: AlifeObjectInherited::CseAlifeItemCustomOutfit(Box::new(AlifeObjectItemCustomOutfit {
            base: AlifeObjectItem {
              base: AlifeObjectDynamicVisual {
                base: AlifeObjectAbstract {
                  game_vertex_id: GameVertexId(43543),
                  distance: 523.33,
                  direct_control: 423,
                  level_vertex_id: 142,
                  flags: 34,
                  custom_data: String::from("custom-data"),
                  story_id: 256973,
                  spawn_story_id: 356490,
                },
                visual_name: String::from("visual-name"),
                visual_flags: 0,
              },
              condition: 1.0,
              upgrades: Vec::new(),
              update_state: None,
            },
            update_condition: 255,
          })),
        },
        AlifeObject {
          header: SpawnPacketHeader {
            id: 2335,
            net_action: 1,
            section: String::from("space_restrictor"),
            name: String::from("test-restrictor-object"),
            script_game_id: 5,
            script_rp: 52,
            position: Vector3d::new(1.0, 2.0, 4.0),
            direction: Vector3d::new(5.0, 2.0, 1.0),
            respawn_time: 50000,
            parent_id: 2463,
            phantom_id: 0,
            script_flags: 33,
            version: 128,
            game_type: 1,
            script_version: 10,
            client_data: Vec::new(),
            spawn_id: SpawnId(2354),
          },
          clsid: ClsId::SpcRsS,
          inherited: AlifeObjectInherited::CseAlifeSpaceRestrictor(Box::new(AlifeObjectSpaceRestrictor {
            base: AlifeObjectAbstract {
              game_vertex_id: GameVertexId(5473),
              distance: 45.5,
              direct_control: 373574,
              level_vertex_id: 253,
              flags: 0,
              custom_data: String::from("custom-data"),
              story_id: 3564,
              spawn_story_id: 38754,
            },
            shape: vec![],
            restrictor_type: 0,
          })),
        },
      ],
    };

    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 395);

    let bytes_written: usize = writer.flush_chunk_into(&mut GeneratedResources::overwrite(&filename)?, 0)?;

    assert_eq!(bytes_written, 395);

    let file: FileSlice = GeneratedResources::open_slice(&filename)?;

    assert_eq!(file.bytes_remaining(), 395 + 8);

    let mut reader: ChunkReader = ChunkReader::from_slice(file)?
      .read_child_by_index(0)
      .expect("0 index chunk to exist");

    let read: SpawnALifeSpawnsChunk = SpawnALifeSpawnsChunk::read(&mut reader)?;

    assert_eq!(read.objects.len(), original.objects.len());

    for (index, object) in read.objects.iter().enumerate() {
      assert_eq!(object, original.objects.get(index).unwrap());
    }

    Ok(())
  }

  #[test]
  fn rejects_object_count_larger_than_the_objects_chunk_before_reserving_it() -> XrfResult {
    let mut count_writer: ChunkWriter = ChunkWriter::new();
    let objects_writer: ChunkWriter = ChunkWriter::new();
    let vertex_writer: ChunkWriter = ChunkWriter::new();

    count_writer.write_u32(u32::MAX)?;

    let mut bytes: Vec<u8> = Vec::new();

    count_writer.flush_chunk_into(&mut bytes, SpawnALifeSpawnsChunk::COUNT_CHUNK_ID)?;
    objects_writer.flush_chunk_into(&mut bytes, SpawnALifeSpawnsChunk::OBJECTS_CHUNK_ID)?;
    vertex_writer.flush_chunk_into(&mut bytes, SpawnALifeSpawnsChunk::VERTEX_CHUNK_ID)?;

    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&bytes)?;

    let error: String = SpawnALifeSpawnsChunk::read(&mut reader)
      .expect_err("expect the declared object count to exceed the objects chunk")
      .to_string();

    assert!(
      error.contains("alife objects declares 4294967295 entries"),
      "Unexpected error: {error}"
    );

    Ok(())
  }
}
