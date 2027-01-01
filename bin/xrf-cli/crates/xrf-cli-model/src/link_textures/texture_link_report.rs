use serde::Serialize;
use xrf_collections::BTreeMap;

use crate::link_textures::file_link::FileLink;

/// Result of a run over the files of a tree.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureLinkReport {
  pub(crate) checked: usize,
  /// Files that changed, or would in a dry run, each with the bytes it lost.
  pub(crate) changed: BTreeMap<String, u64>,
  /// Pictures replaced by references.
  pub(crate) linked: usize,
  /// References to textures of another root than the models' own.
  pub(crate) elsewhere: usize,
  /// Files beside each model with a picture that it does not name any more.
  pub(crate) unused: BTreeMap<String, Vec<String>>,
  /// Pictures left in each file, with the reasons.
  pub(crate) kept: BTreeMap<String, Vec<String>>,
  /// Files that were not read or written, with the reason.
  pub(crate) failed: BTreeMap<String, String>,
  pub(crate) is_dry_run: bool,
}

impl TextureLinkReport {
  /// Adds what was done to the file at `place`.
  pub(crate) fn add(&mut self, place: &str, link: FileLink) {
    self.linked += link.linked;
    self.elsewhere += link.elsewhere;

    if let Some(saved) = link.saved {
      self.changed.insert(String::from(place), saved);
    }

    if !link.unused.is_empty() {
      self.unused.insert(String::from(place), link.unused);
    }

    if !link.kept.is_empty() {
      self.kept.insert(String::from(place), link.kept);
    }
  }
}
