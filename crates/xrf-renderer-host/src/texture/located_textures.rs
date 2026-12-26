use xrf_collections::HashMap;
use xrf_renderer_contract::get_texture_name;

use crate::texture::resolved_texture::ResolvedTexture;

/// Resolved texture reference, with the file name by which it is forgotten and its logical path, if any.
struct LocatedTexture {
  name: String,
  logical_path: Option<String>,
}

/// Resolved texture references of a source, kept until their file names are forgotten.
///
/// Loader threads resolve while the render thread forgets, so a result is kept only when nothing was forgotten since
/// its lookup started.
#[derive(Default)]
pub(crate) struct LocatedTextures {
  located: HashMap<String, LocatedTexture>,
  /// Number of times names were forgotten.
  epoch: u64,
}

impl LocatedTextures {
  /// Returns the logical path that `reference` resolved to, `Some(None)` when it resolved to nothing, or `None` when
  /// unresolved.
  pub(crate) fn get(&self, reference: &str) -> Option<Option<&str>> {
    self
      .located
      .get(reference)
      .map(|located| located.logical_path.as_deref())
  }

  /// Returns the epoch in which a lookup starts, to be passed to `keep` with its result.
  pub(crate) fn get_epoch(&self) -> u64 {
    self.epoch
  }

  /// Adds references resolved elsewhere.
  pub(crate) fn extend(&mut self, known: impl IntoIterator<Item = ResolvedTexture>) {
    for ResolvedTexture {
      reference,
      logical_path,
    } in known
    {
      self.insert(reference, logical_path);
    }
  }

  /// Keeps the result of a lookup started in `epoch`, unless names were forgotten since, as it may have seen the old
  /// files.
  pub(crate) fn keep(&mut self, reference: &str, logical_path: Option<String>, epoch: u64) {
    if self.epoch == epoch {
      self.insert(reference.to_owned(), logical_path);
    }
  }

  /// Forgets the references with these file names, and rejects the results of lookups still running.
  pub(crate) fn forget(&mut self, names: &[String]) {
    self.located.retain(|_, located| !names.contains(&located.name));
    self.epoch += 1;
  }

  fn insert(&mut self, reference: String, logical_path: Option<String>) {
    let name: String = get_texture_name(&reference);

    self.located.insert(reference, LocatedTexture { name, logical_path });
  }
}
