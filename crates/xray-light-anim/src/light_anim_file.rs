use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};

use crate::light_anim_item::LightAnimItem;

/// Colour animation library, `lanims.xr`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LightAnimFile {
  /// Format version; 0 stores colours as BGR, which the engine swaps on load and saves as version 1.
  pub version: u16,
  pub items: Vec<LightAnimItem>,
}

impl LightAnimFile {
  /// Path of the library under `$game_data$`, as `ELightAnimLibrary::Load` reads it.
  pub const FILE_NAME: &'static str = "lanims.xr";

  pub const VERSION_CHUNK_ID: u32 = 0x0000;
  pub const ITEMS_CHUNK_ID: u32 = 0x0001;

  /// Version whose colours are stored with red and blue swapped.
  pub const BGR_VERSION: u16 = 0;
  /// Version `ELightAnimLibrary::Save` writes (`LANIM_VERSION`), with colours stored as RGB.
  pub const VERSION: u16 = 1;

  /// Reads a colour animation library from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened or is not a valid colour animation library.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "Light animation library was not read")?)
  }

  /// Reads a colour animation library from an open file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is not a valid colour animation library.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads a colour animation library from bytes, such as an archived entry's.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a valid colour animation library.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads a library from a chunk reader.
  ///
  /// As in `ELightAnimLibrary::Load`, a file without a version chunk reads as version 0, and one without an animation
  /// list holds none.
  ///
  /// # Errors
  ///
  /// Returns an error when an animation cannot be read.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    Ok(Self {
      version: ChunkReader::read_optional_by_id(&chunks, Self::VERSION_CHUNK_ID, |chunk| Ok(chunk.read_u16()?))?
        .unwrap_or(Self::BGR_VERSION),
      items: ChunkReader::read_optional_by_id(&chunks, Self::ITEMS_CHUNK_ID, Self::read_items::<D>)?
        .unwrap_or_default(),
    })
  }

  /// Writes the library in the chunk order `ELightAnimLibrary::Load` reads.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails, or the list is too long to number its chunks.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    let mut version: ChunkWriter = ChunkWriter::new();

    version.write_u16(self.version)?;
    version.flush_chunk_into(&mut writer.buffer, Self::VERSION_CHUNK_ID)?;

    let mut items: ChunkWriter = ChunkWriter::new();

    for (index, item) in self.items.iter().enumerate() {
      let mut chunk: ChunkWriter = ChunkWriter::new();

      item.write(&mut chunk)?;
      chunk.flush_chunk_into(&mut items.buffer, u32::narrow(index, "light animation chunk")?)?;
    }

    items.flush_chunk_into(&mut writer.buffer, Self::ITEMS_CHUNK_ID)?;

    Ok(())
  }

  /// Reads the animations as `ELightAnimLibrary::Load` does, from chunk 0 up to the first missing id.
  ///
  /// An animation numbered past a gap never reaches the game.
  fn read_items<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Vec<LightAnimItem>> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;
    let mut items: Vec<LightAnimItem> = Vec::with_capacity(chunks.len());

    while let Some(mut chunk) = ChunkReader::find_optional_by_id(&chunks, items.len() as u32) {
      items.push(LightAnimItem::read::<D>(&mut chunk)?);
    }

    Ok(items)
  }

  /// Returns the first animation named exactly `name`, case included, as `ELightAnimLibrary::FindItem`.
  ///
  /// An empty name, which every lamp without an animation carries, finds nothing.
  pub fn find_item(&self, name: &str) -> Option<&LightAnimItem> {
    if name.is_empty() {
      return None;
    }

    self.items.iter().find(|item| item.name == name)
  }

  /// Returns the animation [`Self::find_item`] finds, for editing.
  pub fn find_item_mut(&mut self, name: &str) -> Option<&mut LightAnimItem> {
    if name.is_empty() {
      return None;
    }

    self.items.iter_mut().find(|item| item.name == name)
  }

  /// Converts the library to what `ELightAnimLibrary::Load` holds and `Save` writes.
  ///
  /// It becomes version 1, a version 0 library's red and blue are exchanged, and every animation's keys are ordered by
  /// frame, one per frame.
  pub fn normalize(&mut self) {
    let is_bgr: bool = self.is_bgr();

    for item in &mut self.items {
      item.normalize_keys(is_bgr);
    }

    self.version = Self::VERSION;
  }

  /// Appends a new animation, as `ELightAnimLibrary::AppendItem` without a source: the default rate and length, keyed
  /// transparent black at frame 0.
  ///
  /// # Errors
  ///
  /// Returns an error for an empty name, or one the library already holds.
  pub fn append_item(&mut self, name: &str) -> XrfResult<&mut LightAnimItem> {
    self.push_item(LightAnimItem::new(name))
  }

  /// Appends a copy of the animation `source` under `name`, as `ELightAnimLibrary::AppendItem` from a source.
  ///
  /// # Errors
  ///
  /// Returns an error when the library holds no `source`, or `name` is empty or already taken.
  pub fn clone_item(&mut self, source: &str, name: &str) -> XrfResult<&mut LightAnimItem> {
    let mut copy: LightAnimItem = self
      .find_item(source)
      .ok_or_else(|| Self::new_missing_error(source))?
      .clone();

    copy.name = name.to_owned();

    self.push_item(copy)
  }

  /// Renames the animation `from` to `to`, as `ELightAnimLibrary::RenameObject`.
  ///
  /// # Errors
  ///
  /// Returns an error when the library holds no `from`, or `to` is empty or already taken by another animation.
  pub fn rename_item(&mut self, from: &str, to: &str) -> XrfResult {
    if from != to {
      self.require_free_name(to)?;
    }

    self
      .find_item_mut(from)
      .ok_or_else(|| Self::new_missing_error(from))?
      .name = to.to_owned();

    Ok(())
  }

  /// Removes the animation `name`, keeping the others in order, as `ELightAnimLibrary::RemoveObject`.
  ///
  /// # Errors
  ///
  /// Returns an error when the library holds no such animation.
  pub fn remove_item(&mut self, name: &str) -> XrfResult<LightAnimItem> {
    let index: usize = self
      .items
      .iter()
      .position(|item| !name.is_empty() && item.name == name)
      .ok_or_else(|| Self::new_missing_error(name))?;

    Ok(self.items.remove(index))
  }

  fn push_item(&mut self, item: LightAnimItem) -> XrfResult<&mut LightAnimItem> {
    self.require_free_name(&item.name)?;
    self.items.push(item);

    Ok(self.items.last_mut().expect("the animation was just added"))
  }

  /// Fails for an empty or taken name: the engine finds the first animation of a name, so a second is unreachable.
  fn require_free_name(&self, name: &str) -> XrfResult {
    if name.is_empty() {
      return Err(XrfError::invalid("A light animation needs a name"));
    }

    if self.find_item(name).is_some() {
      return Err(XrfError::invalid(format!(
        "The light animation library already holds '{name}'"
      )));
    }

    Ok(())
  }

  fn new_missing_error(name: &str) -> XrfError {
    XrfError::not_found(format!("The light animation library holds no '{name}'"))
  }

  /// Returns the number of keys across every animation.
  pub fn get_keys_count(&self) -> usize {
    self.items.iter().map(|item| item.keys.len()).sum()
  }

  /// Returns whether the colours are stored with red and blue swapped, which the engine corrects on load.
  pub const fn is_bgr(&self) -> bool {
    self.version == Self::BGR_VERSION
  }
}
