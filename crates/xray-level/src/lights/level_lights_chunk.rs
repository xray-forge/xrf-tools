use std::io::Write;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;

use crate::lights::level_light::LevelLight;
use crate::lights::level_light_role::LevelLightRole;

/// One chunk of a compiled light list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum LevelLightsChunk {
  /// Whole lights, with the chunk's id in the file.
  Lights { id: u32, lights: Vec<LevelLight> },
  /// Payload that is not whole lights, kept as the file holds it.
  Opaque { id: u32, data: Vec<u8> },
}

impl LevelLightsChunk {
  /// `fsL_HEADER`, the hemisphere lights, the only chunk `CLight_DB::LoadHemi` opens.
  pub const HEMI_CHUNK_ID: u32 = LevelLightRole::Hemi.get_chunk_id();

  /// Returns the chunk's id in the file.
  pub const fn get_id(&self) -> u32 {
    match self {
      Self::Lights { id, .. } | Self::Opaque { id, .. } => *id,
    }
  }

  /// Returns the chunk's lights, empty for a payload that is not whole lights.
  pub fn get_lights(&self) -> &[LevelLight] {
    match self {
      Self::Lights { lights, .. } => lights,
      Self::Opaque { .. } => &[],
    }
  }

  /// Reads one chunk, as lights only when its payload divides into whole records.
  ///
  /// # Errors
  ///
  /// Returns an error when the payload cannot be read.
  pub fn read<D: ChunkDataSource>(id: u32, reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let size: u64 = reader.read_bytes_remain();

    if size == 0 || !size.is_multiple_of(LevelLight::SERIALIZED_SIZE) {
      return Ok(Self::Opaque {
        id,
        data: reader.read_remaining()?,
      });
    }

    let count: u64 = size / LevelLight::SERIALIZED_SIZE;
    let mut lights: Vec<LevelLight> = reader.reserve_declared(count, LevelLight::SERIALIZED_SIZE, "level lights")?;

    for _ in 0..count {
      lights.push(reader.read_xr()?);
    }

    reader.ensure_read("Expect all data to be read from level lights chunk")?;

    Ok(Self::Lights { id, lights })
  }

  /// Writes the chunk's payload.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    match self {
      Self::Lights { lights, .. } => {
        for light in lights {
          writer.write_xr(light)?;
        }
      }
      Self::Opaque { data, .. } => {
        writer.write_all(data)?;
      }
    }

    Ok(())
  }
}
