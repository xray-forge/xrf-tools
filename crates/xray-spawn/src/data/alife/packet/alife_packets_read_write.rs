use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
#[cfg(test)]
use xray_chunk::{ChunkReader, ChunkWriter, InMemoryChunkDataSource};
use xrf_error::XrfResult;
use xrf_ltx::{LtxRead, LtxWrite};

#[cfg(test)]
use crate::constants::NET_ACTION_UPDATE;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::alife::packet::spawn_packet_header::SpawnPacketHeader;

/// A server class payload, read from and written to both packets of an object at its [`SpawnLayout`].
///
/// Each class reads its base's fields first, then its own spawn fields (`STATE_Read`) and update fields
/// (`UPDATE_Read`). Either packet can be bytes or fields, like the engine's `NET_Packet` with an ini stream. Shared
/// parts that no layout changes, such as the abstract object, a visual or shapes, use `ChunkFieldReadWrite`.
///
/// A field the layout lacks reads as the engine's default for it and is not written; writing another value is refused.
/// The LTX form leaves out the same keys.
pub(crate) trait AlifePacketsReadWrite: Sized {
  /// Reads the payload's spawn fields from `spawn` and its update fields from `update` at `layout`.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self>;

  /// Writes the payload's spawn fields into `spawn` and its update fields into `update` at `layout`.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult;

  /// Imports the payload from its LTX section, reading the keys `layout` has.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, layout: SpawnLayout) -> XrfResult<Self>;

  /// Exports the payload into its LTX section, writing the keys `layout` has.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult;

  /// Sets the update fields to the values a server entity has right after `Spawn_Read`, as xrAI writes them into a game
  /// spawn: those `STATE_Read` takes from the spawn packet and the constructor's.
  ///
  /// The payload was read over [`crate::data::alife::packet::zeroed_update_fields::ZeroedUpdateFields`], so fields the
  /// engine leaves uninitialised stay zero. A class with an empty update packet sets nothing.
  fn set_spawned_update(&mut self, _: &SpawnPacketHeader) {}

  /// Writes the payload at `layout` and reads it back, refusing unread bytes. Returns the sizes of the spawn and update
  /// fields and the payload read.
  #[cfg(test)]
  fn read_back(&self, layout: SpawnLayout) -> XrfResult<(usize, usize, Self)> {
    let mut spawn: ChunkWriter = ChunkWriter::new();
    let mut update: ChunkWriter = ChunkWriter::new();

    self.write(&mut spawn, &mut update, layout)?;

    let mut spawn_reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&spawn.buffer)?;
    // An update packet opens with its action, so even an empty class's packet holds bytes.
    let framed_update: Vec<u8> = [NET_ACTION_UPDATE.to_le_bytes().as_slice(), &update.buffer].concat();
    let mut update_reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&framed_update)?;

    update_reader.read_u16()?;

    let read: Self = Self::read(&mut spawn_reader, &mut update_reader, layout)?;

    spawn_reader.ensure_read("Expect the spawn fields to be read whole")?;
    update_reader.ensure_read("Expect the update fields to be read whole")?;

    Ok((spawn.buffer.len(), update.buffer.len(), read))
  }
}
