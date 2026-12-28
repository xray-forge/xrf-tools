use std::borrow::Cow;
use std::path::{Path, PathBuf};

use crate::module::{DumpModule, ModuleId, ModuleImage};
use crate::symbols::pdb_symbols::PdbSymbols;

/// Directories that may hold the modules and symbols of a crashed build, such as an extracted symbols archive.
///
/// The paths that the dump itself records are tried after them, so a build made on this machine needs no directory;
/// never a network one, as Windows signs in to whatever host a stranger's dump names. A file counts only if its id is
/// the module's.
#[derive(Clone, Debug, Default)]
pub struct SymbolDirectories {
  directories: Vec<PathBuf>,
}

/// File found for a module, with whether another build's was passed over.
pub(crate) struct Found<T> {
  pub(crate) file: Option<T>,
  pub(crate) is_mismatched: bool,
}

impl SymbolDirectories {
  /// Creates the list, searched in order.
  pub fn new(directories: Vec<PathBuf>) -> Self {
    Self { directories }
  }

  /// Finds the executable or library of `module`.
  pub(crate) fn find_image(&self, module: &DumpModule) -> Found<ModuleImage> {
    let candidates = self.list_candidates(&module.path, None);

    Self::find(module, candidates, |path| {
      let image: ModuleImage = ModuleImage::read(path).ok()?;

      Some((image.id == module.id, image))
    })
  }

  /// Finds the `.pdb` of `module`, also beside its `image`.
  pub(crate) fn find_pdb(&self, module: &DumpModule, image: Option<&ModuleImage>) -> Found<PathBuf> {
    let candidates = module
      .symbols_path
      .as_deref()
      .map(|path| self.list_candidates(path, image.and_then(|image| image.path.parent())))
      .unwrap_or_default();

    Self::find(module, candidates, |path| {
      let guid: [u8; 16] = PdbSymbols::read_guid(&path).ok()?;

      Some((module.id.is_some_and(|id: ModuleId| id.is_of_guid(guid)), path))
    })
  }

  /// Returns the paths that may hold the file recorded at `path`.
  fn list_candidates(&self, path: &Path, beside: Option<&Path>) -> Vec<PathBuf> {
    let name: String = DumpModule::get_file_name(path);

    self
      .directories
      .iter()
      .map(PathBuf::as_path)
      .chain(beside)
      .map(|directory| directory.join(&name))
      .chain(Some(path.to_path_buf()).filter(|path| Self::is_local_path(path)))
      .filter(|path| path.is_file())
      .collect()
  }

  /// Returns whether `path` is one of this machine: `C:\...`, `/...` or a bare name. Windows has many ways to write a
  /// network path, so anything else is taken for one.
  pub(crate) fn is_local_path(path: &Path) -> bool {
    let path: Cow<'_, str> = path.to_string_lossy();

    match path.as_bytes() {
      [drive, b':', b'/' | b'\\', ..] => drive.is_ascii_alphabetic(),
      [b'/', b'/' | b'\\' | b'?', ..] => false,
      [b'/', ..] => true,
      name => !name.iter().any(|byte| matches!(byte, b'/' | b'\\' | b':')),
    }
  }

  /// Returns the first candidate that `read` finds to be the module's own.
  fn find<T>(module: &DumpModule, candidates: Vec<PathBuf>, read: impl Fn(PathBuf) -> Option<(bool, T)>) -> Found<T> {
    let mut is_mismatched: bool = false;

    if module.id.is_some() {
      for (is_same, file) in candidates.into_iter().filter_map(read) {
        if is_same {
          return Found {
            file: Some(file),
            is_mismatched: false,
          };
        }

        is_mismatched = true;
      }
    }

    Found {
      file: None,
      is_mismatched,
    }
  }
}
