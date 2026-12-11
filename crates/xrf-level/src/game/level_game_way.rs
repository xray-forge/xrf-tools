use serde::{Deserialize, Serialize};
use xrf_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, FormatWidth, XrayRead, XrayWrite};
use xrf_error::XrfResult;

use crate::game::level_game_way_link::LevelGameWayLink;
use crate::game::level_game_way_point::LevelGameWayPoint;

/// One patrol path of a level, as the editor authored it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelGameWay {
  pub version: u16,
  pub name: String,
  /// `EWayType`, absent in every shipped file - the editor writes the chunk only for a path that is not the default
  /// patrol kind, and nothing across the five workspace trees is.
  pub kind: Option<u32>,
  pub points: Vec<LevelGameWayPoint>,
  pub links: Vec<LevelGameWayLink>,
}

impl LevelGameWay {
  pub const VERSION_CHUNK_ID: u32 = 0x0001;
  pub const POINTS_CHUNK_ID: u32 = 0x0002;
  pub const LINKS_CHUNK_ID: u32 = 0x0003;
  pub const TYPE_CHUNK_ID: u32 = 0x0004;
  pub const NAME_CHUNK_ID: u32 = 0x0005;

  /// Reads one path off its own chunk.
  ///
  /// # Errors
  ///
  /// Returns an error when a chunk does not account for what it declares.
  pub fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    Ok(Self {
      version: ChunkReader::read_optional_by_id(&chunks, Self::VERSION_CHUNK_ID, |chunk| Ok(chunk.read_u16()?))?
        .unwrap_or_default(),
      name: ChunkReader::read_optional_by_id(&chunks, Self::NAME_CHUNK_ID, ChunkReader::read_w1251_string)?
        .unwrap_or_default(),
      kind: ChunkReader::read_optional_by_id(&chunks, Self::TYPE_CHUNK_ID, |chunk| Ok(chunk.read_u32()?))?,
      points: ChunkReader::read_optional_by_id(&chunks, Self::POINTS_CHUNK_ID, Self::read_points::<D>)?
        .unwrap_or_default(),
      links: ChunkReader::read_optional_by_id(&chunks, Self::LINKS_CHUNK_ID, Self::read_links::<D>)?
        .unwrap_or_default(),
    })
  }

  /// Writes one path back, in the chunk order the editor emits.
  ///
  /// # Errors
  ///
  /// Returns an error when a count exceeds what the format's `u16` holds.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    let mut version: ChunkWriter = ChunkWriter::new();

    version.write_u16(self.version)?;
    version.flush_chunk_into(&mut writer.buffer, Self::VERSION_CHUNK_ID)?;

    let mut name: ChunkWriter = ChunkWriter::new();

    name.write_w1251_string(&self.name)?;
    name.flush_chunk_into(&mut writer.buffer, Self::NAME_CHUNK_ID)?;

    if let Some(value) = self.kind {
      let mut kind: ChunkWriter = ChunkWriter::new();

      kind.write_u32(value)?;
      kind.flush_chunk_into(&mut writer.buffer, Self::TYPE_CHUNK_ID)?;
    }

    let mut points: ChunkWriter = ChunkWriter::new();

    points.write_u16(u16::narrow(self.points.len(), "patrol path points")?)?;

    for point in &self.points {
      points.write_xr(point)?;
    }

    points.flush_chunk_into(&mut writer.buffer, Self::POINTS_CHUNK_ID)?;

    let mut links: ChunkWriter = ChunkWriter::new();

    links.write_u16(u16::narrow(self.links.len(), "patrol path links")?)?;

    for link in &self.links {
      links.write_xr(link)?;
    }

    links.flush_chunk_into(&mut writer.buffer, Self::LINKS_CHUNK_ID)?;

    Ok(())
  }

  /// The path's nodes, from its node chunk.
  ///
  /// # Errors
  ///
  /// Returns an error when the declared count does not fit the chunk, or the chunk ends inside a node.
  fn read_points<D: ChunkDataSource>(chunk: &mut ChunkReader<D>) -> XrfResult<Vec<LevelGameWayPoint>> {
    let count: u16 = chunk.read_u16()?;
    let mut points: Vec<LevelGameWayPoint> =
      chunk.reserve_declared(count.into(), LevelGameWayPoint::FIXED_SIZE, "patrol path points")?;

    for _ in 0..count {
      points.push(chunk.read_xr()?);
    }

    chunk.ensure_read("Expect all data to be read from patrol path points chunk")?;

    Ok(points)
  }

  /// The path's edges, from its link chunk.
  ///
  /// # Errors
  ///
  /// Returns an error when the declared count does not fit the chunk, or the chunk ends inside a link.
  fn read_links<D: ChunkDataSource>(chunk: &mut ChunkReader<D>) -> XrfResult<Vec<LevelGameWayLink>> {
    let count: u16 = chunk.read_u16()?;
    let mut links: Vec<LevelGameWayLink> =
      chunk.reserve_declared(count.into(), LevelGameWayLink::SERIALIZED_SIZE, "patrol path links")?;

    for _ in 0..count {
      links.push(chunk.read_xr()?);
    }

    chunk.ensure_read("Expect all data to be read from patrol path links chunk")?;

    Ok(links)
  }
}
