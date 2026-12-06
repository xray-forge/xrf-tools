use std::collections::HashMap;
use std::fs;
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use xrf_error::{XrfError, XrfResult};
use xrf_material::XrayTextureScope;
use xrf_renderer::get_texture_name;
use xrf_vfs::{XrayAssetContainer, XrayAssetType, XrayFileStamp, XrayRoots, XraySearch, XrayVfsHost};

use crate::texture::resolved_texture::ResolvedTexture;

/// Resolved texture reference: the file name the renderer reloads it by and its logical path, if any.
struct LocatedTexture {
  name: String,
  logical_path: Option<String>,
}

impl LocatedTexture {
  fn new(reference: &str, logical_path: Option<String>) -> Self {
    Self {
      name: get_texture_name(reference),
      logical_path,
    }
  }
}

/// Resolver of a render source's texture references over its roots and texture scope. Files are resolved up front or on
/// first request.
pub struct TextureResolver {
  roots: XrayRoots,
  scope: XrayTextureScope,
  /// Key separating this source's textures from others in the renderer cache.
  scope_key: String,
  located: RwLock<HashMap<String, LocatedTexture>>,
}

impl TextureResolver {
  /// Creates a resolver over `roots` and `scope`, with `known` references already resolved.
  pub fn new(roots: XrayRoots, scope: XrayTextureScope, known: impl IntoIterator<Item = ResolvedTexture>) -> Self {
    Self {
      scope_key: Self::format_scope_key(&roots, &scope),
      roots,
      scope,
      located: RwLock::new(Self::locate_known(known).collect()),
    }
  }

  /// Returns the key separating this source's textures in the renderer cache.
  pub fn get_scope_key(&self) -> &str {
    &self.scope_key
  }

  /// Adds references resolved elsewhere, such as a level's lights, details, particles and spawned models.
  pub fn extend(&self, known: impl IntoIterator<Item = ResolvedTexture>) {
    self.write_located().extend(Self::locate_known(known));
  }

  /// Forgets how these file names resolved, so the next read resolves them again.
  pub fn forget(&self, names: &[String]) {
    self.write_located().retain(|_, located| !names.contains(&located.name));
  }

  /// Returns a stamp of the loose file a texture was read from, from its size and modification time; `None` when
  /// unread, archived or gone.
  pub fn get_stamp(&self, host: &XrayVfsHost, reference: &str) -> Option<u64> {
    let logical_path: String = self
      .read_located()
      .get(reference)
      .and_then(|located| located.logical_path.clone())?;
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
    let known: Option<Option<String>> = self
      .read_located()
      .get(reference)
      .map(|located| located.logical_path.clone());

    if known == Some(None) {
      return Ok(None);
    }

    let search: XraySearch = self.search(host)?;
    let logical_path: Option<String> = match known {
      Some(located) => located,
      None => {
        let located: Option<String> = self.scope.locate_texture(&search, reference);

        self
          .write_located()
          .insert(reference.to_owned(), LocatedTexture::new(reference, located.clone()));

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
      .map_err(|error| XrfError::new_invalid_error(error.to_string()))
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

  fn locate_known(known: impl IntoIterator<Item = ResolvedTexture>) -> impl Iterator<Item = (String, LocatedTexture)> {
    known.into_iter().map(
      |ResolvedTexture {
         reference,
         logical_path,
       }| {
        let located: LocatedTexture = LocatedTexture::new(&reference, logical_path);

        (reference, located)
      },
    )
  }

  // The map changes only whole entry by whole entry, so one a panic left behind is still whole.
  fn read_located(&self) -> RwLockReadGuard<'_, HashMap<String, LocatedTexture>> {
    self.located.read().unwrap_or_else(PoisonError::into_inner)
  }

  fn write_located(&self) -> RwLockWriteGuard<'_, HashMap<String, LocatedTexture>> {
    self.located.write().unwrap_or_else(PoisonError::into_inner)
  }
}
