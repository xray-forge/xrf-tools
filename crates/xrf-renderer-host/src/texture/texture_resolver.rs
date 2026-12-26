use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use xrf_error::{XrfError, XrfResult};
use xrf_material::XrayTextureScope;
use xrf_vfs::{XrayAssetContainer, XrayAssetType, XrayFileStamp, XrayLogicalPath, XrayRoots, XraySearch, XrayVfsHost};

use crate::texture::located_textures::LocatedTextures;
use crate::texture::resolved_texture::ResolvedTexture;

/// Resolver of a render source's texture references within its roots and texture scope.
///
/// References are resolved up front or on first request.
pub struct TextureResolver {
  roots: XrayRoots,
  scope: XrayTextureScope,
  /// Key of this source's own files: its roots, then its level.
  scope_key: String,
  /// Key of files read from the shared tree: the roots alone, so every level over them has the same.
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

  /// Returns the key of files read from the shared tree alone, such as sounds.
  pub fn get_shared_key(&self) -> &str {
    &self.shared_key
  }

  /// Returns the key a texture reference resolves within, looking it up through `host` when it is not resolved yet.
  ///
  /// A texture in the shared tree, or found nowhere, has the shared key, so levels over the same roots load it once. A
  /// texture beside the level has this source's own key.
  pub fn get_texture_scope(&self, host: &XrayVfsHost, reference: &str) -> &str {
    let Some(level) = self.scope.get_level() else {
      return &self.scope_key;
    };
    let is_own = |logical_path: Option<&str>| logical_path.is_some_and(|path| Self::is_beside(path, level));
    let known: Option<bool> = self.read_located().get(reference).map(is_own);
    // When the roots cannot be mounted, the texture counts as found nowhere.
    let is_own: bool = known.unwrap_or_else(|| {
      self
        .locate(host, reference)
        .is_ok_and(|logical_path| is_own(logical_path.as_deref()))
    });

    if is_own { &self.scope_key } else { &self.shared_key }
  }

  /// Adds references resolved elsewhere, such as those of a level's lights, grass, particles and spawned models.
  pub fn extend(&self, known: impl IntoIterator<Item = ResolvedTexture>) {
    self.write_located().extend(known);
  }

  /// Forgets the references with these file names, so the next read resolves them again.
  pub fn forget(&self, names: &[String]) {
    self.write_located().forget(names);
  }

  /// Returns a stamp of a texture's loose file, from its size and modification time, or `None` when it is archived or
  /// not found.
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

  /// Reads a texture's bytes, resolving it on first request as the engine's loader does, or returns `None` when it is
  /// not found.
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

  /// Reads a texture's frame list, `textures\<reference>.seq`, or returns `None` when it is missing or its name is
  /// invalid.
  ///
  /// Like `CTexture::Load`, it looks in the shared tree only (`$game_textures$`).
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

  /// Returns the logical path of a reference, or `None` when it is found nowhere.
  ///
  /// A new result is kept unless names were forgotten during the lookup.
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

  /// Returns a search over the roots, with mount failures as asset errors.
  fn search(&self, host: &XrayVfsHost) -> XrfResult<XraySearch> {
    host
      .search(&self.roots)
      .map_err(|error| XrfError::invalid(error.to_string()))
  }

  /// Formats the roots as a key: the subject asset, then each root's path and mount mode in order.
  ///
  /// It ends in a space, after which a level's own key appends its directory.
  fn format_shared_key(roots: &XrayRoots) -> String {
    let mut key: String = format!("{:?}", roots.asset);

    for root in &roots.roots {
      key.push_str(&format!(" {:?} {:?}", root.path, root.mode));
    }

    key.push(' ');

    key
  }

  /// Returns whether a logical path lies in the level's own directory rather than the shared tree.
  fn is_beside(logical_path: &str, level: &XrayLogicalPath) -> bool {
    logical_path
      .strip_prefix(level.as_str())
      .is_some_and(|rest| rest.starts_with('\\'))
  }

  // Entries change only as a whole, so the map is still valid after a panic poisoned the lock.
  fn read_located(&self) -> RwLockReadGuard<'_, LocatedTextures> {
    self.located.read().unwrap_or_else(PoisonError::into_inner)
  }

  fn write_located(&self) -> RwLockWriteGuard<'_, LocatedTextures> {
    self.located.write().unwrap_or_else(PoisonError::into_inner)
  }
}
