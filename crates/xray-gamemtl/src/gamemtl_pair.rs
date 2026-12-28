use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, NamedFlag, XrayRead, XrayWrite};
use xrf_error::XrfResult;

/// Effects of two materials meeting, `SGameMtlPair` (`xrMaterialSystem/GameMtlLib_Engine.cpp`).
///
/// The lists are stored resolved: on save the editor copies what a pair inherits into its own strings. The engine plays
/// them as they are and never reads `parent_id`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameMtlPair {
  /// Library numbers of the two materials.
  pub material_a: u32,
  pub material_b: u32,
  pub id: u32,
  /// Pair the editor takes unset properties from, or `NO_PARENT_ID`.
  pub parent_id: u32,
  /// `PROPERTY_*` bits the pair sets itself rather than inherits.
  pub own_properties: u32,
  pub breaking_sounds: String,
  pub step_sounds: String,
  pub collide_sounds: String,
  pub collide_particles: String,
  pub collide_marks: String,
}

impl GameMtlPair {
  pub const PAIR_CHUNK_ID: u32 = 0x1000;
  pub const BREAKING_CHUNK_ID: u32 = 0x1002;
  pub const STEP_CHUNK_ID: u32 = 0x1003;
  pub const COLLIDE_CHUNK_ID: u32 = 0x1005;

  /// Parent number of a pair that inherits from nothing, `GAMEMTL_NONE_ID`.
  pub const NO_PARENT_ID: u32 = u32::MAX;

  pub const PROPERTY_BREAKING_SOUNDS: u32 = 1 << 1;
  pub const PROPERTY_STEP_SOUNDS: u32 = 1 << 2;
  pub const PROPERTY_COLLIDE_SOUNDS: u32 = 1 << 4;
  pub const PROPERTY_COLLIDE_PARTICLES: u32 = 1 << 5;
  pub const PROPERTY_COLLIDE_MARKS: u32 = 1 << 6;

  /// Every property a pair can set itself, in bit order; bits 0 and 3 are the retired flotation and collide-sound bits.
  pub const PROPERTY_NAMES: [NamedFlag; 5] = [
    NamedFlag::new(Self::PROPERTY_BREAKING_SOUNDS, "breaking sounds"),
    NamedFlag::new(Self::PROPERTY_STEP_SOUNDS, "step sounds"),
    NamedFlag::new(Self::PROPERTY_COLLIDE_SOUNDS, "collide sounds"),
    NamedFlag::new(Self::PROPERTY_COLLIDE_PARTICLES, "collide particles"),
    NamedFlag::new(Self::PROPERTY_COLLIDE_MARKS, "collide marks"),
  ];

  /// Most entries a sound list may hold before the engine asserts on load, `GAMEMTL_SUBITEM_COUNT + 2`.
  pub const MAX_SOUNDS: usize = 6;
  /// Most entries a particle or mark list may hold before the engine asserts on load, `GAMEMTL_SUBITEM_COUNT`.
  pub const MAX_EFFECTS: usize = 4;

  /// Creates a pair without a parent, as `CGameMtlLibrary::CreateMaterialPair`: it sets every property itself, and its
  /// lists are empty.
  pub fn new(id: u32, material_a: u32, material_b: u32) -> Self {
    Self {
      material_a,
      material_b,
      id,
      parent_id: Self::NO_PARENT_ID,
      own_properties: u32::MAX,
      breaking_sounds: String::new(),
      step_sounds: String::new(),
      collide_sounds: String::new(),
      collide_particles: String::new(),
      collide_marks: String::new(),
    }
  }

  /// Reads one pair from its chunk.
  ///
  /// # Errors
  ///
  /// Returns an error when a chunk the engine asserts on is absent, or a chunk has the wrong size.
  pub fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    let mut head: ChunkReader<D> = ChunkReader::find_required_by_id(&chunks, Self::PAIR_CHUNK_ID)?;
    let mut collide: ChunkReader<D> = ChunkReader::find_required_by_id(&chunks, Self::COLLIDE_CHUNK_ID)?;

    let pair: Self = Self {
      material_a: head.read_u32()?,
      material_b: head.read_u32()?,
      id: head.read_u32()?,
      parent_id: head.read_u32()?,
      own_properties: head.read_u32()?,
      breaking_sounds: ChunkReader::find_required_by_id(&chunks, Self::BREAKING_CHUNK_ID)?
        .read_w1251_string_payload()?,
      step_sounds: ChunkReader::find_required_by_id(&chunks, Self::STEP_CHUNK_ID)?.read_w1251_string_payload()?,
      collide_sounds: collide.read_w1251_string()?,
      collide_particles: collide.read_w1251_string()?,
      collide_marks: collide.read_w1251_string()?,
    };

    head.ensure_read("All data should be read in game material pair chunk")?;
    collide.ensure_read("All data should be read in game material pair collide chunk")?;

    Ok(pair)
  }

  /// Writes the pair in the editor's chunk order.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    let mut pair: ChunkWriter = ChunkWriter::new();

    pair.write_u32(self.material_a)?;
    pair.write_u32(self.material_b)?;
    pair.write_u32(self.id)?;
    pair.write_u32(self.parent_id)?;
    pair.write_u32(self.own_properties)?;
    pair.flush_chunk_into(&mut writer.buffer, Self::PAIR_CHUNK_ID)?;

    let mut breaking: ChunkWriter = ChunkWriter::new();

    breaking.write_w1251_string(&self.breaking_sounds)?;
    breaking.flush_chunk_into(&mut writer.buffer, Self::BREAKING_CHUNK_ID)?;

    let mut step: ChunkWriter = ChunkWriter::new();

    step.write_w1251_string(&self.step_sounds)?;
    step.flush_chunk_into(&mut writer.buffer, Self::STEP_CHUNK_ID)?;

    let mut collide: ChunkWriter = ChunkWriter::new();

    collide.write_w1251_string(&self.collide_sounds)?;
    collide.write_w1251_string(&self.collide_particles)?;
    collide.write_w1251_string(&self.collide_marks)?;
    collide.flush_chunk_into(&mut writer.buffer, Self::COLLIDE_CHUNK_ID)?;

    Ok(())
  }

  /// Returns whether the pair joins the two materials, in either order, as `SGameMtlPair::IsPair`.
  pub const fn is_pair(&self, material_a: u32, material_b: u32) -> bool {
    (self.material_a == material_a && self.material_b == material_b)
      || (self.material_a == material_b && self.material_b == material_a)
  }

  /// Returns whether the editor takes the pair's unset properties from another pair.
  pub const fn has_parent(&self) -> bool {
    self.parent_id != Self::NO_PARENT_ID
  }

  /// Returns the names of the properties the pair sets itself.
  pub fn get_own_properties(&self) -> Vec<&'static str> {
    NamedFlag::list_set_names(&Self::PROPERTY_NAMES, self.own_properties)
  }

  /// Returns the entries the engine loads from one of a pair's lists, trimmed as `_GetItem` does.
  ///
  /// The count stops at the first empty entry between two commas, as `_GetItemCount` does: `a,,b` gives `a` and an
  /// empty entry, and `b` is never loaded.
  pub fn split_list(list: &str) -> Vec<&str> {
    list
      .split(',')
      .take(Self::count_list(list))
      .map(|item| item.trim_matches(|character: char| character <= ' '))
      .collect()
  }

  /// Counts the entries of a comma-separated list as `_GetItemCount` does.
  fn count_list(list: &str) -> usize {
    if list.is_empty() {
      return 0;
    }

    let mut count: usize = 0;
    let mut rest: &str = list;

    while let Some(position) = rest.find(',') {
      rest = &rest[position + 1..];
      count += 1;

      if rest.starts_with(',') {
        break;
      }
    }

    count + usize::from(!rest.is_empty())
  }
}
