use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};

use crate::gamemtl_material::GameMtlMaterial;
use crate::gamemtl_pair::GameMtlPair;
use crate::gamemtl_version::GameMtlVersion;

/// Game material library, `gamemtl.xr`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameMtlFile {
  pub version: u16,
  /// Next number the editor would assign, one past the highest ever used, not a count.
  pub material_index: u32,
  pub material_pair_index: u32,
  pub materials: Vec<GameMtlMaterial>,
  pub pairs: Vec<GameMtlPair>,
}

impl GameMtlFile {
  /// Path of the library under `$game_data$`, `GAMEMTL_FILENAME`.
  pub const FILE_NAME: &'static str = "gamemtl.xr";

  /// Only version `CGameMtlLibrary::Load` accepts, `GAMEMTL_VERSION_COP`; it logs and gives up on any other.
  pub const CURRENT_VERSION: u16 = 1;

  pub const VERSION_CHUNK_ID: u32 = 0x1000;
  pub const AUTOINCREMENT_CHUNK_ID: u32 = 0x1001;
  pub const MATERIALS_CHUNK_ID: u32 = 0x1002;
  pub const PAIRS_CHUNK_ID: u32 = 0x1003;

  /// Creates a library whose next numbers continue from the highest material and pair numbers, as the editor's do.
  pub fn new(materials: Vec<GameMtlMaterial>, pairs: Vec<GameMtlPair>) -> Self {
    Self {
      version: Self::CURRENT_VERSION,
      material_index: Self::get_next_number(materials.iter().map(|material| material.id)),
      material_pair_index: Self::get_next_number(pairs.iter().map(|pair| pair.id)),
      materials,
      pairs,
    }
  }

  /// Returns one past the highest of the numbers.
  fn get_next_number(numbers: impl Iterator<Item = u32>) -> u32 {
    numbers.max().map_or(0, |number| number.saturating_add(1))
  }

  /// Reads a material library from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened or is not a valid material library.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "Game material library was not read")?)
  }

  /// Reads a material library from an open file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is not a valid material library.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads a material library from bytes, such as an archived entry's.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a valid material library.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads a material library from a chunk reader.
  ///
  /// # Errors
  ///
  /// Returns an error when the version or numbering chunk is absent or has the wrong size, the version is not one the
  /// engine reads, or a material or pair cannot be read.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;
    let version: u16 = ChunkReader::find_required_by_id(&chunks, Self::VERSION_CHUNK_ID)?.read_u16_payload()?;

    if version != Self::CURRENT_VERSION {
      return Err(XrfError::unsupported(format!(
        "Unexpected game material library version {version} on read, only version {} is implemented",
        Self::CURRENT_VERSION
      )));
    }

    let mut autoincrement: ChunkReader<D> = ChunkReader::find_required_by_id(&chunks, Self::AUTOINCREMENT_CHUNK_ID)?;
    let material_index: u32 = autoincrement.read_u32()?;
    let material_pair_index: u32 = autoincrement.read_u32()?;

    autoincrement.ensure_read("All data should be read in game material numbering chunk")?;

    Ok(Self {
      version,
      material_index,
      material_pair_index,
      materials: ChunkReader::read_optional_by_id(&chunks, Self::MATERIALS_CHUNK_ID, Self::read_materials::<D>)?
        .unwrap_or_default(),
      pairs: ChunkReader::read_optional_by_id(&chunks, Self::PAIRS_CHUNK_ID, Self::read_pairs::<D>)?
        .unwrap_or_default(),
    })
  }

  /// Writes the library in the chunk order `CGameMtlLibrary::Load` reads.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails, or a list is too long to number its chunks.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    let mut version: ChunkWriter = ChunkWriter::new();

    version.write_u16(self.version)?;
    version.flush_chunk_into(&mut writer.buffer, Self::VERSION_CHUNK_ID)?;

    let mut autoincrement: ChunkWriter = ChunkWriter::new();

    autoincrement.write_u32(self.material_index)?;
    autoincrement.write_u32(self.material_pair_index)?;
    autoincrement.flush_chunk_into(&mut writer.buffer, Self::AUTOINCREMENT_CHUNK_ID)?;

    let mut materials: ChunkWriter = ChunkWriter::new();

    for (index, material) in self.materials.iter().enumerate() {
      let mut chunk: ChunkWriter = ChunkWriter::new();

      material.write(&mut chunk)?;
      chunk.flush_chunk_into(&mut materials.buffer, u32::narrow(index, "game material chunk")?)?;
    }

    materials.flush_chunk_into(&mut writer.buffer, Self::MATERIALS_CHUNK_ID)?;

    let mut pairs: ChunkWriter = ChunkWriter::new();

    for (index, pair) in self.pairs.iter().enumerate() {
      let mut chunk: ChunkWriter = ChunkWriter::new();

      pair.write(&mut chunk)?;
      chunk.flush_chunk_into(&mut pairs.buffer, u32::narrow(index, "game material pair chunk")?)?;
    }

    pairs.flush_chunk_into(&mut writer.buffer, Self::PAIRS_CHUNK_ID)?;

    Ok(())
  }

  /// Reads every material, one per child chunk, in stored order.
  fn read_materials<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Vec<GameMtlMaterial>> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;
    let mut materials: Vec<GameMtlMaterial> = Vec::with_capacity(chunks.len());

    for mut chunk in chunks {
      materials.push(GameMtlMaterial::read::<D>(&mut chunk)?);
    }

    Ok(materials)
  }

  /// Reads every pair, one per child chunk.
  fn read_pairs<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Vec<GameMtlPair>> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;
    let mut pairs: Vec<GameMtlPair> = Vec::with_capacity(chunks.len());

    for mut chunk in chunks {
      pairs.push(GameMtlPair::read::<D>(&mut chunk)?);
    }

    Ok(pairs)
  }
}

impl GameMtlFile {
  /// Returns the material with this library number, or `None`.
  pub fn find_material(&self, id: u32) -> Option<&GameMtlMaterial> {
    self.materials.iter().find(|material| material.id == id)
  }

  /// Returns the material with this name, ignoring ASCII case as `CGameMtlLibrary::GetMaterial` does, or `None`.
  pub fn find_material_by_name(&self, name: &str) -> Option<&GameMtlMaterial> {
    self
      .materials
      .iter()
      .find(|material| material.name.eq_ignore_ascii_case(name))
  }

  /// Returns the pair of two materials in either order, or `None` where they have none, as two static materials do.
  ///
  /// Of two pairs of the same materials it returns the later, which is the one `CGameMtlLibrary::Load` leaves in place.
  pub fn find_pair(&self, material_a: u32, material_b: u32) -> Option<&GameMtlPair> {
    self
      .pairs
      .iter()
      .rev()
      .find(|pair| pair.is_pair(material_a, material_b))
  }

  /// Returns the pair's material names as `a - b`, like `SGameMtlPair::dbg_Name`, with the number of a material the
  /// library does not define.
  pub fn get_pair_label(&self, pair: &GameMtlPair) -> String {
    let name = |id: u32| {
      self
        .find_material(id)
        .map_or_else(|| id.to_string(), |material| material.name.clone())
    };

    format!("{} - {}", name(pair.material_a), name(pair.material_b))
  }

  /// Returns every non-empty entry of one of the pairs' lists, split as the engine does, with the number of pairs
  /// naming it.
  pub fn get_list_entries<'a>(&'a self, list: impl Fn(&'a GameMtlPair) -> &'a str) -> BTreeMap<&'a str, usize> {
    let mut entries: BTreeMap<&str, usize> = BTreeMap::new();

    for pair in &self.pairs {
      for entry in GameMtlPair::split_list(list(pair)) {
        if !entry.is_empty() {
          *entries.entry(entry).or_default() += 1;
        }
      }
    }

    entries
  }

  /// Returns the number of materials flagged dynamic, which moving objects and their bones are made of.
  pub fn get_dynamic_materials_count(&self) -> usize {
    self.materials.iter().filter(|material| material.is_dynamic()).count()
  }

  /// Returns the number of pairs with a parent, from which the editor takes their unset properties.
  pub fn get_inheriting_pairs_count(&self) -> usize {
    self.pairs.iter().filter(|pair| pair.has_parent()).count()
  }

  /// Returns the game `CGameMtlLibrary::Load` takes the library for, by its newest material; Shadow of Chernobyl for
  /// none.
  pub fn get_game_version(&self) -> GameMtlVersion {
    self
      .materials
      .iter()
      .map(GameMtlMaterial::get_game_version)
      .max()
      .unwrap_or(GameMtlVersion::ShadowOfChernobyl)
  }
}
