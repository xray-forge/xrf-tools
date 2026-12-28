use xray_chunk::{ChunkFieldReadWrite, ChunkFieldReader, ChunkFieldReplay, ChunkFieldWriter, ChunkWriter};
use xrf_error::XrfResult;

use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::alife::packet::spawn_packet_header::SpawnPacketHeader;
use crate::data::alife::packet::zeroed_update_fields::ZeroedUpdateFields;

/// Spawn packet of one entity (`CSE_Abstract::Spawn_Write`): the header, a size, then the class's own fields.
///
/// `level.spawn` stores it as bytes; the Level Editor saves it as `[object_N_spawndata]` fields.
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnPacket<S> {
  pub header: SpawnPacketHeader,
  /// Spawn fields of the class, `STATE_Write`. The payload's update fields are derived as for a new server entity and
  /// are not written.
  pub state: S,
}

impl<S: AlifePacketsReadWrite> ChunkFieldReadWrite for SpawnPacket<S> {
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    let header: SpawnPacketHeader = reader.read_xr()?;
    let layout: SpawnLayout = SpawnLayout::from(&header);
    let mut state: S = header.read_state(reader, |reader| {
      S::read(reader, &mut ChunkFieldReplay::new(&mut ZeroedUpdateFields), layout)
    })?;

    state.set_spawned_update(&header);

    Ok(Self { header, state })
  }

  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_xr(&self.header)?;
    SpawnPacketHeader::write_state(writer, |writer| {
      self
        .state
        .write(writer, &mut ChunkWriter::new(), SpawnLayout::from(&self.header))
    })
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::{
    ChunkField, ChunkFieldKind, ChunkFieldReadWrite, ChunkFieldRecorder, ChunkFieldReplay, ChunkFieldSource,
    ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource,
  };
  use xrf_collections::VecDeque;
  use xrf_error::{XrfError, XrfResult};
  use xrf_math::{Affine3d, Sphere, Vector3d};

  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_climable::AlifeObjectClimable;
  use crate::data::alife::inherited::alife_object_creature::AlifeObjectCreature;
  use crate::data::alife::inherited::alife_object_shape::AlifeObjectShape;
  use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::alife::packet::spawn_packet::SpawnPacket;
  use crate::data::alife::packet::spawn_packet_header::SpawnPacketHeader;
  use crate::data::alife::spawn_id::SpawnId;
  use crate::data::generic::shape::Shape;
  use crate::data::graph::game_vertex_id::GameVertexId;

  type Restrictor = SpawnPacket<AlifeObjectSpaceRestrictor>;

  struct QueuedFields(VecDeque<ChunkField>);

  impl ChunkFieldSource for QueuedFields {
    fn read_field(&mut self, _: ChunkFieldKind) -> XrfResult<ChunkField> {
      self.0.pop_front().ok_or_else(|| XrfError::invalid("No field left"))
    }

    fn is_ended(&self) -> bool {
      self.0.is_empty()
    }
  }

  fn new_restrictor(shape: Vec<Shape>) -> Restrictor {
    SpawnPacket {
      header: SpawnPacketHeader {
        id: u16::MAX,
        net_action: 1,
        section: String::from("space_restrictor"),
        name: String::from("test_restrictor"),
        script_game_id: 0,
        script_rp: 254,
        position: Vector3d::new(-55.5, -22.25, 93.0),
        direction: Vector3d::new(0.0, -0.0, 0.0),
        respawn_time: 0,
        parent_id: u16::MAX,
        phantom_id: u16::MAX,
        script_flags: 33,
        version: 128,
        game_type: u16::MAX,
        script_version: 12,
        client_data: Vec::new(),
        spawn_id: SpawnId::NONE,
      },
      state: AlifeObjectSpaceRestrictor {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId::NONE,
          distance: 0.0,
          direct_control: 1,
          level_vertex_id: u32::MAX,
          flags: 0xFFFF_FF3E,
          custom_data: String::from("[logic]\r\ncfg = scripts\\test_restrictor.ltx"),
          story_id: u32::MAX,
          spawn_story_id: u32::MAX,
        },
        shape,
        restrictor_type: 3,
      },
    }
  }

  fn new_unit_sphere() -> Vec<Shape> {
    vec![Shape::Sphere(Sphere {
      center: Vector3d::ZERO,
      radius: 1.0,
    })]
  }

  fn record(packet: &Restrictor) -> XrfResult<Vec<ChunkField>> {
    let mut recorder: ChunkFieldRecorder = ChunkFieldRecorder::new();

    packet.write_fields(&mut recorder)?;

    Ok(recorder.into_fields())
  }

  fn write_bytes<S: AlifePacketsReadWrite>(packet: &SpawnPacket<S>) -> XrfResult<Vec<u8>> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    packet.write(&mut writer)?;

    Ok(writer.buffer)
  }

  // A space restrictor of GSC's `labx8` scene (`[object_50_spawndata]`), with the patched size kept as zero.
  #[test]
  fn records_a_restrictor_as_the_editor_numbers_its_fields() -> XrfResult {
    assert_eq!(
      record(&new_restrictor(new_unit_sphere()))?,
      vec![
        ChunkField::U16(1),
        ChunkField::String(String::from("space_restrictor")),
        ChunkField::String(String::from("test_restrictor")),
        ChunkField::U8(0),
        ChunkField::U8(254),
        ChunkField::Vector3([-55.5, -22.25, 93.0]),
        ChunkField::Vector3([0.0, -0.0, 0.0]),
        ChunkField::U16(0),
        ChunkField::U16(u16::MAX),
        ChunkField::U16(u16::MAX),
        ChunkField::U16(u16::MAX),
        ChunkField::U16(33),
        ChunkField::U16(128),
        ChunkField::U16(u16::MAX),
        ChunkField::U16(12),
        ChunkField::U16(0),
        ChunkField::U16(u16::MAX),
        ChunkField::U16(0),
        ChunkField::U16(u16::MAX),
        ChunkField::F32(0.0),
        ChunkField::U32(1),
        ChunkField::U32(u32::MAX),
        ChunkField::U32(0xFFFF_FF3E),
        ChunkField::String(String::from("[logic]\r\ncfg = scripts\\test_restrictor.ltx")),
        ChunkField::U32(u32::MAX),
        ChunkField::U32(u32::MAX),
        ChunkField::U8(1),
        ChunkField::U8(Shape::SPHERE_TYPE),
        ChunkField::Vector3([0.0, 0.0, 0.0]),
        ChunkField::F32(1.0),
        ChunkField::U8(3),
      ]
    );

    Ok(())
  }

  #[test]
  fn reads_bytes_and_fields_back_into_the_same_packet() -> XrfResult {
    for shape in [
      new_unit_sphere(),
      vec![
        Shape::Box(Affine3d {
          x_axis: Vector3d::new(20.0, 0.0, 0.0),
          y_axis: Vector3d::new(0.0, 16.5, 0.0),
          z_axis: Vector3d::new(0.0, 0.0, 22.5),
          translation: Vector3d::new(4.75, 0.0, -11.5),
        }),
        Shape::Sphere(Sphere {
          center: Vector3d::new(1.0, 2.0, 3.0),
          radius: 4.5,
        }),
      ],
    ] {
      let packet: Restrictor = new_restrictor(shape);
      let bytes: Vec<u8> = write_bytes(&packet)?;
      let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&bytes)?;
      let mut source: QueuedFields = QueuedFields(record(&packet)?.into());

      assert_eq!(Restrictor::read(&mut reader)?, packet);
      assert!(reader.is_ended());
      assert_eq!(
        Restrictor::read_fields(&mut ChunkFieldReplay::new(&mut source))?,
        packet
      );
      assert!(source.0.is_empty());
    }

    Ok(())
  }

  #[test]
  fn refuses_bytes_whose_state_size_counts_other_fields() -> XrfResult {
    let packet: Restrictor = new_restrictor(new_unit_sphere());
    let mut bytes: Vec<u8> = write_bytes(&packet)?;
    let (size, _, _): (usize, usize, AlifeObjectSpaceRestrictor) =
      packet.state.read_back(SpawnLayout::CALL_OF_PRIPYAT)?;
    let size_at: usize = bytes.len() - size - 2;
    let short: u16 = u16::try_from(size).expect("a small state") + 1;

    bytes[size_at..size_at + 2].copy_from_slice(&short.to_le_bytes());

    let error: String = Restrictor::read(&mut ChunkReader::from_bytes(&bytes)?)
      .expect_err("a state size one short of its fields")
      .to_string();

    assert!(
      error.contains(&format!("counts {short} bytes with its size")),
      "{error}"
    );

    Ok(())
  }

  // A climbable object stores its material from version 127 on.
  #[test]
  fn lays_its_state_out_as_its_header_says() -> XrfResult {
    let packet = |version: u16| {
      let restrictor: Restrictor = new_restrictor(new_unit_sphere());

      SpawnPacket {
        header: SpawnPacketHeader {
          version,
          ..restrictor.header
        },
        state: AlifeObjectClimable {
          base: AlifeObjectShape {
            base: restrictor.state.base,
            shape: restrictor.state.shape,
          },
          game_material: String::from(AlifeObjectClimable::DEFAULT_GAME_MATERIAL),
        },
      }
    };
    let (older, newer) = (write_bytes(&packet(124))?, write_bytes(&packet(128))?);

    assert_eq!(
      newer.len() - older.len(),
      AlifeObjectClimable::DEFAULT_GAME_MATERIAL.len() + 1
    );

    for (bytes, version) in [(older, 124), (newer, 128)] {
      assert_eq!(
        SpawnPacket::<AlifeObjectClimable>::read(&mut ChunkReader::from_bytes(&bytes)?)?,
        packet(version)
      );
    }

    Ok(())
  }

  #[test]
  fn reads_update_fields_as_a_fresh_server_entity_holds_them() -> XrfResult {
    let mut packet: SpawnPacket<AlifeObjectCreature> = SpawnPacket {
      header: new_restrictor(Vec::new()).header,
      state: AlifeObjectCreature::new_mock(Vector3d::new(1.0, 2.0, 3.0)),
    };

    packet.state.team = 4;
    packet.state.update_timestamp = 15;

    let read: SpawnPacket<AlifeObjectCreature> =
      SpawnPacket::read(&mut ChunkReader::from_bytes(&write_bytes(&packet)?)?)?;

    packet.state.update_timestamp = 0;
    packet.state.set_spawned_update(&packet.header);

    assert_eq!(read, packet);
    assert_eq!(read.state.update_team, 4);
    assert_eq!(read.state.update_position, packet.header.position);

    Ok(())
  }

  #[test]
  fn refuses_client_data_in_fields() -> XrfResult {
    let mut packet: Restrictor = new_restrictor(new_unit_sphere());

    packet.header.client_data = vec![4, 8, 15];

    let error: String = record(&packet).expect_err("client data").to_string();

    assert!(error.contains("Cannot record 3 raw bytes"), "{error}");
    assert_eq!(
      Restrictor::read(&mut ChunkReader::from_bytes(&write_bytes(&packet)?)?)?,
      packet
    );

    Ok(())
  }
}
