use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use xrf_error::{XrfError, XrfResult};
use xrf_material_xray_import::XrayTextureScope;
use xrf_model_gltf_import::ModelImageReference;
use xrf_renderer_contract::RenderTextureSequence;
use xrf_renderer_xray_import::XrayTextureSequenceImport;
use xrf_vfs::{XrayAssetContainer, XrayAssetType, XrayFileStamp, XrayLogicalPath, XrayRoots, XraySearch, XrayVfsHost};

use crate::texture::located_textures::LocatedTextures;
use crate::texture::model_image_texture::ModelImageTexture;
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
  /// Frame lists of the references asked for as sequences.
  sequences: RwLock<LocatedTextures>,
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
      sequences: RwLock::default(),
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
    let known: Option<bool> = Self::read_locked(&self.located).get(reference).map(is_own);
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
    Self::write_locked(&self.located).extend(known);
  }

  /// Forgets the references with these file names, so the next read resolves them again.
  pub fn forget(&self, names: &[String]) {
    Self::write_locked(&self.located).forget(names);
    Self::write_locked(&self.sequences).forget(names);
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

  /// Reads a texture's DDS file, resolving it on first request as the engine's loader does, or returns `None` when it is
  /// not found. A picture of a glTF model ([`ModelImageReference`]) is made into one.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted, or the file or the picture cannot be read.
  pub fn read(&self, host: &XrayVfsHost, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    let Some(logical_path) = self.locate(host, reference)? else {
      return Ok(None);
    };
    let search: XraySearch = self.search(host)?;

    match ModelImageReference::parse(reference) {
      Some(image) => ModelImageTexture::read(&search, &image),
      None => search.read(&logical_path),
    }
    .map(Some)
  }

  /// Reads the sequence that a texture's frame list, `textures\<reference>.seq`, describes, or returns `None` when
  /// it is missing or its name is invalid.
  ///
  /// Like `CTexture::Load`, it looks in the shared tree only (`$game_textures$`).
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted, the file cannot be read, or its frame rate is invalid.
  pub fn read_sequence(&self, host: &XrayVfsHost, reference: &str) -> XrfResult<Option<RenderTextureSequence>> {
    let Some(logical_path) = self.locate_sequence(host, reference)? else {
      return Ok(None);
    };
    let bytes: Vec<u8> = self.search(host)?.read(&logical_path)?;

    XrayTextureSequenceImport::import(&String::from_utf8_lossy(&bytes)).map(Some)
  }

  /// Returns whether a texture has a frame list, looking it up through `host` only on the first request. When the roots
  /// cannot be mounted, it has none.
  pub fn is_sequence(&self, host: &XrayVfsHost, reference: &str) -> bool {
    self
      .locate_sequence(host, reference)
      .is_ok_and(|logical_path| logical_path.is_some())
  }

  /// Returns the logical path of a reference, or `None` when it is found nowhere.
  fn locate(&self, host: &XrayVfsHost, reference: &str) -> XrfResult<Option<String>> {
    self.locate_in(
      &self.located,
      host,
      reference,
      |search| match ModelImageReference::parse(reference) {
        Some(image) => image.locate(search),
        None => self.scope.locate_texture(search, reference),
      },
    )
  }

  /// Returns the logical path of a reference's frame list, or `None` when it has none.
  fn locate_sequence(&self, host: &XrayVfsHost, reference: &str) -> XrfResult<Option<String>> {
    self.locate_in(&self.sequences, host, reference, |search| {
      search
        .resolve(XrayAssetType::Seq, reference)
        .ok()?
        .get_asset()
        .map(|asset| asset.get_logical_path().as_str().to_owned())
    })
  }

  /// Returns the logical path `cache` holds for a reference, or the one `find` finds, which `cache` keeps unless names
  /// were forgotten meanwhile.
  fn locate_in(
    &self,
    cache: &RwLock<LocatedTextures>,
    host: &XrayVfsHost,
    reference: &str,
    find: impl FnOnce(&XraySearch) -> Option<String>,
  ) -> XrfResult<Option<String>> {
    let epoch: u64 = {
      let located: RwLockReadGuard<'_, LocatedTextures> = Self::read_locked(cache);

      if let Some(known) = located.get(reference) {
        return Ok(known.map(str::to_owned));
      }

      located.get_epoch()
    };
    let found: Option<String> = find(&self.search(host)?);

    Self::write_locked(cache).keep(reference, found.clone(), epoch);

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
  fn read_locked(cache: &RwLock<LocatedTextures>) -> RwLockReadGuard<'_, LocatedTextures> {
    cache.read().unwrap_or_else(PoisonError::into_inner)
  }

  fn write_locked(cache: &RwLock<LocatedTextures>) -> RwLockWriteGuard<'_, LocatedTextures> {
    cache.write().unwrap_or_else(PoisonError::into_inner)
  }
}
