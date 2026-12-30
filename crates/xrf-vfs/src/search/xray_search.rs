use std::path::Path;
use std::sync::Arc;

use xrf_archive::ArchiveDescriptor;
use xrf_collections::{HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};

use crate::asset::{XrayAsset, XrayAssetRules, XrayAssetType};
use crate::input::{XrayInput, XrayInputAnswer, XrayInputKind, XrayInputRecord};
use crate::mount::{XrayMountId, XraySkippedMount};
use crate::path::{XrayLogicalPath, XrayPathCollision};
use crate::search::{
  XrayDirectoryListing, XrayLookupScope, XrayMountedEntry, XrayResolution, XraySearchKey, XraySearchPath,
  XraySearchRecording, XraySearchedSource, XrayShadowedCopy, XrayShadowingEntry,
};
use crate::source::XrayOutsideEntries;
use crate::vfs::XrayVfs;

/// Ordered search across scopes of one VFS snapshot, where the first hit wins. It is the only way to read a snapshot.
#[derive(Clone, Debug)]
pub struct XraySearch {
  vfs: Arc<XrayVfs>,
  search_paths: Arc<[XraySearchPath]>,
  /// Record of the inputs lookups and reads resolve; `None` when the search records nothing.
  recording: Option<XraySearchRecording>,
}

impl XraySearch {
  /// Creates a search over `vfs` without search paths.
  pub fn new(vfs: impl Into<Arc<XrayVfs>>) -> Self {
    Self {
      vfs: vfs.into(),
      search_paths: Arc::from([]),
      recording: None,
    }
  }

  /// Adds a search path behind the existing ones.
  pub fn with_search_path(self, label: impl Into<String>, scope: XrayLookupScope) -> Self {
    self.with_search_paths([XraySearchPath::new(label, scope)])
  }

  /// Adds planned search paths behind the existing ones, in their order.
  pub fn with_search_paths(mut self, search_paths: impl IntoIterator<Item = XraySearchPath>) -> Self {
    let mut extended: Vec<XraySearchPath> = self.search_paths.to_vec();

    extended.extend(search_paths);
    self.search_paths = Arc::from(extended);
    self.refresh_key();

    self
  }

  /// Restricts every search path to the logical subtree `prefix`, replacing any prefix it has.
  ///
  /// # Errors
  ///
  /// Returns an error when `prefix` is not a valid X-Ray logical path.
  pub fn with_prefix(mut self, prefix: &str) -> XrfResult<Self> {
    self.search_paths = self
      .search_paths
      .iter()
      .cloned()
      .map(|search_path| search_path.with_prefix(prefix))
      .collect::<XrfResult<Arc<[XraySearchPath]>>>()?;
    self.refresh_key();

    Ok(self)
  }

  /// Restricts the search as [`Self::with_prefix`] does, or leaves it unchanged when `prefix` is `None` or empty.
  ///
  /// # Errors
  ///
  /// Returns an error when a non-empty `prefix` is not a valid X-Ray logical path.
  pub fn with_optional_prefix(self, prefix: Option<&str>) -> XrfResult<Self> {
    match prefix.filter(|prefix| !prefix.is_empty()) {
      Some(prefix) => self.with_prefix(prefix),
      None => Ok(self),
    }
  }

  /// Records every input that lookups and reads of this search resolve into `record`, with its answer. Cache hits,
  /// lookups that find nothing and listings count too. It replaces an earlier record.
  pub fn with_recording(mut self, record: &XrayInputRecord) -> Self {
    self.recording = Some(XraySearchRecording {
      record: record.clone(),
      key: XraySearchKey::of(&self.search_paths),
    });

    self
  }

  /// Returns the snapshot this search reads.
  pub fn get_vfs(&self) -> &Arc<XrayVfs> {
    &self.vfs
  }

  /// Returns the search paths in search order.
  pub fn get_search_paths(&self) -> &[XraySearchPath] {
    &self.search_paths
  }

  /// Returns the record this search adds to, or `None` when it records nothing.
  pub fn get_record(&self) -> Option<&XrayInputRecord> {
    self.recording.as_ref().map(|recording| &recording.record)
  }

  /// Adds `inputs` to this search's record, for a value built from them elsewhere. Does nothing when the search records
  /// nothing.
  pub fn record_inputs(&self, inputs: &XrayInputRecord) {
    if let Some(recording) = &self.recording {
      recording.record.extend_from(inputs);
    }
  }

  /// Returns whether no search path selects a mounted source.
  pub fn is_empty(&self) -> bool {
    !self.search_paths.iter().any(|search_path| self.has_mounts(search_path))
  }

  /// Lists every source this search reaches, once each in search order.
  pub fn list_sources(&self) -> Vec<XraySearchedSource<'_>> {
    let mut seen: HashSet<XrayMountId> = HashSet::new();
    let mut sources: Vec<XraySearchedSource<'_>> = Vec::new();

    for search_path in self.search_paths.iter() {
      for mount in self.vfs.mounts_in(search_path.get_scope()) {
        if seen.insert(mount.get_id()) {
          sources.push(XraySearchedSource {
            mount,
            search_path: search_path.get_label(),
          });
        }
      }
    }

    sources
  }

  /// Lists the sources that the search paths planned but could not open, in search path order.
  pub fn list_skipped_sources(&self) -> Vec<&XraySkippedMount> {
    self.search_paths.iter().flat_map(XraySearchPath::get_skipped).collect()
  }

  /// Lists the root path of every source this search reaches, once each in search order.
  pub fn list_roots(&self) -> Vec<String> {
    let mut roots: Vec<String> = Vec::new();

    for source in self.list_sources() {
      let root: String = source.mount.get_source().get_root_path().display().to_string();

      if !roots.contains(&root) {
        roots.push(root);
      }
    }

    roots
  }

  /// Lists every container this search can answer from, named as a located asset names its own, in search order.
  pub fn list_containers(&self) -> Vec<String> {
    let mut containers: Vec<String> = Vec::new();

    for source in self.list_sources() {
      let volumes: &[ArchiveDescriptor] = source.mount.get_source().list_volumes();

      if volumes.is_empty() {
        containers.push(source.mount.get_source().get_root_path().display().to_string());
      } else {
        containers.extend(volumes.iter().rev().map(|volume| volume.path.display().to_string()));
      }
    }

    containers.dedup();

    containers
  }

  /// Returns whether `file`, existing or not, is below the root of a writable loose source this search reaches, so
  /// [`XrayTransaction::with_file_write`](crate::XrayTransaction::with_file_write) can write it.
  pub fn holds_file(&self, file: &Path) -> bool {
    let scopes: Vec<XrayLookupScope> = self
      .search_paths
      .iter()
      .map(|search_path| search_path.get_scope().clone())
      .collect();

    !self.vfs.list_writable_holding(&scopes, file).is_empty()
  }

  /// Lists files that no lookup reaches, because another file of the same source has their identity.
  pub fn list_collisions(&self) -> Vec<XrayPathCollision> {
    self
      .list_sources()
      .into_iter()
      .flat_map(|source| source.mount.get_source().get_collisions().iter().cloned())
      .collect()
  }

  /// Returns per volume the files registered outside the gamedata directory, which no lookup reaches.
  pub fn list_outside_entries(&self) -> Vec<XrayOutsideEntries> {
    self
      .list_sources()
      .into_iter()
      .flat_map(|source| source.mount.get_source().list_outside().iter().cloned())
      .collect()
  }

  /// Finds an exact logical path in the first search path holding it, or returns `None`.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is not a valid X-Ray logical path.
  pub fn find(&self, logical_path: &str) -> XrfResult<Option<XrayAsset>> {
    Ok(self.find_path(logical_path)?.map(|(_, asset)| asset))
  }

  /// Returns whether a source this search reaches leaves out the path because of an ignored prefix, so that a file there
  /// would exist without being found.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is not a valid X-Ray logical path.
  pub fn is_ignored(&self, logical_path: &str) -> XrfResult<bool> {
    let logical_path: XrayLogicalPath = XrayLogicalPath::new(logical_path)?;

    Ok(self.list_sources().iter().any(|source| {
      source
        .mount
        .to_source_path(logical_path.as_str())
        .is_some_and(|path| source.mount.get_source().find_ignored_prefix(path).is_some())
    }))
  }

  /// Finds a reference of one kind below `directory` instead of below its kind's home, as the engine's `$level$` finds
  /// a level's own textures, descriptors and models.
  ///
  /// # Errors
  ///
  /// Returns an error when the kind has no canonical home, or the reference makes no valid path below the directory.
  pub fn find_beside(
    &self,
    directory: &XrayLogicalPath,
    asset_type: XrayAssetType,
    reference: &str,
  ) -> XrfResult<Option<XrayAsset>> {
    self.find(Self::join_beside(directory, asset_type, reference)?.as_str())
  }

  /// Joins a directory with the path a reference names below its kind's home.
  fn join_beside(
    directory: &XrayLogicalPath,
    asset_type: XrayAssetType,
    reference: &str,
  ) -> XrfResult<XrayLogicalPath> {
    directory.join(&XrayVfs::get_rules_of(asset_type)?.to_logical_path(reference))
  }

  /// Finds an exact logical path as [`Self::find`] does, and reports the search path that answered or the roots
  /// searched.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is not a valid X-Ray logical path.
  pub fn locate(&self, logical_path: &str) -> XrfResult<XrayResolution> {
    // An empty search records nothing, because no change can alter its answer.
    if self.is_empty() {
      return Ok(XrayResolution::NoScope);
    }

    Ok(match self.find_path(logical_path)? {
      Some((search_path, asset)) => XrayResolution::Resolved {
        search_path: search_path.to_string(),
        assets: vec![asset],
      },
      None => XrayResolution::Missing {
        roots: self.list_roots(),
      },
    })
  }

  /// Finds a reference as [`Self::find_beside`] does, and reports it as [`Self::locate`] does.
  ///
  /// # Errors
  ///
  /// Returns an error when the kind has no canonical home, or the reference makes no valid path below the directory.
  pub fn locate_beside(
    &self,
    directory: &XrayLogicalPath,
    asset_type: XrayAssetType,
    reference: &str,
  ) -> XrfResult<XrayResolution> {
    self.locate(Self::join_beside(directory, asset_type, reference)?.as_str())
  }

  /// Resolves an engine reference of one kind in the first search path that holds it.
  ///
  /// The reference may be a mask such as `wpn\wpn_ak74_*.omf`, which resolves to several assets.
  ///
  /// # Errors
  ///
  /// Returns an error when the kind has no canonical home, or the reference cannot be normalized as an X-Ray path.
  pub fn resolve(&self, asset_type: XrayAssetType, reference: &str) -> XrfResult<XrayResolution> {
    if self.is_empty() {
      return Ok(XrayResolution::NoScope);
    }

    Ok(match self.locate_reference(asset_type, reference)? {
      Some((search_path, assets)) => XrayResolution::Resolved {
        search_path: search_path.to_string(),
        assets,
      },
      None => XrayResolution::Missing {
        roots: self.list_roots(),
      },
    })
  }

  /// Resolves a reference, or another reference of the same kind when it is absent.
  ///
  /// # Errors
  ///
  /// Returns an error when the kind has no canonical home, or either reference cannot be normalized as an X-Ray path.
  pub fn resolve_with_fallback(
    &self,
    asset_type: XrayAssetType,
    reference: &str,
    fallback: &str,
  ) -> XrfResult<XrayResolution> {
    if self.is_empty() {
      return Ok(XrayResolution::NoScope);
    }

    if let Some((search_path, assets)) = self.locate_reference(asset_type, reference)? {
      return Ok(XrayResolution::Resolved {
        search_path: search_path.to_string(),
        assets,
      });
    }

    match self.locate_reference(asset_type, fallback)? {
      Some((search_path, assets)) => Ok(XrayResolution::Substituted {
        search_path: search_path.to_string(),
        fallback: fallback.to_string(),
        assets,
      }),
      None => Ok(XrayResolution::Missing {
        roots: self.list_roots(),
      }),
    }
  }

  /// Reads the winning copy of an exact logical path.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when no search path holds the path, or an error when it is invalid or cannot be read.
  pub fn read(&self, logical_path: &str) -> XrfResult<Vec<u8>> {
    self.read_asset(&self.require(logical_path)?)
  }

  /// Finds an exact logical path that must exist.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when no search path holds the path, or an error when it is invalid.
  fn require(&self, logical_path: &str) -> XrfResult<XrayAsset> {
    self
      .find(logical_path)?
      .ok_or_else(|| XrfError::not_found(format!("no asset '{logical_path}' in the searched sources")))
  }

  /// Reads the exact copy that `asset` names, recorded as a read of its logical path.
  ///
  /// # Errors
  ///
  /// Returns an error when the asset's source cannot produce its bytes.
  pub fn read_asset(&self, asset: &XrayAsset) -> XrfResult<Vec<u8>> {
    self.record(|| Some(XrayInputKind::File(asset.get_logical_path().clone())));

    self.vfs.read_asset_bytes(asset)
  }

  /// Reads an asset as [`Self::read_asset`] does, decoding a large compressed one on every worker of the current Rayon
  /// pool. Use it for large files read whole, such as a level's geometry.
  ///
  /// The caller must hold no lock that another job of the pool may wait for, including a `OnceLock` being filled. This
  /// thread runs other jobs while it waits, and one waiting for that lock would never return. The parse of
  /// [`Self::read_parsed`] runs under such a lock.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read_asset`] does.
  pub fn read_asset_parallel(&self, asset: &XrayAsset) -> XrfResult<Vec<u8>> {
    self.record(|| Some(XrayInputKind::File(asset.get_logical_path().clone())));

    self.vfs.read_asset_bytes_parallel(asset)
  }

  /// Reads an asset as [`Self::read_asset`] does, checking an archived one against its recorded checksum.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read_asset`] does, and an invalid error when the checksum disagrees.
  pub fn read_verified_asset(&self, asset: &XrayAsset) -> XrfResult<Vec<u8>> {
    self.record(|| Some(XrayInputKind::File(asset.get_logical_path().clone())));

    self.vfs.read_verified_asset(asset)
  }

  /// Reads the first `count` bytes of the winning copy, or all of a shorter one, recorded as [`Self::read`] records it.
  /// Only an entry compressed as one block is decoded whole.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read`] does.
  pub fn read_head(&self, logical_path: &str, count: usize) -> XrfResult<Vec<u8>> {
    let asset: XrayAsset = self.require(logical_path)?;

    self.record(|| Some(XrayInputKind::File(asset.get_logical_path().clone())));

    self.vfs.read_asset_head(&asset, count)
  }

  /// Reads and parses the copy that `asset` names, serving a retained value when there is one. Recorded as
  /// [`Self::read_asset`] records it.
  ///
  /// # Errors
  ///
  /// Returns the error of reading or parsing the asset.
  pub fn read_parsed<T, F>(&self, asset: &XrayAsset, parse: F) -> XrfResult<Arc<T>>
  where
    T: Send + Sync + 'static,
    F: FnOnce(Vec<u8>) -> XrfResult<T>,
  {
    self.record(|| Some(XrayInputKind::File(asset.get_logical_path().clone())));

    match asset.get_asset_type() {
      Some(kind) => self.vfs.read_parsed_asset(asset, kind, parse),
      // Retention policies are per kind, so an asset of no known kind is parsed without being retained.
      None => Ok(Arc::new(parse(self.vfs.read_asset_bytes(asset)?)?)),
    }
  }

  /// Returns the size in bytes of the winning copy without reading it, or `None` when no search path holds the path or
  /// its source cannot tell.
  pub fn read_size(&self, logical_path: &str) -> Option<u64> {
    self.record_file(logical_path);

    let scope: &XrayLookupScope = self.find_scope_of(logical_path)?;

    self.vfs.read_size_in(scope, logical_path)
  }

  /// Returns the CRC32 recorded for the winning copy, or `None` when no search path holds the path or its source
  /// records none, as for a loose file.
  pub fn read_recorded_crc(&self, logical_path: &str) -> Option<u32> {
    self.record_file(logical_path);

    let scope: &XrayLookupScope = self.find_scope_of(logical_path)?;

    self.vfs.read_recorded_crc_in(scope, logical_path)
  }

  /// Returns the source holding the winning copy and its revision there, without reading it, or `None` for an invalid
  /// path. Different answers mean the file changed, so data read from it can be cached by this answer across snapshots.
  pub fn answer_file(&self, logical_path: &str) -> Option<XrayInputAnswer> {
    self.record_file(logical_path);

    let path: XrayLogicalPath = XrayLogicalPath::new(logical_path).ok()?;

    Some(self.vfs.answer_input(&XrayInput::new(
      XraySearchKey::of(&self.search_paths),
      XrayInputKind::File(path),
    )))
  }

  /// Lists the content directly inside one directory, merged across the search paths.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory is not a valid X-Ray logical path.
  pub fn list_children(&self, directory: &str) -> XrfResult<XrayDirectoryListing> {
    self.record(|| match directory {
      "" => Some(XrayInputKind::Listing(None)),
      directory => XrayLogicalPath::new(directory)
        .ok()
        .map(|directory| XrayInputKind::Listing(Some(directory))),
    });

    let mut listing: XrayDirectoryListing = XrayDirectoryListing::default();
    let mut seen_directories: HashSet<String> = HashSet::new();
    let mut seen_files: HashSet<String> = HashSet::new();

    for search_path in self.search_paths.iter() {
      if !self.has_mounts(search_path) {
        continue;
      }

      let step_listing: XrayDirectoryListing = self.vfs.list_children_in(search_path.get_scope(), directory)?;

      for name in step_listing.directories {
        if seen_directories.insert(name.clone()) {
          listing.directories.push(name);
        }
      }

      // An entry two search paths hold comes from the earlier one, as in a lookup.
      for asset in step_listing.files {
        if seen_files.insert(asset.get_logical_path().as_str().to_string()) {
          listing.files.push(asset);
        }
      }
    }

    listing.directories.sort();
    listing
      .files
      .sort_by(|first, second| first.get_logical_path().cmp(second.get_logical_path()));

    Ok(listing)
  }

  /// Lists every file this search reaches without its size, once per engine identity and ordered by it. This is the
  /// cheapest full listing.
  pub fn list_files(&self) -> Vec<XrayAsset> {
    self.record_listing();

    let mut files: Vec<XrayAsset> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for search_path in self.search_paths.iter() {
      for asset in self.vfs.list_entries_in(search_path.get_scope()) {
        if seen.insert(asset.get_logical_path().as_str().to_string()) {
          files.push(asset);
        }
      }
    }

    files.sort_by(|first, second| first.get_logical_path().cmp(second.get_logical_path()));

    files
  }

  /// Lists every asset of one kind this search reaches, in search path order and once per engine identity.
  pub fn list_assets(&self, asset_type: XrayAssetType) -> Vec<XrayAsset> {
    self.record_listing();

    let mut assets: Vec<XrayAsset> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for search_path in self.search_paths.iter() {
      for asset in self.vfs.list_entries_of_type_in(search_path.get_scope(), asset_type) {
        if seen.insert(asset.get_logical_path().as_str().to_string()) {
          assets.push(asset);
        }
      }
    }

    assets
  }

  /// Lists every entry this search reaches with the size of the winning copy, once per engine identity and ordered by
  /// it.
  pub fn list_entries(&self) -> Vec<XrayMountedEntry> {
    self.record_listing();

    let mut entries: Vec<XrayMountedEntry> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for search_path in self.search_paths.iter() {
      for entry in self.vfs.list_mounted_entries_in(search_path.get_scope()) {
        if seen.insert(entry.get_logical_path().to_string()) {
          entries.push(entry);
        }
      }
    }

    entries.sort_by(|first, second| first.get_logical_path().cmp(second.get_logical_path()));

    entries
  }

  /// Lists every entry this search reaches, once per engine identity, with the sized copies each one hides.
  pub fn list_shadowing_entries(&self) -> Vec<XrayShadowingEntry> {
    self.record_listing();

    let mut entries: Vec<XrayShadowingEntry> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut searched: HashSet<&XrayLookupScope> = HashSet::new();

    for search_path in self.search_paths.iter() {
      // A root named twice is mounted once, and its copies must not hide themselves.
      if !searched.insert(search_path.get_scope()) {
        continue;
      }

      for entry in self.vfs.list_shadowing_entries_in(search_path.get_scope()) {
        match seen.get(entry.get_logical_path()) {
          Some(&index) => {
            let XrayShadowingEntry { entry, shadowed } = entry;

            entries[index]
              .shadowed
              .push(XrayShadowedCopy::new(entry.asset, entry.size));
            entries[index].shadowed.extend(shadowed);
          }
          None => {
            seen.insert(entry.get_logical_path().to_string(), entries.len());
            entries.push(entry);
          }
        }
      }
    }

    entries.sort_by(|first, second| first.get_logical_path().cmp(second.get_logical_path()));

    entries
  }

  /// Finds the first search path holding an exact logical path, with its label and copy.
  fn find_path(&self, logical_path: &str) -> XrfResult<Option<(&str, XrayAsset)>> {
    self.record_file(logical_path);

    for search_path in self.search_paths.iter() {
      if let Some(asset) = self.vfs.find_in(search_path.get_scope(), logical_path)? {
        return Ok(Some((search_path.get_label(), asset)));
      }
    }

    Ok(None)
  }

  /// Finds the scope of the first search path holding an exact logical path.
  fn find_scope_of(&self, logical_path: &str) -> Option<&XrayLookupScope> {
    self
      .search_paths
      .iter()
      .map(XraySearchPath::get_scope)
      .find(|scope| matches!(self.vfs.find_in(scope, logical_path), Ok(Some(_))))
  }

  /// Finds the first search path holding a reference, with every asset it names there.
  fn locate_reference(&self, asset_type: XrayAssetType, reference: &str) -> XrfResult<Option<(&str, Vec<XrayAsset>)>> {
    self.record(|| {
      let rules: XrayAssetRules = XrayVfs::get_rules_of(asset_type).ok()?;

      // A mask is recorded as a listing of its kind's directory, which `XrayVfs::resolve_all_in` reads.
      if reference.contains('*') {
        return Some(XrayInputKind::Listing(XrayLogicalPath::new(rules.directory).ok()));
      }

      crate::path::join(rules.directory, &rules.to_logical_path(reference))
        .ok()
        .map(|path| XrayInputKind::File(XrayLogicalPath::from_normalized(path)))
    });

    for search_path in self.search_paths.iter() {
      // A search path that selects no mount must not end the search ahead of the ones behind it.
      if !self.has_mounts(search_path) {
        continue;
      }

      let assets: Vec<XrayAsset> = self
        .vfs
        .resolve_all_in(search_path.get_scope(), asset_type, reference)?;

      if !assets.is_empty() {
        return Ok(Some((search_path.get_label(), assets)));
      }
    }

    Ok(None)
  }

  fn has_mounts(&self, search_path: &XraySearchPath) -> bool {
    self.vfs.mounts_in(search_path.get_scope()).next().is_some()
  }

  /// Records the input `kind` returns when this search records. It is not called otherwise, and returns `None` for a
  /// refused lookup, which reads nothing.
  fn record(&self, kind: impl FnOnce() -> Option<XrayInputKind>) {
    if let Some(recording) = &self.recording
      && let Some(kind) = kind()
    {
      recording
        .record
        .record(&self.vfs, XrayInput::new(recording.key.clone(), kind));
    }
  }

  /// Records a lookup of one exact logical path, unless the path is invalid.
  fn record_file(&self, logical_path: &str) {
    self.record(|| XrayLogicalPath::new(logical_path).ok().map(XrayInputKind::File));
  }

  /// Records a full listing as a listing of the directory it covers, so changes outside that subtree do not affect it.
  fn record_listing(&self) {
    self.record(|| Some(XrayInputKind::Listing(self.get_listed_directory())));
  }

  /// Returns the directory a full listing covers: the longest common ancestor of the search paths' prefixes, or `None`
  /// for the root. Kind filters do not narrow it, so a file of another kind also moves the revision.
  fn get_listed_directory(&self) -> Option<XrayLogicalPath> {
    let mut prefixes = self
      .search_paths
      .iter()
      .map(|search_path| search_path.get_scope().get_prefix());
    let mut common: &str = prefixes.next()??;

    for prefix in prefixes {
      common = Self::get_common_directory(common, prefix?);

      if common.is_empty() {
        return None;
      }
    }

    Some(XrayLogicalPath::from_normalized(common.to_string()))
  }

  /// Returns the longest common directory of two normalized paths, by whole components, or an empty string.
  fn get_common_directory<'a>(first: &'a str, second: &str) -> &'a str {
    let mut length: usize = 0;

    for (left, right) in first.split('\\').zip(second.split('\\')) {
      if left != right {
        break;
      }

      length += left.len() + usize::from(length > 0);
    }

    &first[..length]
  }

  /// Updates the recording's key after the search paths change.
  fn refresh_key(&mut self) {
    if let Some(recording) = &mut self.recording {
      recording.key = XraySearchKey::of(&self.search_paths);
    }
  }
}
