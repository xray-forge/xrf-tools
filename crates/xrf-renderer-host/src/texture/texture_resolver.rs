use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use xrf_error::{XrfError, XrfResult};
use xrf_material::XrayTextureScope;
use xrf_vfs::{XrayAssetContainer, XrayAssetType, XrayFileStamp, XrayLogicalPath, XrayRoots, XraySearch, XrayVfsHost};

use crate::texture::located_textures::LocatedTextures;
use crate::texture::resolved_texture::ResolvedTexture;

/// Resolver of a render source's texture references over its roots and texture scope. Files are resolved up front or on
/// first request.
pub struct TextureResolver {
  roots: XrayRoots,
  scope: XrayTextureScope,
  /// Key separating what this source reads from what other roots or levels read: its roots, then its level.
  scope_key: String,
  /// Key of what this source reads from the shared tree: its roots alone, which every level over them reads alike.
  shared_key: String,
  located: RwLock<LocatedTextures>,
}

impl TextureResolver {
  /// Creates a resolver over `roots` and `scope`, with `known` references already resolved.
  pub fn new(roots: XrayRoots, scope: XrayTextureScope, known: impl IntoIterator<Item = ResolvedTexture>) -> Self {
    let mut located: LocatedTextures = LocatedTextures::default();

    located.extend(known);

    let shared_key: String = Self::format_shared_key(&roots);

    Self {
      scope_key: format!("{shared_key}{}", scope.get_level().map_or("", |level| level.as_str())),
      shared_key,
      roots,
      scope,
      located: RwLock::new(located),
    }
  }

  /// Returns the key of what this source reads from the shared tree alone, as its sounds: its roots.
  pub fn get_shared_key(&self) -> &str {
    &self.shared_key
  }

  /// Returns the key a texture reference resolves within, finding it through `host` where it is not yet: the shared
  /// tree's where it lies there or nowhere, so the levels over these roots load it once, and this source's own beside
  /// the level.
  pub fn get_texture_scope(&self, host: &XrayVfsHost, reference: &str) -> &str {
    let Some(level) = self.scope.get_level() else {
      return &self.scope_key;
    };
    let is_own = |logical_path: Option<&str>| logical_path.is_some_and(|path| Self::is_beside(path, level));
    let known: Option<bool> = self.read_located().get(reference).map(is_own);
    // Roots that cannot be mounted hold it nowhere.
    let is_own: bool = known.unwrap_or_else(|| {
      self
        .locate(host, reference)
        .is_ok_and(|logical_path| is_own(logical_path.as_deref()))
    });

    if is_own { &self.scope_key } else { &self.shared_key }
  }

  /// Adds references resolved elsewhere, such as a level's lights, details, particles and spawned models.
  pub fn extend(&self, known: impl IntoIterator<Item = ResolvedTexture>) {
    self.write_located().extend(known);
  }

  /// Forgets how these file names resolved, so the next read resolves them again.
  pub fn forget(&self, names: &[String]) {
    self.write_located().forget(names);
  }

  /// Returns a stamp of the loose file a texture is read from, from its size and modification time; `None` when archived
  /// or nowhere.
  pub fn get_stamp(&self, host: &XrayVfsHost, reference: &str) -> Option<u64> {
    let logical_path: String = self.locate(host, reference).ok()??;
    let stamp: Option<XrayFileStamp> = match host
      .search(&self.roots)
      .ok()?
      .find(&logical_path)
      .ok()??
      .get_container()
    {
      XrayAssetContainer::Directory { root, relative_path } => xrf_fs::metadata(root.join(relative_path))
        .ok()
        .map(|metadata| XrayFileStamp::of(&metadata)),
      XrayAssetContainer::Archive { .. } => None,
    };

    stamp.map(|stamp| stamp.get_fingerprint())
  }

  /// Reads a texture's bytes, resolving it as the engine loader does on first request; `None` when it resolves to
  /// nothing.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted or the file cannot be read.
  pub fn read(&self, host: &XrayVfsHost, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    match self.locate(host, reference)? {
      Some(logical_path) => self.search(host)?.read(&logical_path).map(Some),
      None => Ok(None),
    }
  }

  /// Reads a texture's frame list, `textures\<reference>.seq`, from the shared tree only (`$game_textures$`), as
  /// `CTexture::Load` does; `None` when missing or unnameable.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted or the file cannot be read.
  pub fn read_sequence(&self, host: &XrayVfsHost, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    let search: XraySearch = self.search(host)?;
    let logical_path: Option<String> = search
      .resolve(XrayAssetType::Seq, reference)
      .ok()
      .and_then(|resolution| {
        resolution
          .get_asset()
          .map(|asset| asset.get_logical_path().as_str().to_owned())
      });

    logical_path.map(|path| search.read(&path)).transpose()
  }

  /// Returns the logical path a reference resolves to, `None` for nowhere: as found before, else looked for as the engine
  /// loader does and kept, unless it was forgotten meanwhile.
  fn locate(&self, host: &XrayVfsHost, reference: &str) -> XrfResult<Option<String>> {
    let epoch: u64 = {
      let located: RwLockReadGuard<'_, LocatedTextures> = self.read_located();

      if let Some(known) = located.get(reference) {
        return Ok(known.map(str::to_owned));
      }

      located.get_epoch()
    };
    let found: Option<String> = self.scope.locate_texture(&self.search(host)?, reference);

    self.write_located().keep(reference, found.clone(), epoch);

    Ok(found)
  }

  /// Returns a search over the roots, with failures as asset errors.
  fn search(&self, host: &XrayVfsHost) -> XrfResult<XraySearch> {
    host
      .search(&self.roots)
      .map_err(|error| XrfError::invalid(error.to_string()))
  }

  /// Formats roots as a key: subject asset, then each root's path and mount mode in order, ending in a space a level's
  /// directory follows in its own key.
  fn format_shared_key(roots: &XrayRoots) -> String {
    let mut key: String = format!("{:?}", roots.asset);

    for root in &roots.roots {
      key.push_str(&format!(" {:?} {:?}", root.path, root.mode));
    }

    key.push(' ');

    key
  }

  /// Whether a logical path lies in the level's own directory rather than the shared tree.
  fn is_beside(logical_path: &str, level: &XrayLogicalPath) -> bool {
    logical_path
      .strip_prefix(level.as_str())
      .is_some_and(|rest| rest.starts_with('\\'))
  }

  // What is located changes only whole entry by whole entry, so what a panic left behind is still whole.
  fn read_located(&self) -> RwLockReadGuard<'_, LocatedTextures> {
    self.located.read().unwrap_or_else(PoisonError::into_inner)
  }

  fn write_located(&self) -> RwLockWriteGuard<'_, LocatedTextures> {
    self.located.write().unwrap_or_else(PoisonError::into_inner)
  }
}
