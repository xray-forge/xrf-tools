use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;
use xrf_math::Vector3d;

use crate::snd_static::level_snd_static_window::LevelSndStaticWindow;

/// One sound placed in a level, `SStaticSound` (`xrGame/level_sounds.cpp`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSndStaticSound {
  /// Sound file to play.
  pub sound: String,
  pub position: Vector3d<f32>,
  pub volume: f32,
  pub frequency: f32,
  /// Window of the game day the sound plays in, in milliseconds from midnight (`SStaticSound::Update`).
  pub active: LevelSndStaticWindow,
  /// Duration range of one playing, in milliseconds.
  pub play: LevelSndStaticWindow,
  /// Range of the wait between playings, in milliseconds.
  pub pause: LevelSndStaticWindow,
}

impl LevelSndStaticSound {
  /// Id of the only chunk inside a record's own chunk, which holds its payload.
  pub const DATA_CHUNK_ID: u32 = 0;
}

impl ChunkReadWrite for LevelSndStaticSound {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      sound: reader.read_w1251_string()?,
      position: reader.read_xr()?,
      volume: reader.read_f32()?,
      frequency: reader.read_f32()?,
      active: reader.read_xr()?,
      play: reader.read_xr()?,
      pause: reader.read_xr()?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_w1251_string(&self.sound)?;
    writer.write_xr(&self.position)?;
    writer.write_f32(self.volume)?;
    writer.write_f32(self.frequency)?;
    writer.write_xr(&self.active)?;
    writer.write_xr(&self.play)?;
    writer.write_xr(&self.pause)?;

    Ok(())
  }
}
