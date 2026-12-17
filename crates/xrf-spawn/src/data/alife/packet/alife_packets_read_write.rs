use xrf_chunk::{ChunkFieldReader, ChunkFieldWriter};
#[cfg(test)]
use xrf_chunk::{ChunkReader, ChunkWriter, InMemoryChunkDataSource};
use xrf_error::XrfResult;
use xrf_ltx::{LtxRead, LtxWrite};

#[cfg(test)]
use crate::constants::NET_ACTION_UPDATE;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::alife::packet::spawn_packet_header::SpawnPacketHeader;

/// A server class payload, read and written across both of an object's packets as the object's [`SpawnLayout`] lays
/// them out.
///
/// Each class takes its spawn fields from the spawn packet and its update fields from the update packet, after its
/// base's in each, as its `STATE_Read` and `UPDATE_Read` do; a class whose update packet is empty leaves that packet
/// alone. Either packet is bytes or fields, as the engine's `NET_Packet` is with or without an ini stream. The parts
/// classes share, whose fields no layout changes (the abstract object, a visual, shapes, a skeleton, a motion), read
/// and write through `ChunkFieldReadWrite`.
///
/// A field the layout lacks reads as the value the engine holds in its place and is not written; any other value is
/// refused rather than dropped. The LTX form leaves out the same keys, so bytes, fields and text agree.
pub(crate) trait AlifePacketsReadWrite: Sized {
  /// Read the payload's spawn fields from `spawn` and its update fields from `update`, laid out as `layout`.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self>;

  /// Write the payload's spawn fields into `spawn` and its update fields into `update`, laid out as `layout`.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult;

  /// Import the payload from its LTX section, the keys `layout` carries.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, layout: SpawnLayout) -> XrfResult<Self>;

  /// Export the payload into its LTX section, the keys `layout` carries.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult;

  /// Set the update fields as the server entity holds them right after `Spawn_Read`, the state xrAI writes into a game
  /// spawn's update packet: what `STATE_Read` takes from the spawn packet, and the constructor's values. Read first
  /// from [`crate::data::alife::packet::zeroed_update_fields::ZeroedUpdateFields`], every field the engine leaves
  /// uninitialised stays zero, as a clean rebuild writes it. A class whose update packet is empty has none to set.
  fn set_spawned_update(&mut self, _: &SpawnPacketHeader) {}

  /// Write the payload at `layout` and read it back, refusing a byte of either packet left unread, with the sizes of
  /// the spawn and update fields written.
  #[cfg(test)]
  fn read_back(&self, layout: SpawnLayout) -> XrfResult<(usize, usize, Self)> {
    let mut spawn: ChunkWriter = ChunkWriter::new();
    let mut update: ChunkWriter = ChunkWriter::new();

    self.write(&mut spawn, &mut update, layout)?;

    let mut spawn_reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&spawn.buffer)?;
    // An object's update packet opens with its action, so even an empty class's packet holds bytes to read past.
    let framed_update: Vec<u8> = [NET_ACTION_UPDATE.to_le_bytes().as_slice(), &update.buffer].concat();
    let mut update_reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&framed_update)?;

    update_reader.read_u16()?;

    let read: Self = Self::read(&mut spawn_reader, &mut update_reader, layout)?;

    spawn_reader.ensure_read("Expect the spawn fields to be read whole")?;
    update_reader.ensure_read("Expect the update fields to be read whole")?;

    Ok((spawn.buffer.len(), update.buffer.len(), read))
  }
}
