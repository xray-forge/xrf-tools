use std::path::Path;

use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};

use crate::library::ShaderBlender;

/// Compiled blender library, `shaders.xr`.
///
/// Reading refuses a library without its blenders chunk, a blender the engine never loads, a name defined twice, and a
/// blender that is not read whole.
#[derive(Debug, Default)]
pub struct ShaderLibraryFile {
  blenders: HashMap<String, ShaderBlender>,
}

impl ShaderLibraryFile {
  pub const BLENDERS_CHUNK_ID: u32 = 2;

  pub fn read_from_path<P: AsRef<Path>>(path: P) -> XrfResult<Self> {
    Self::read_from_file(open_file(&path, "Shader library was not read")?)
  }

  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads the library from bytes, for one stored in an archive.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;
    let mut blenders: ChunkReader<D> = ChunkReader::find_required_by_id(&chunks, Self::BLENDERS_CHUNK_ID)?;

    Self::read_blenders(&mut blenders)
  }

  /// Finds a blender by its exact shader name.
  pub fn find_blender(&self, name: &str) -> Option<&ShaderBlender> {
    self.blenders.get(name)
  }

  pub fn contains_blender(&self, name: &str) -> bool {
    self.blenders.contains_key(name)
  }

  pub fn blenders_count(&self) -> usize {
    self.blenders.len()
  }

  pub fn blenders(&self) -> impl Iterator<Item = &ShaderBlender> {
    self.blenders.values()
  }

  /// Reads every blender chunk, refusing a name defined twice.
  ///
  /// The engine and the SDK open blender chunks by ID, from 0 up, until one is missing
  /// (`CResourceManager::OnDeviceCreate`, `CSHEngineTools::Load`). A chunk after a gap or with a repeated ID is never
  /// loaded, so it is refused.
  fn read_blenders<D: ChunkDataSource>(blenders: &mut ChunkReader<D>) -> XrfResult<Self> {
    let mut chunks: Vec<ChunkReader<D>> = blenders.read_children()?;
    let mut library: HashMap<String, ShaderBlender> = HashMap::with_capacity(chunks.len());

    // Stable, so of two chunks with one ID the first in the file stays first, the one the engine finds.
    chunks.sort_by_key(|chunk| chunk.id);

    for (expected, mut chunk) in (0u32..).zip(chunks) {
      if chunk.id != expected {
        return Err(XrfError::invalid(if chunk.id < expected {
          format!(
            "Shader library repeats blender chunk {}, which the engine never loads",
            chunk.id
          )
        } else {
          format!(
            "Shader library has no blender chunk {expected}, so the engine never loads chunk {}",
            chunk.id
          )
        }));
      }

      let blender: ShaderBlender = ShaderBlender::read::<D>(&mut chunk)?;

      chunk.ensure_read("Expect all data to be read from shader blender")?;

      if library.contains_key(&blender.name) {
        return Err(XrfError::invalid(format!(
          "Shader library contains duplicate blender '{}'",
          blender.name
        )));
      }

      library.insert(blender.name.clone(), blender);
    }

    Ok(Self { blenders: library })
  }
}
