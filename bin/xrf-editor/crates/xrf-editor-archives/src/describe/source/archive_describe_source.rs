use xray_chunk::ChunkReader;
use xrf_archive::{ArchiveFileDescriptor, ArchiveProject};
use xrf_editor_core::assets::{AssetTextureDescriptor, AssetTextureShape};
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XrayAsset;

use crate::browse::{ArchiveNameIndex, ArchiveWorld};
use crate::describe::description::ArchiveDescribeScope;
use crate::describe::source::ArchiveEntryReader;

/// Open subject as the describers read it.
pub enum ArchiveDescribeSource<'a> {
  Volumes {
    project: &'a ArchiveProject,
    names: &'a ArchiveNameIndex,
  },
  World {
    world: &'a ArchiveWorld,
  },
}

impl ArchiveDescribeSource<'_> {
  /// Returns the scope that lookups search, for the text about a missing file.
  pub fn get_scope(&self) -> ArchiveDescribeScope {
    match self {
      Self::Volumes { project, .. } => ArchiveDescribeScope::Volumes {
        volumes: project.list_archives().len(),
      },
      Self::World { .. } => ArchiveDescribeScope::World,
    }
  }

  /// Returns the unpacked size of an entry in bytes, or `None` when the source has no such file.
  pub fn get_size_of(&self, name: &str) -> Option<u64> {
    self.find_file(name).map(|(_, size)| size)
  }

  /// Returns the name under which this source lists an engine path, ready to select in the tree.
  pub fn find_entry(&self, path: &str) -> Option<String> {
    self.find_file(path).map(|(name, _)| name.to_owned())
  }

  /// Finds the file at an engine path in any spelling, and returns its listed name and unpacked size.
  ///
  /// A directory gives `None`, because a volume records its directories, and one read as a file would look like a
  /// malformed empty file.
  fn find_file(&self, path: &str) -> Option<(&str, u64)> {
    match self {
      Self::Volumes { project, names } => names
        .find(project, path)
        .map(|descriptor: &ArchiveFileDescriptor| (descriptor.name.as_ref(), descriptor.size_real)),
      Self::World { world } => world.find(path).map(|entry| (entry.name.as_str(), entry.size_real)),
    }
  }

  /// Opens an entry for reading: in place for a loose file, from memory for an entry of a volume.
  ///
  /// # Errors
  ///
  /// Returns an error when the source has no such entry, or it cannot be opened or read.
  pub fn open_entry(&self, name: &str) -> XrfResult<ArchiveEntryReader> {
    match self {
      Self::Volumes { .. } => Ok(ArchiveEntryReader::Held(ChunkReader::from_vec(self.read_bytes(name)?)?)),
      Self::World { world } => {
        let asset: XrayAsset = world.find_asset(name)?;

        match asset.to_physical_path() {
          Some(path) => Ok(ArchiveEntryReader::Sliced(ChunkReader::from_path(path)?)),
          None => Ok(ArchiveEntryReader::Held(ChunkReader::from_vec(
            world.search.read_asset(&asset)?,
          )?)),
        }
      }
    }
  }

  /// Reads the unpacked bytes of an entry, for `name` in any spelling.
  ///
  /// # Errors
  ///
  /// Returns an error when the source has no such entry, or its bytes cannot be read.
  pub fn read_bytes(&self, name: &str) -> XrfResult<Vec<u8>> {
    match self {
      Self::Volumes { project, names } => project.read_file_bytes(names.resolve(project, name)),
      Self::World { world } => world.search.read(name),
    }
  }

  /// Returns the shape a texture's header declares, or `None` when the texture is missing or its header does not parse.
  ///
  /// A loose file costs only the read of its header, an entry of a volume its whole payload.
  pub fn get_texture_shape(&self, name: &str) -> Option<AssetTextureShape> {
    self.describe_texture(name).ok()?.shape
  }

  /// Describes a texture by its size, and by its header when that parses.
  ///
  /// # Errors
  ///
  /// Returns an error when the source has no such entry, or its bytes cannot be read.
  pub fn describe_texture(&self, name: &str) -> XrfResult<AssetTextureDescriptor> {
    match self {
      Self::Volumes { .. } => Ok(AssetTextureDescriptor::of_bytes(&self.read_bytes(name)?)),
      Self::World { world } => AssetTextureDescriptor::describe(&world.search, &world.find_asset(name)?)
        .ok_or_else(|| XrfError::invalid(format!("'{name}' could not be read at all"))),
    }
  }
}
