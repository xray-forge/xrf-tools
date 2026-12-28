use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;

use crate::level::dynamic_lights::level_dynamic_light::LevelDynamicLight;

/// One light for the dynamic models and the sectors it reaches, `b_light_dynamic` (`communicate.h`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildPrjDynamicLight {
  /// Controller and light, laid out as a level's own light records.
  pub light: LevelDynamicLight,
  /// Every slot of the `svector`. Slots past [`Self::sector_count`] hold uninitialised memory, kept for a byte-for-byte
  /// rewrite.
  pub sector_slots: [u16; Self::MAXIMUM_SECTORS],
  pub sector_count: u32,
}

impl BuildPrjDynamicLight {
  /// Capacity of the sector `svector`.
  pub const MAXIMUM_SECTORS: usize = 16;

  /// Bytes one light occupies.
  pub const SERIALIZED_SIZE: u64 = LevelDynamicLight::SERIALIZED_SIZE + Self::MAXIMUM_SECTORS as u64 * 2 + 4;

  /// Returns the sectors the light reaches, the slots up to its count.
  pub fn get_sectors(&self) -> &[u16] {
    &self.sector_slots[..(self.sector_count as usize).min(Self::MAXIMUM_SECTORS)]
  }
}

impl ChunkReadWrite for BuildPrjDynamicLight {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let light: LevelDynamicLight = reader.read_xr()?;
    let mut sector_slots: [u16; Self::MAXIMUM_SECTORS] = [0; Self::MAXIMUM_SECTORS];

    for slot in &mut sector_slots {
      *slot = reader.read_u16()?;
    }

    Ok(Self {
      light,
      sector_slots,
      sector_count: reader.read_u32()?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_xr(&self.light)?;

    for slot in self.sector_slots {
      writer.write_u16(slot)?;
    }

    writer.write_u32(self.sector_count)?;

    Ok(())
  }
}
