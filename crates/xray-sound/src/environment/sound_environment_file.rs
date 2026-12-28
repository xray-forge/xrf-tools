use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter};
use xrf_bytes::FormatWidth;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};

use crate::environment::sound_environment::SoundEnvironment;

/// Sound environment library, `senvironment.xr`, `SoundEnvironment_LIB`. A level's sound environments refer to its
/// presets by name, and compiled geometry by their number, which is their order.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundEnvironmentFile {
  pub environments: Vec<SoundEnvironment>,
}

impl SoundEnvironmentFile {
  /// Path of the library under `$game_data$`, `SNDENV_FILENAME`.
  pub const FILE_NAME: &'static str = "senvironment.xr";

  /// Reads a sound environment library from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened or is not a supported library.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "Sound environment library was not read")?)
  }

  /// Reads a sound environment library from an open file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is not a supported library.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads a sound environment library from bytes, such as an archive entry's.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a supported library.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads a sound environment library from a chunk reader over any data source.
  ///
  /// `SoundEnvironment_LIB::Load` opens presets by chunk id from 0 until one is missing, so it never reaches a chunk
  /// past a gap or one that repeats an id. Such a chunk is refused.
  ///
  /// # Errors
  ///
  /// Returns an error when a preset cannot be read or does not fill its chunk, or the engine would never reach a chunk.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let mut chunks: Vec<ChunkReader<D>> = reader.read_children()?;
    let mut environments: Vec<SoundEnvironment> = Vec::with_capacity(chunks.len());

    // A stable sort keeps the first of two chunks that share an id first, as the engine finds it.
    chunks.sort_by_key(|chunk| chunk.id);

    for (expected, mut chunk) in (0u32..).zip(chunks) {
      if chunk.id != expected {
        return Err(XrfError::invalid(if chunk.id < expected {
          format!(
            "Sound environment library repeats chunk {}, which the engine never loads",
            chunk.id
          )
        } else {
          format!(
            "Sound environment library has no chunk {expected}, so the engine never loads chunk {}",
            chunk.id
          )
        }));
      }

      let environment: SoundEnvironment = SoundEnvironment::read::<D>(&mut chunk)?;

      chunk.ensure_read("Expect all data to be read from sound environment chunk")?;

      environments.push(environment);
    }

    Ok(Self { environments })
  }

  /// Writes the library as `SoundEnvironment_LIB::Save` does, one chunk per preset.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails, or there are more presets than chunk ids.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    for (index, environment) in self.environments.iter().enumerate() {
      let mut chunk: ChunkWriter = ChunkWriter::new();

      environment.write(&mut chunk)?;
      chunk.flush_chunk_into(&mut writer.buffer, u32::narrow(index, "sound environment chunk")?)?;
    }

    Ok(())
  }

  /// Makes every preset version 4, as `SoundEnvironment_LIB::Save` writes it; see [`SoundEnvironment::normalize`].
  pub fn normalize(&mut self) {
    for environment in &mut self.environments {
      environment.normalize();
    }
  }

  /// Finds the first preset with a name, ignoring ASCII case, as `SoundEnvironment_LIB::Get` does.
  pub fn find_environment(&self, name: &str) -> Option<&SoundEnvironment> {
    self.find_environment_index(name).map(|index| &self.environments[index])
  }

  /// Finds a preset as [`Self::find_environment`] does, for editing.
  pub fn find_environment_mut(&mut self, name: &str) -> Option<&mut SoundEnvironment> {
    self
      .find_environment_index(name)
      .map(|index| &mut self.environments[index])
  }

  /// Finds the number of the first preset with a name, as `SoundEnvironment_LIB::GetID` does. A compiled level stores
  /// this number in its sound geometry.
  pub fn find_environment_index(&self, name: &str) -> Option<usize> {
    self
      .environments
      .iter()
      .position(|environment| environment.name.eq_ignore_ascii_case(name))
  }

  /// Appends a new preset of the EAX defaults named `name`, as the SDK's "Append" does with no preset selected.
  ///
  /// # Errors
  ///
  /// Returns an error when `name` is empty or already taken.
  pub fn append_environment(&mut self, name: &str) -> XrfResult<&mut SoundEnvironment> {
    self.push_environment(SoundEnvironment::new(name))
  }

  /// Appends a copy of the preset `source` named `name`, as `SoundEnvironment_LIB::Append` does with a parent.
  ///
  /// # Errors
  ///
  /// Returns an error when the library has no `source`, or `name` is empty or already taken.
  pub fn clone_environment(&mut self, source: &str, name: &str) -> XrfResult<&mut SoundEnvironment> {
    let mut copy: SoundEnvironment = self
      .find_environment(source)
      .ok_or_else(|| Self::new_missing_error(source))?
      .clone();

    copy.name = name.to_owned();

    self.push_environment(copy)
  }

  /// Renames the preset `from` to `to`.
  ///
  /// # Errors
  ///
  /// Returns an error when the library has no `from`, or `to` is empty or names another preset.
  pub fn rename_environment(&mut self, from: &str, to: &str) -> XrfResult {
    let index: usize = self
      .find_environment_index(from)
      .ok_or_else(|| Self::new_missing_error(from))?;

    if self.find_environment_index(to).is_some_and(|other| other != index) {
      return Err(Self::new_taken_error(to));
    }

    Self::require_name(to)?;

    self.environments[index].name = to.to_owned();

    Ok(())
  }

  /// Removes and returns the preset named `name`, as `SoundEnvironment_LIB::Remove` does.
  ///
  /// Every later preset moves down a number, so a level compiled against the old library uses the wrong presets until
  /// it is built again.
  ///
  /// # Errors
  ///
  /// Returns an error when the library has no such preset.
  pub fn remove_environment(&mut self, name: &str) -> XrfResult<SoundEnvironment> {
    let index: usize = self
      .find_environment_index(name)
      .ok_or_else(|| Self::new_missing_error(name))?;

    Ok(self.environments.remove(index))
  }

  fn push_environment(&mut self, environment: SoundEnvironment) -> XrfResult<&mut SoundEnvironment> {
    Self::require_name(&environment.name)?;

    if self.find_environment(&environment.name).is_some() {
      return Err(Self::new_taken_error(&environment.name));
    }

    self.environments.push(environment);

    Ok(self.environments.last_mut().expect("the preset was just added"))
  }

  /// Refuses an empty name, which no level could refer to.
  fn require_name(name: &str) -> XrfResult {
    if name.is_empty() {
      return Err(XrfError::invalid("A sound environment needs a name"));
    }

    Ok(())
  }

  /// Creates the error for a taken name. The engine takes the first match ignoring case, so a second preset of the name
  /// would be unreachable.
  fn new_taken_error(name: &str) -> XrfError {
    XrfError::invalid(format!("The sound environment library already holds '{name}'"))
  }

  fn new_missing_error(name: &str) -> XrfError {
    XrfError::not_found(format!("The sound environment library holds no '{name}'"))
  }
}
