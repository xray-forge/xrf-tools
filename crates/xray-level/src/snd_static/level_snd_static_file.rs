use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;
use xrf_fs::{File, open_file};

use crate::snd_static::level_snd_static_sound::LevelSndStaticSound;

/// Sounds placed in a level, `level.snd_static`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSndStaticFile {
  pub sounds: Vec<LevelSndStaticSound>,
}

impl LevelSndStaticFile {
  /// File name of a level's placed sounds, in its directory.
  pub const FILE_NAME: &'static str = "level.snd_static";

  /// Reads the sounds from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened, or is not a sound list this reads.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "Level static sounds were not read")?)
  }

  /// Reads the sounds from an open file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or is not a sound list this reads.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads from bytes in memory.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a sound list this reads.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads from a chunk reader over any data source.
  ///
  /// # Errors
  ///
  /// Returns an error when a record's chunk does not hold exactly one payload.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let mut sounds: Vec<LevelSndStaticSound> = Vec::new();

    for mut chunk in reader.read_children()? {
      let mut data: ChunkReader<D> = chunk.read_child_by_index(LevelSndStaticSound::DATA_CHUNK_ID)?;

      sounds.push(LevelSndStaticSound::read::<D>(&mut data)?);

      data.ensure_read("Expect all data to be read from level static sound chunk")?;
      chunk.ensure_read("Expect level static sound record to hold one chunk")?;
    }

    Ok(Self { sounds })
  }

  /// Writes the sounds in the layout the engine reads.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    for (index, sound) in self.sounds.iter().enumerate() {
      let mut data: ChunkWriter = ChunkWriter::new();

      sound.write(&mut data)?;

      let mut record: ChunkWriter = ChunkWriter::new();

      data.flush_chunk_into(&mut record.buffer, LevelSndStaticSound::DATA_CHUNK_ID)?;
      record.flush_chunk_into(&mut writer.buffer, index as u32)?;
    }

    Ok(())
  }
}

impl LevelSndStaticFile {
  /// Returns the number of sounds limited to a window of the day.
  pub fn get_scheduled_count(&self) -> usize {
    self.sounds.iter().filter(|sound| sound.active.is_bounded()).count()
  }
}
