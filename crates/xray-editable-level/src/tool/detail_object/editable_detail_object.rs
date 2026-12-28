use xray_chunk::{ChunkLayout, ChunkReader, ChunkSequence, ChunkWriter, InMemoryChunkDataSource, XrayRead, XrayWrite};
use xrf_error::{XrfError, XrfResult};

/// Detail object of the detail tool, `EDetail`: a library object and its planting settings.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableDetailObject {
  /// Path of the library object under `$objects$` without its extension, such as `detail\trava_green`.
  pub reference: String,
  /// Scale range of the planted copies.
  pub min_scale: f32,
  pub max_scale: f32,
  /// Multiplier of the tool's density.
  pub density_factor: f32,
  /// Flags of `EDetail`, such as [`Self::NO_WAVING_FLAG`].
  pub flags: u32,
  /// Stored order of the object's chunks, with unknown and repeated ones.
  pub layout: ChunkLayout,
}

impl EditableDetailObject {
  /// `DETOBJ_VERSION`, the only version the editor loads.
  pub const VERSION: u32 = 1;

  /// `DO_NO_WAVING`: the object stands still in the wind.
  pub const NO_WAVING_FLAG: u32 = 1;

  /// Density factor of a new object, and of one stored without its chunk.
  pub const DEFAULT_DENSITY_FACTOR: f32 = 1.0;

  const VERSION_CHUNK_ID: u32 = 0x1000;
  const REFERENCE_CHUNK_ID: u32 = 0x0101;
  const SCALE_LIMITS_CHUNK_ID: u32 = 0x0102;
  const DENSITY_FACTOR_CHUNK_ID: u32 = 0x0103;
  const FLAGS_CHUNK_ID: u32 = 0x0104;

  /// Creates an object planting `reference` at the default density.
  pub fn new(reference: impl Into<String>, min_scale: f32, max_scale: f32, flags: u32) -> Self {
    Self {
      reference: reference.into(),
      min_scale,
      max_scale,
      density_factor: Self::DEFAULT_DENSITY_FACTOR,
      flags,
      layout: ChunkLayout::default(),
    }
  }

  /// Reads the object as `EDetail::Load` does, but keeps a zero minimum scale or a maximum below it, which the editor
  /// fixes on load.
  ///
  /// The editor takes the first chunk of each id (`IReader::find_chunk`), so repeated and unknown chunks are only kept
  /// in [`Self::layout`].
  ///
  /// # Errors
  ///
  /// Returns an error when a chunk the editor asserts on is missing, the version is another, or a chunk does not hold
  /// exactly what it is read as.
  pub(crate) fn read(reader: &mut ChunkReader<InMemoryChunkDataSource>) -> XrfResult<Self> {
    let mut version: Option<u32> = None;
    let mut reference: Option<String> = None;
    let mut scale_limits: Option<(f32, f32)> = None;
    let mut density_factor: Option<f32> = None;
    let mut flags: Option<u32> = None;
    let layout: ChunkLayout = ChunkLayout::read(reader, |chunk| {
      match chunk.id {
        Self::VERSION_CHUNK_ID if version.is_none() => version = Some(chunk.read_u32_payload()?),
        Self::REFERENCE_CHUNK_ID if reference.is_none() => {
          reference = Some(chunk.read_whole_payload(
            "Expect the detail object reference chunk to hold exactly its name",
            |chunk| chunk.read_w1251_string(),
          )?);
        }
        Self::SCALE_LIMITS_CHUNK_ID if scale_limits.is_none() => {
          scale_limits = Some(chunk.read_whole_payload(
            "Expect the detail object scale chunk to hold exactly its two limits",
            |chunk| Ok((chunk.read_f32()?, chunk.read_f32()?)),
          )?);
        }
        Self::DENSITY_FACTOR_CHUNK_ID if density_factor.is_none() => {
          density_factor = Some(chunk.read_f32_payload()?);
        }
        Self::FLAGS_CHUNK_ID if flags.is_none() => flags = Some(chunk.read_u32_payload()?),
        _ => return Ok(false),
      }

      Ok(true)
    })?;
    let version: u32 = Self::require(version, "version")?;

    if version != Self::VERSION {
      return Err(XrfError::invalid(format!(
        "Detail object version {version} is not {}",
        Self::VERSION
      )));
    }

    let (min_scale, max_scale) = Self::require(scale_limits, "scale")?;

    Ok(Self {
      reference: Self::require(reference, "reference")?,
      min_scale,
      max_scale,
      density_factor: density_factor.unwrap_or(Self::DEFAULT_DENSITY_FACTOR),
      flags: flags.unwrap_or_default(),
      layout,
    })
  }

  /// Fails when the chunk `what`, which `EDetail::Load` asserts on, is missing.
  fn require<V>(value: Option<V>, what: &str) -> XrfResult<V> {
    value.ok_or_else(|| {
      XrfError::invalid(format!(
        "Detail object has no {what} chunk, which the editor asserts on"
      ))
    })
  }

  /// Writes the object as `EDetail::Save` does, in the chunk order of [`Self::layout`].
  ///
  /// # Errors
  ///
  /// Returns an error when the reference does not encode.
  pub(crate) fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    let mut sequence: ChunkSequence = ChunkSequence::new();
    let mut chunk = |id: u32, write: &dyn Fn(&mut ChunkWriter) -> XrfResult| -> XrfResult { sequence.push(id, write) };

    chunk(Self::VERSION_CHUNK_ID, &|child| Ok(child.write_u32(Self::VERSION)?))?;
    chunk(Self::REFERENCE_CHUNK_ID, &|child| {
      child.write_w1251_string(&self.reference)?;
      Ok(())
    })?;
    chunk(Self::SCALE_LIMITS_CHUNK_ID, &|child| {
      child.write_f32(self.min_scale)?;
      Ok(child.write_f32(self.max_scale)?)
    })?;
    chunk(Self::DENSITY_FACTOR_CHUNK_ID, &|child| {
      Ok(child.write_f32(self.density_factor)?)
    })?;
    chunk(Self::FLAGS_CHUNK_ID, &|child| Ok(child.write_u32(self.flags)?))?;

    self.layout.write(writer, sequence)
  }
}
