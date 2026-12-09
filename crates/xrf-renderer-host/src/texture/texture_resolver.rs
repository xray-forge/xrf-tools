use std::fs;
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use xrf_error::{XrfError, XrfResult};
use xrf_material::XrayTextureScope;
use xrf_vfs::{XrayAssetContainer, XrayAssetType, XrayFileStamp, XrayRoots, XraySearch, XrayVfsHost};

use crate::texture::located_textures::LocatedTextures;
use crate::texture::resolved_texture::ResolvedTexture;

/// Resolver of a render source's texture references over its roots and texture scope. Files are resolved up front or on
/// first request.
pub struct TextureResolver {
  roots: XrayRoots,
  scope: XrayTextureScope,
  /// Key separating this source's textures from others in the renderer cache.
  scope_key: String,
  located: RwLock<LocatedTextures>,
}

impl TextureResolver {
  /// Creates a resolver over `roots` and `scope`, with `known` references already resolved.
  pub fn new(roots: XrayRoots, scope: XrayTextureScope, known: impl IntoIterator<Item = ResolvedTexture>) -> Self {
    let mut located: LocatedTextures = LocatedTextures::default();

    located.extend(known);

    Self {
      scope_key: Self::format_scope_key(&roots, &scope),
      roots,
      scope,
      located: RwLock::new(located),
    }
  }

  /// Returns the key separating this source's textures in the renderer cache.
  pub fn get_scope_key(&self) -> &str {
    &self.scope_key
  }

  /// Adds references resolved elsewhere, such as a level's lights, details, particles and spawned models.
  pub fn extend(&self, known: impl IntoIterator<Item = ResolvedTexture>) {
    self.write_located().extend(known);
  }

  /// Forgets how these file names resolved, so the next read resolves them again.
  pub fn forget(&self, names: &[String]) {
    self.write_located().forget(names);
  }

  /// Returns a stamp of the loose file a texture was read from, from its size and modification time; `None` when
  /// unread, archived or gone.
  pub fn get_stamp(&self, host: &XrayVfsHost, reference: &str) -> Option<u64> {
    let logical_path: String = self.read_located().get(reference)??.to_owned();
    let stamp: Option<XrayFileStamp> = match host
      .search(&self.roots)
      .ok()?
      .find(&logical_path)
      .ok()??
      .get_container()
    {
      XrayAssetContainer::Directory { root, relative_path } => fs::metadata(root.join(relative_path))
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
    let (known, epoch): (Option<Option<String>>, u64) = {
      let located: RwLockReadGuard<'_, LocatedTextures> = self.read_located();

      (
        located.get(reference).map(|path| path.map(str::to_owned)),
        located.get_epoch(),
      )
    };

    if known == Some(None) {
      return Ok(None);
    }

    let search: XraySearch = self.search(host)?;
    let logical_path: Option<String> = match known {
      Some(located) => located,
      None => {
        let located: Option<String> = self.scope.locate_texture(&search, reference);

        self.write_located().keep(reference, located.clone(), epoch);

        located
      }
    };

    match logical_path {
      Some(logical_path) => search.read(&logical_path).map(Some),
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

  /// Returns a search over the roots, with failures as asset errors.
  fn search(&self, host: &XrayVfsHost) -> XrfResult<XraySearch> {
    host
      .search(&self.roots)
      .map_err(|error| XrfError::invalid(error.to_string()))
  }

  /// Formats roots and scope as one key: subject asset, each root's path and mount mode in order, then the level
  /// directory.
  fn format_scope_key(roots: &XrayRoots, scope: &XrayTextureScope) -> String {
    let mut key: String = format!("{:?}", roots.asset);

    for root in &roots.roots {
      key.push_str(&format!(" {:?} {:?}", root.path, root.mode));
    }

    key.push(' ');
    key.push_str(scope.get_level().map_or("", |level| level.as_str()));

    key
  }

  // What is located changes only whole entry by whole entry, so what a panic left behind is still whole.
  fn read_located(&self) -> RwLockReadGuard<'_, LocatedTextures> {
    self.located.read().unwrap_or_else(PoisonError::into_inner)
  }

  fn write_located(&self) -> RwLockWriteGuard<'_, LocatedTextures> {
    self.located.write().unwrap_or_else(PoisonError::into_inner)
  }
}
