use xrf_collections::HashMap;
use xrf_renderer_contract::get_texture_name;

use crate::texture::resolved_texture::ResolvedTexture;

/// Resolved texture reference: the file name the renderer reloads it by and its logical path, if any.
struct LocatedTexture {
  name: String,
  logical_path: Option<String>,
}

/// What a source's references resolved to, until their file names are forgotten. Loader threads resolve while the
/// render thread forgets, so an answer is kept only where nothing was forgotten since it was looked for.
#[derive(Default)]
pub(crate) struct LocatedTextures {
  located: HashMap<String, LocatedTexture>,
  /// How many times names were forgotten.
  epoch: u64,
}

impl LocatedTextures {
  /// What `reference` resolved to, its logical path or nothing; `None` when it is not resolved yet.
  pub(crate) fn get(&self, reference: &str) -> Option<Option<&str>> {
    self
      .located
      .get(reference)
      .map(|located| located.logical_path.as_deref())
  }

  /// The epoch a lookup starts in, which `keep` takes its answer with.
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

  /// Keeps what `reference` resolved to in a lookup started in `epoch`, unless names were forgotten since: the files it
  /// looked through may be the ones before the change.
  pub(crate) fn keep(&mut self, reference: &str, logical_path: Option<String>, epoch: u64) {
    if self.epoch == epoch {
      self.insert(reference.to_owned(), logical_path);
    }
  }

  /// Forgets how these file names resolved, and refuses the answers still being looked for.
  pub(crate) fn forget(&mut self, names: &[String]) {
    self.located.retain(|_, located| !names.contains(&located.name));
    self.epoch += 1;
  }

  fn insert(&mut self, reference: String, logical_path: Option<String>) {
    let name: String = get_texture_name(&reference);

    self.located.insert(reference, LocatedTexture { name, logical_path });
  }
}
