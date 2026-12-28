use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReadWrite, ChunkFieldReader, ChunkFieldWriter};
use xrf_bytes::FormatWidth;
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};
use xrf_math::Vector3d;
use xrf_text::UrlBase64;

use crate::constants::NET_ACTION_SPAWN;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::alife::spawn_id::SpawnId;

/// Header of every entity's spawn packet (`CSE_Abstract::Spawn_Write`), up to the size of the class's own fields.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnPacketHeader {
  /// Id of the running object (`ID`), mostly `0xffff` in a built spawn, so only the spawn id tells objects apart there.
  pub id: u16,
  /// Net action, always `M_SPAWN`; the engine asserts it.
  pub net_action: u16,
  /// Config section of the entity.
  pub section: String,
  /// Name of the entity on its level, `s_name_replace`.
  pub name: String,
  pub script_game_id: u8,
  pub script_rp: u8,
  pub position: Vector3d,
  pub direction: Vector3d,
  pub respawn_time: u16,
  pub parent_id: u16,
  pub phantom_id: u16,
  /// `s_flags`; the spawn version is stored only while `M_SPAWN_VERSION` is set.
  pub script_flags: u16,
  pub version: u16,
  pub game_type: u16,
  pub script_version: u16,
  /// Saved state of the client object (`CSE_Abstract::client_data`), kept as raw bytes. The field form cannot hold any.
  pub client_data: Vec<u8>,
  /// Id in the built spawn, [`SpawnId::NONE`] before the build.
  pub spawn_id: SpawnId,
}

impl SpawnPacketHeader {
  /// `M_SPAWN_VERSION`: the packet stores its spawn version after the flags.
  pub const FLAG_SPAWN_VERSION: u16 = 1 << 5;

  /// `parent_id` of an object without a parent, `0xffff`.
  pub const NO_PARENT_ID: u16 = u16::MAX;

  /// Returns whether another object, such as an inventory or a box, holds this one.
  pub const fn has_parent(&self) -> bool {
    self.parent_id != Self::NO_PARENT_ID
  }

  /// Refuses a spawn version that is not supported ([`SpawnLayout::is_supported_version`]).
  ///
  /// Packets store the game type only above version 120 (`CSE_Abstract::Spawn_Read`), so the read must stop here.
  fn ensure_supported_version(version: u16, name: &str, script_flags: u16) -> XrfResult {
    if SpawnLayout::is_supported_version(version) {
      return Ok(());
    }

    Err(XrfError::invalid(
      if version == SpawnLayout::SHADOW_OF_CHERNOBYL_VERSION {
        format!(
          "Spawn packet '{name}' is of spawn version {version}, Shadow of Chernobyl's, whose layout is not supported"
        )
      } else {
        format!("Unexpected version {version} of spawn packet '{name}', script flags {script_flags}")
      },
    ))
  }

  /// Writes the class's own fields after their `u16` size, which counts its own two bytes. In the field form the size
  /// stays zero, as the engine patches it in bytes only (`NET_Packet::w_seek`).
  ///
  /// # Errors
  ///
  /// Returns an error when `write` fails, or when the state outgrows its `u16` size.
  pub fn write_state<W: ChunkFieldWriter>(writer: &mut W, write: impl FnOnce(&mut W) -> XrfResult) -> XrfResult {
    let opened: usize = writer.get_position();

    writer.write_u16(0)?;
    write(writer)?;
    writer.patch_u16(
      opened,
      u16::narrow(writer.get_position() - opened, "spawn packet state")?,
    )
  }

  /// Reads the class's own fields after their size. Bytes must match the size exactly; in the field form the size is
  /// zero and is not checked.
  ///
  /// # Errors
  ///
  /// Returns an error when `read` fails, or, in bytes, when the size is below two or differs from the fields `read`
  /// took.
  pub fn read_state<R: ChunkFieldReader, V>(
    &self,
    reader: &mut R,
    read: impl FnOnce(&mut R) -> XrfResult<V>,
  ) -> XrfResult<V> {
    let opened: usize = reader.get_position();
    let size: u16 = reader.read_u16()?;

    if reader.is_field_form() {
      return read(reader);
    }

    if usize::from(size) < size_of::<u16>() {
      return Err(XrfError::invalid(format!(
        "Spawn packet '{}' state size {size} is less than its own two-byte prefix",
        self.name
      )));
    }

    let state: V = read(reader)?;
    let counted: usize = reader.get_position() - opened;

    if usize::from(size) != counted {
      return Err(XrfError::invalid(format!(
        "Spawn packet '{}' state counts {size} bytes with its size, its fields hold {counted}",
        self.name
      )));
    }

    Ok(state)
  }
}

/// Follows `CSE_Abstract::Spawn_Read`; refuses an action other than `M_SPAWN` and an unsupported spawn version.
impl ChunkFieldReadWrite for SpawnPacketHeader {
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    let net_action: u16 = reader.read_u16()?;

    if net_action != NET_ACTION_SPAWN {
      return Err(XrfError::invalid(format!(
        "Unexpected net action {net_action} in a spawn packet, expected {NET_ACTION_SPAWN}"
      )));
    }

    let section: String = reader.read_w1251_string()?;
    let name: String = reader.read_w1251_string()?;
    let script_game_id: u8 = reader.read_u8()?;
    let script_rp: u8 = reader.read_u8()?;
    let position: Vector3d = reader.read_xr()?;
    let direction: Vector3d = reader.read_xr()?;
    let respawn_time: u16 = reader.read_u16()?;
    let id: u16 = reader.read_u16()?;
    let parent_id: u16 = reader.read_u16()?;
    let phantom_id: u16 = reader.read_u16()?;
    let script_flags: u16 = reader.read_u16()?;
    let version: u16 = if script_flags & Self::FLAG_SPAWN_VERSION == 0 {
      0
    } else {
      reader.read_u16()?
    };

    Self::ensure_supported_version(version, &name, script_flags)?;

    let game_type: u16 = reader.read_u16()?;
    let script_version: u16 = reader.read_u16()?;
    let client_data_size: u16 = reader.read_u16()?;
    let client_data: Vec<u8> = reader.read_bytes(usize::from(client_data_size))?;

    Ok(Self {
      id,
      net_action,
      section,
      name,
      script_game_id,
      script_rp,
      position,
      direction,
      respawn_time,
      parent_id,
      phantom_id,
      script_flags,
      version,
      game_type,
      script_version,
      client_data,
      spawn_id: SpawnId::of_stored(reader.read_u16()?),
    })
  }

  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_u16(self.net_action)?;
    writer.write_w1251_string(&self.section)?;
    writer.write_w1251_string(&self.name)?;
    writer.write_u8(self.script_game_id)?;
    writer.write_u8(self.script_rp)?;
    writer.write_xr(&self.position)?;
    writer.write_xr(&self.direction)?;
    writer.write_u16(self.respawn_time)?;
    writer.write_u16(self.id)?;
    writer.write_u16(self.parent_id)?;
    writer.write_u16(self.phantom_id)?;
    writer.write_u16(self.script_flags)?;

    if self.script_flags & Self::FLAG_SPAWN_VERSION != 0 {
      writer.write_u16(self.version)?;
    }

    writer.write_u16(self.game_type)?;
    writer.write_u16(self.script_version)?;
    writer.write_u16(u16::narrow(self.client_data.len(), "spawn packet client data")?)?;
    writer.write_bytes(&self.client_data)?;
    writer.write_u16(self.spawn_id.to_stored()?)
  }
}

impl LtxImportExport for SpawnPacketHeader {
  fn import<L: LtxRead>(section_name: &str, ltx: &L) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "Spawn packet '{section_name}' should be defined in ltx file ({})",
        file!()
      ))
    })?;

    let name: String = section.read_field("name")?;
    let script_flags: u16 = section.read_field("script_flags")?;
    let version: u16 = section.read_field("version")?;

    Self::ensure_supported_version(version, &name, script_flags)?;

    Ok(Self {
      id: section.read_field("id")?,
      net_action: section.read_field("net_action")?,
      section: section.read_field("section")?,
      name,
      script_game_id: section.read_field("script_game_id")?,
      script_rp: section.read_field("script_rp")?,
      position: section.read_field("position")?,
      direction: section.read_field("direction")?,
      respawn_time: section.read_field("respawn_time")?,
      parent_id: section.read_field("parent_id")?,
      phantom_id: section.read_field("phantom_id")?,
      script_flags,
      version,
      game_type: section.read_field("game_type")?,
      script_version: section.read_field("script_version")?,
      client_data: UrlBase64::decode(&section.read_field::<String>("client_data")?)?,
      spawn_id: SpawnId::of_stored(section.read_field("spawn_id")?),
    })
  }

  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite) -> XrfResult {
    ltx
      .with_section(section_name)
      .set("id", self.id)
      .set("net_action", self.net_action)
      .set("section", &self.section)
      .set("name", &self.name)
      .set("script_game_id", self.script_game_id)
      .set("script_rp", self.script_rp)
      .set("position", self.position)
      .set("direction", self.direction)
      .set("respawn_time", self.respawn_time)
      .set("parent_id", self.parent_id)
      .set("phantom_id", self.phantom_id)
      .set("script_flags", self.script_flags)
      .set("version", self.version)
      .set("game_type", self.game_type)
      .set("script_version", self.script_version)
      .set("client_data", UrlBase64::encode(&self.client_data))
      .set("spawn_id", self.spawn_id.to_stored()?);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::{ChunkReader, ChunkWriter, InMemoryChunkDataSource};
  use xrf_error::XrfResult;
  use xrf_ltx::{Ltx, LtxImportExport};
  use xrf_math::Vector3d;

  use crate::data::alife::packet::spawn_packet_header::SpawnPacketHeader;
  use crate::data::alife::spawn_id::SpawnId;

  fn new_header(version: u16) -> SpawnPacketHeader {
    SpawnPacketHeader {
      id: 7,
      net_action: 1,
      section: String::from("graph_point"),
      name: String::from("test-graph-point"),
      script_game_id: 0,
      script_rp: 0,
      position: Vector3d::new(1.0, 2.0, 3.0),
      direction: Vector3d::new(0.0, 0.0, 0.0),
      respawn_time: 0,
      parent_id: u16::MAX,
      phantom_id: u16::MAX,
      script_flags: SpawnPacketHeader::FLAG_SPAWN_VERSION | 1,
      version,
      game_type: u16::MAX,
      script_version: 8,
      client_data: Vec::new(),
      spawn_id: SpawnId(3),
    }
  }

  fn read_back(version: u16) -> XrfResult<SpawnPacketHeader> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    writer.write_xr(&new_header(version))?;

    ChunkReader::<InMemoryChunkDataSource>::from_bytes(&writer.buffer)?.read_xr()
  }

  fn import_back(version: u16) -> XrfResult<SpawnPacketHeader> {
    let mut ltx: Ltx = Ltx::new();

    new_header(version).export("object", &mut ltx)?;

    SpawnPacketHeader::import("object", &ltx)
  }

  #[test]
  fn reads_clear_sky_and_call_of_pripyat_versions() -> XrfResult {
    for version in [122, 123, 124, 128] {
      assert_eq!(read_back(version)?, new_header(version), "{version}");
      assert_eq!(import_back(version)?, new_header(version), "{version}");
    }

    Ok(())
  }

  #[test]
  fn refuses_shadow_of_chernobyl_naming_it() {
    let expected: &str = "Invalid error: Spawn packet 'test-graph-point' is of spawn version 118, Shadow of \
                          Chernobyl's, whose layout is not supported";

    assert_eq!(read_back(118).expect_err("version 118").to_string(), expected);
    assert_eq!(import_back(118).expect_err("version 118").to_string(), expected);
  }

  #[test]
  fn refuses_a_version_no_game_shipped() {
    for version in [0, 120, 121, 125, 127, 129] {
      let expected: String =
        format!("Invalid error: Unexpected version {version} of spawn packet 'test-graph-point', script flags 33");

      assert_eq!(
        read_back(version).expect_err("an unlisted version").to_string(),
        expected
      );
      assert_eq!(
        import_back(version).expect_err("an unlisted version").to_string(),
        expected
      );
    }
  }
}
