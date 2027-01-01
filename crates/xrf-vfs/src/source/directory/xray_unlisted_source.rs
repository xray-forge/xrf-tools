use std::ffi::OsString;
use std::io::{Read, Result as IoResult};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, format_path};

use crate::asset::XrayAssetContainer;
use crate::source::{XrayAssetSource, XrayFileStamp, XraySourceKind, label_from_path};

/// Directory of loose files that is not indexed: each lookup asks the disk for its file, and `list_entries` lists none.
///
/// It serves a directory that is no game tree, which may hold any number of other files.
#[derive(Debug)]
pub(crate) struct XrayUnlistedSource {
  label: String,
  root: PathBuf,
  /// Names in each directory that a lookup had to list, by the lowercase name. A file added later is found only by its
  /// own spelling.
  listed: Mutex<HashMap<PathBuf, HashMap<String, OsString>>>,
}

impl XrayUnlistedSource {
  pub(crate) fn new(root: &Path) -> Self {
    Self {
      label: label_from_path(root),
      root: root.to_path_buf(),
      listed: Mutex::default(),
    }
  }

  /// Finds the file of a logical path, and returns a path below the root that opens it.
  fn find(&self, path: &str) -> Option<PathBuf> {
    let mut found: PathBuf = PathBuf::new();

    for component in path.split('\\') {
      found.push(self.find_name(&self.root.join(&found), component)?);
    }

    self.root.join(&found).is_file().then_some(found)
  }

  /// Finds the entry of `directory` that has the logical `name`. The directory is listed only when the disk tells cases
  /// apart or has no such entry, and once.
  fn find_name(&self, directory: &Path, name: &str) -> Option<OsString> {
    if directory.join(name).exists() {
      return Some(OsString::from(name));
    }

    self
      .listed
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .entry(directory.to_path_buf())
      .or_insert_with(|| Self::list_names(directory))
      .get(&name.to_ascii_lowercase())
      .cloned()
  }

  /// Lists the names in `directory` by their lowercase spelling, or none when it does not read.
  fn list_names(directory: &Path) -> HashMap<String, OsString> {
    let mut names: HashMap<String, OsString> = HashMap::new();

    for entry in xrf_fs::read_dir(directory).into_iter().flatten().flatten() {
      let name: OsString = entry.file_name();

      if let Some(folded) = name.to_str().map(str::to_ascii_lowercase) {
        names.entry(folded).or_insert(name);
      }
    }

    names
  }

  /// Returns the file on disk that holds a logical path.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when there is none.
  fn require_file(&self, path: &str) -> XrfResult<PathBuf> {
    self
      .find(path)
      .map(|found| self.root.join(found))
      .ok_or_else(|| XrfError::not_found(format!("no asset '{path}' under root {}", format_path(&self.root))))
  }
}

impl XrayAssetSource for XrayUnlistedSource {
  fn get_label(&self) -> &str {
    &self.label
  }

  fn get_kind(&self) -> XraySourceKind {
    XraySourceKind::Directory
  }

  fn is_writable(&self) -> bool {
    false
  }

  fn get_root_path(&self) -> &Path {
    &self.root
  }

  fn locate(&self, path: &str) -> Option<XrayAssetContainer> {
    self.find(path).map(|relative_path| XrayAssetContainer::Directory {
      relative_path,
      root: self.root.clone(),
    })
  }

  fn read(&self, path: &str) -> XrfResult<Vec<u8>> {
    self.read_head(path, usize::MAX)
  }

  fn read_head(&self, path: &str, count: usize) -> XrfResult<Vec<u8>> {
    let file: PathBuf = self.require_file(path)?;
    let mut bytes: Vec<u8> = Vec::new();

    File::open(&file)
      .and_then(|it| it.take(count as u64).read_to_end(&mut bytes))
      .map_err(|error| {
        XrfError::io(
          format!("failed to read '{}': {error}", format_path(&file)),
          error.kind(),
        )
      })?;

    Ok(bytes)
  }

  fn list_entries<'a>(&'a self, _prefix: Option<&'a str>) -> Box<dyn Iterator<Item = String> + 'a> {
    Box::new(std::iter::empty())
  }

  fn get_size(&self, path: &str) -> Option<u64> {
    let file: PathBuf = self.root.join(self.find(path)?);

    xrf_fs::metadata(file).ok().map(|it| it.len())
  }

  fn get_stamp(&self, path: &str) -> IoResult<Option<XrayFileStamp>> {
    self
      .find(path)
      .map_or(Ok(None), |found| XrayFileStamp::read(&self.root.join(found)))
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_testing::GeneratedTree;

  use crate::source::{XrayAssetSource, XrayUnlistedSource};

  #[test]
  fn finds_files_in_any_case_and_lists_none() {
    let root: PathBuf = GeneratedTree::fill_with(
      "xray_unlisted_source/finds",
      &["Textures/Wpn/Wpn_AK74.dds", "textures.txt"],
      "payload",
    )
    .expect("the tree is written");
    let source: XrayUnlistedSource = XrayUnlistedSource::new(&root);

    assert_eq!(
      source.read("textures\\wpn\\wpn_ak74.dds").expect("the file"),
      b"payload"
    );
    assert_eq!(source.read_head("textures.txt", 3).expect("its start"), b"pay");
    assert_eq!(source.get_size("textures.txt"), Some(7));

    for absent in [
      "textures",
      "textures\\wpn",
      "textures\\wpn\\wpn_val.dds",
      "textures.txt\\a",
    ] {
      assert!(!source.contains(absent), "{absent}");
      assert!(source.read(absent).is_err(), "{absent}");
    }

    assert_eq!(source.count_entries(), 0);

    xrf_fs::write(root.join("Textures/Wpn/wpn_new.dds"), "new").expect("a later file");

    assert!(
      source.contains("textures\\wpn\\wpn_new.dds"),
      "after its directory is listed"
    );
  }
}
