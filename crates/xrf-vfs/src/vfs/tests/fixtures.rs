use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_test_utils::GeneratedResources;

use crate::asset::XrayAssetContainer;
use crate::source::{XrayAssetSource, XraySourceKind};

/// In-memory archive stand-in that avoids large volume fixtures.
#[derive(Debug)]
pub(crate) struct FakeArchiveSource {
  label: String,
  root: PathBuf,
  entries: HashMap<String, Vec<u8>>,
  collisions: Vec<crate::path::XrayPathCollision>,
}

impl FakeArchiveSource {
  pub(crate) fn new(label: &str, entries: &[&str]) -> Self {
    Self {
      // Keys are normalized at construction, as a real archive source derives them: a header keeps a name as authored, so
      // only the canonical form can answer a lookup or a prefix scope.
      entries: entries
        .iter()
        .map(|entry| {
          (
            crate::path::XrayLogicalPath::normalize(entry).expect("test entry is a valid logical path"),
            label.as_bytes().to_vec(),
          )
        })
        .collect(),
      collisions: Vec::new(),
      label: label.to_string(),
      root: PathBuf::from(format!("C:\\install\\db\\{label}")),
    }
  }

  /// Declares a file this source holds but cannot reach.
  ///
  /// A real directory source derives these while indexing; a double is the only way to exercise reporting on a filesystem
  /// that cannot hold two paths differing only by case.
  pub(crate) fn with_collision(mut self, collision: crate::path::XrayPathCollision) -> Self {
    self.collisions.push(collision);

    self
  }
}

impl XrayAssetSource for FakeArchiveSource {
  fn get_label(&self) -> &str {
    &self.label
  }

  fn get_kind(&self) -> XraySourceKind {
    XraySourceKind::Archive
  }

  fn is_writable(&self) -> bool {
    false
  }

  fn get_root_path(&self) -> &Path {
    &self.root
  }

  fn contains(&self, path: &str) -> bool {
    self.entries.contains_key(path)
  }

  fn locate(&self, path: &str) -> Option<XrayAssetContainer> {
    self.entries.contains_key(path).then(|| XrayAssetContainer::Archive {
      path: self.root.clone(),
    })
  }

  fn read(&self, path: &str) -> XrfResult<Vec<u8>> {
    self
      .entries
      .get(path)
      .cloned()
      .ok_or_else(|| XrfError::new_invalid_error(format!("no entry {path}")))
  }

  fn list_entries<'a>(&'a self, prefix: Option<&'a str>) -> Box<dyn Iterator<Item = String> + 'a> {
    Box::new(
      self
        .entries
        .keys()
        .filter(move |entry| prefix.is_none_or(|prefix| crate::path::is_component_prefix(entry, prefix)))
        .cloned(),
    )
  }

  fn get_size(&self, path: &str) -> Option<u64> {
    self.entries.get(path).map(|bytes| bytes.len() as u64)
  }

  fn get_collisions(&self) -> &[crate::path::XrayPathCollision] {
    &self.collisions
  }
}

pub(crate) fn directory(name: &str, files: &[&str]) -> PathBuf {
  let root: PathBuf = GeneratedResources::create_dir(&format!("xray_vfs/{name}")).expect("test tree is creatable");

  for file in files {
    let path: PathBuf = root.join(file);

    fs::create_dir_all(path.parent().expect("file sits in a directory")).expect("test tree is creatable");
    fs::write(&path, name.as_bytes()).expect("test file is writable");
  }

  root
}
