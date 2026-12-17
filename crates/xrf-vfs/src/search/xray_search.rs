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

/// An ordered search across scopes of one VFS snapshot, first hit winning, and the only way to read it: what PhysicsFS
/// and Source's file system call a search path.
#[derive(Clone, Debug)]
pub struct XraySearch {
  vfs: Arc<XrayVfs>,
  search_paths: Arc<[XraySearchPath]>,
  /// Where every input a lookup or read resolves is recorded, none for a search that records nothing.
  recording: Option<XraySearchRecording>,
}

impl XraySearch {
  /// A search over `vfs`, a snapshot owned or shared, with no search path yet, to which search paths are added in the
  /// order they are searched.
  pub fn new(vfs: impl Into<Arc<XrayVfs>>) -> Self {
    Self {
      vfs: vfs.into(),
      search_paths: Arc::from([]),
      recording: None,
    }
  }

  /// This search with a search path searched after the ones it has.
  pub fn with_search_path(self, label: impl Into<String>, scope: XrayLookupScope) -> Self {
    self.with_search_paths([XraySearchPath::new(label, scope)])
  }

  /// This search with search paths already planned searched after the ones it has, in the order they were planned.
  pub fn with_search_paths(mut self, search_paths: impl IntoIterator<Item = XraySearchPath>) -> Self {
    let mut extended: Vec<XraySearchPath> = self.search_paths.to_vec();

    extended.extend(search_paths);
    self.search_paths = Arc::from(extended);
    self.refresh_key();

    self
  }

  /// This search with every search path searching the logical subtree `prefix` alone, as a config project reads one
  /// directory: a search path's own prefix, where it has one, is replaced.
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

  /// This search narrowed as [`Self::with_prefix`] narrows it where there is a prefix to narrow to, and unchanged for
  /// none or an empty one, which names the logical root.
  ///
  /// # Errors
  ///
  /// Returns an error when a prefix is given and is not a valid X-Ray logical path.
  pub fn with_optional_prefix(self, prefix: Option<&str>) -> XrfResult<Self> {
    match prefix.filter(|prefix| !prefix.is_empty()) {
      Some(prefix) => self.with_prefix(prefix),
      None => Ok(self),
    }
  }

  /// This search recording into `record` every input its lookups and reads resolve, with what answered each: cache
  /// hits, lookups that find nothing and listings included. A search recording into another record records into
  /// `record` instead.
  pub fn with_recording(mut self, record: &XrayInputRecord) -> Self {
    self.recording = Some(XraySearchRecording {
      record: record.clone(),
      key: XraySearchKey::of(&self.search_paths),
    });

    self
  }

  /// The snapshot this search reads.
  pub fn get_vfs(&self) -> &Arc<XrayVfs> {
    &self.vfs
  }

  /// The search paths in search order.
  pub fn get_search_paths(&self) -> &[XraySearchPath] {
    &self.search_paths
  }

  /// The record this search adds to, or `None` where it records nothing.
  pub fn get_record(&self) -> Option<&XrayInputRecord> {
    self.recording.as_ref().map(|recording| &recording.record)
  }

  /// Records `inputs` as read through this search, for a value it was handed that was built from them; nothing where
  /// it records nothing.
  pub fn record_inputs(&self, inputs: &XrayInputRecord) {
    if let Some(recording) = &self.recording {
      recording.record.extend_from(inputs);
    }
  }

  /// Whether this search has nothing to search, because no search path selects a mounted source.
  pub fn is_empty(&self) -> bool {
    !self.search_paths.iter().any(|search_path| self.has_mounts(search_path))
  }

  /// Every source this search reaches, in the order it searches them and without duplicates.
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

  /// Sources this search's own search paths named but could not open, in search path order.
  pub fn list_skipped_sources(&self) -> Vec<&XraySkippedMount> {
    self.search_paths.iter().flat_map(XraySearchPath::get_skipped).collect()
  }

  /// Every source this search reaches, named by its root path, in search order and without duplicates.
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

  /// Every place this search can answer from, named as a located asset names its container, in search order.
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

  /// Whether a writable loose source this search reaches holds `file` on disk below its root, there yet or not: where
  /// [`XrayTransaction::with_file_write`](crate::XrayTransaction::with_file_write) can place a write of it.
  pub fn holds_file(&self, file: &Path) -> bool {
    let scopes: Vec<XrayLookupScope> = self
      .search_paths
      .iter()
      .map(|search_path| search_path.get_scope().clone())
      .collect();

    !self.vfs.list_writable_holding(&scopes, file).is_empty()
  }

  /// Files any source this search reaches holds but cannot reach, because another file in that same source claims
  /// their identity.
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

  /// The copy of an exact logical path the first search path holding it answers with, or `None` where none does.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is not a valid X-Ray logical path.
  pub fn find(&self, logical_path: &str) -> XrfResult<Option<XrayAsset>> {
    Ok(self.find_path(logical_path)?.map(|(_, asset)| asset))
  }

  /// Finds a reference of one kind beside a directory rather than under its kind's home: the directory joined with the
  /// path the reference names below the home. The engine's `$level$` answers a level's own textures, descriptors and
  /// models that way before the shared tree does.
  ///
  /// # Errors
  ///
  /// Returns an error when the kind has no canonical home, or when the reference does not join the directory as an
  /// X-Ray path.
  pub fn find_beside(
    &self,
    directory: &XrayLogicalPath,
    asset_type: XrayAssetType,
    reference: &str,
  ) -> XrfResult<Option<XrayAsset>> {
    self.find(Self::join_beside(directory, asset_type, reference)?.as_str())
  }

  /// The path a reference of one kind names below a directory: the directory joined with what the reference names
  /// below its kind's home.
  fn join_beside(
    directory: &XrayLogicalPath,
    asset_type: XrayAssetType,
    reference: &str,
  ) -> XrfResult<XrayLogicalPath> {
    directory.join(&XrayVfs::get_rules_of(asset_type)?.to_logical_path(reference))
  }

  /// An exact logical path found as [`Self::find`] finds it, reported as a reference's resolution is: which search path
  /// answered, or which roots were searched.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is not a valid X-Ray logical path.
  pub fn locate(&self, logical_path: &str) -> XrfResult<XrayResolution> {
    // An empty search records nothing, as a resolve on one does: nothing it could answer can move.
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

  /// A reference of one kind beside a directory, found as [`Self::find_beside`] finds it and reported as
  /// [`Self::locate`] reports.
  ///
  /// # Errors
  ///
  /// Returns an error when the kind has no canonical home, or when the reference does not join the directory as an
  /// X-Ray path.
  pub fn locate_beside(
    &self,
    directory: &XrayLogicalPath,
    asset_type: XrayAssetType,
    reference: &str,
  ) -> XrfResult<XrayResolution> {
    self.locate(Self::join_beside(directory, asset_type, reference)?.as_str())
  }

  /// Resolves an engine reference of one kind, search path by search path, first hit winning, into a report of what it
  /// came to.
  ///
  /// Mask-aware: a motion reference such as `wpn\wpn_ak74_*.omf` is one reference with several answers.
  ///
  /// # Errors
  ///
  /// Returns an error when the kind has no canonical home, or when the reference cannot be normalized as an X-Ray path.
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

  /// Resolves a reference, falling back to another reference of the same kind when it is absent.
  ///
  /// # Errors
  ///
  /// Returns an error when the kind has no canonical home, or when either reference cannot be normalized as an X-Ray
  /// path.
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

  /// The bytes of the copy of an exact logical path this search finds.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when no search path holds the path, and otherwise whatever finding or reading it answers
  /// with.
  pub fn read(&self, logical_path: &str) -> XrfResult<Vec<u8>> {
    self.read_asset(&self.require(logical_path)?)
  }

  /// The asset an exact logical path finds, where a read needs one.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when no search path holds the path, and otherwise whatever finding it answers with.
  fn require(&self, logical_path: &str) -> XrfResult<XrayAsset> {
    self
      .find(logical_path)?
      .ok_or_else(|| XrfError::not_found(format!("no asset '{logical_path}' in the searched sources")))
  }

  /// The bytes of the copy an asset already located names, recorded as a read of its logical path, which follows the
  /// copy this search answers with.
  ///
  /// # Errors
  ///
  /// Returns an error when the asset's source cannot produce its bytes.
  pub fn read_asset(&self, asset: &XrayAsset) -> XrfResult<Vec<u8>> {
    self.record(|| Some(XrayInputKind::File(asset.get_logical_path().clone())));

    self.vfs.read_asset_bytes(asset)
  }

  /// Reads a resolved asset as [`Self::read_asset`] does, decoding a large compressed one on every worker of the Rayon
  /// pool the call runs on: for a large file read whole, such as a level's geometry.
  ///
  /// The caller must hold no lock another job of that pool may wait for, a `OnceLock` being filled included: while it
  /// waits for the other workers its thread takes up the pool's jobs, and one that waits for that lock never returns.
  /// A read inside [`Self::read_parsed`]'s parse is under such a lock.
  ///
  /// # Errors
  ///
  /// As [`Self::read_asset`].
  pub fn read_asset_parallel(&self, asset: &XrayAsset) -> XrfResult<Vec<u8>> {
    self.record(|| Some(XrayInputKind::File(asset.get_logical_path().clone())));

    self.vfs.read_asset_bytes_parallel(asset)
  }

  /// Reads a resolved asset as [`Self::read_asset`] does and holds an archived one to the checksum its volume recorded,
  /// for a caller writing the bytes out again.
  ///
  /// # Errors
  ///
  /// As [`Self::read_asset`], and an invalid error when the checksum disagrees.
  pub fn read_verified_asset(&self, asset: &XrayAsset) -> XrfResult<Vec<u8>> {
    self.record(|| Some(XrayInputKind::File(asset.get_logical_path().clone())));

    self.vfs.read_verified_asset(asset)
  }

  /// The first `count` bytes of the copy of an exact logical path this search finds, or the whole of a shorter one,
  /// recorded as [`Self::read`] records a read. A loose file gives them without reading the rest, as does an archived
  /// one that is not compressed whole.
  ///
  /// # Errors
  ///
  /// As [`Self::read`].
  pub fn read_head(&self, logical_path: &str, count: usize) -> XrfResult<Vec<u8>> {
    let asset: XrayAsset = self.require(logical_path)?;

    self.record(|| Some(XrayInputKind::File(asset.get_logical_path().clone())));

    self.vfs.read_asset_head(&asset, count)
  }

  /// Reads and parses the copy an asset already located names, the one [`Self::read_asset`] reads, serving a retained
  /// value when the snapshot holds one, and recorded as that read is.
  ///
  /// # Errors
  ///
  /// Returns whatever reading the asset or parsing it answers with.
  pub fn read_parsed<T, F>(&self, asset: &XrayAsset, parse: F) -> XrfResult<Arc<T>>
  where
    T: Send + Sync + 'static,
    F: FnOnce(Vec<u8>) -> XrfResult<T>,
  {
    self.record(|| Some(XrayInputKind::File(asset.get_logical_path().clone())));

    match asset.get_asset_type() {
      Some(kind) => self.vfs.read_parsed_asset(asset, kind, parse),
      // An extension naming no kind is something a retention policy cannot speak about, so it is read and parsed
      // without being retained.
      None => Ok(Arc::new(parse(self.vfs.read_asset_bytes(asset)?)?)),
    }
  }

  /// The size in bytes of the copy of an exact logical path this search finds, without reading it; `None` where no
  /// search path holds it or its source cannot say.
  pub fn read_size(&self, logical_path: &str) -> Option<u64> {
    self.record_file(logical_path);

    let scope: &XrayLookupScope = self.find_scope_of(logical_path)?;

    self.vfs.read_size_in(scope, logical_path)
  }

  /// The CRC32 of the copy of an exact logical path this search finds, where its source recorded one; `None` where no
  /// search path holds it or the source would have to read it to know, as a loose file's would.
  pub fn read_recorded_crc(&self, logical_path: &str) -> Option<u32> {
    self.record_file(logical_path);

    let scope: &XrayLookupScope = self.find_scope_of(logical_path)?;

    self.vfs.read_recorded_crc_in(scope, logical_path)
  }

  /// What this search's snapshot answers for an exact logical path: the source holding the copy it finds and its
  /// revision there, without reading it. Two answers that differ mean the file changed between, so what was read of it
  /// can be kept by its answer and shared across snapshots; `None` for a path no logical path spells.
  pub fn answer_file(&self, logical_path: &str) -> Option<XrayInputAnswer> {
    self.record_file(logical_path);

    let path: XrayLogicalPath = XrayLogicalPath::new(logical_path).ok()?;

    Some(self.vfs.answer_input(&XrayInput::new(
      XraySearchKey::of(&self.search_paths),
      XrayInputKind::File(path),
    )))
  }

  /// What sits directly inside one directory, merged across the search paths this search searches.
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

      // Deduped the way a lookup resolves: an entry two search paths hold is the one the earlier search path holds.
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

  /// Every file this search reaches, once per engine identity and without sizes, ordered by engine identity: the
  /// cheapest whole listing, for a caller that filters the names or reads what it picks.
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

  /// Every asset of one kind this search reaches, in search path order and once per engine identity.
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

  /// Every entry this search reaches, once per engine identity, with the size of the copy that wins.
  ///
  /// Sorted by engine identity, because the per-search-path listings are each sorted and concatenating them is not.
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

  /// Every entry this search reaches, once per engine identity, with the sized copies each one hides.
  pub fn list_shadowing_entries(&self) -> Vec<XrayShadowingEntry> {
    self.record_listing();

    let mut entries: Vec<XrayShadowingEntry> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut searched: HashSet<&XrayLookupScope> = HashSet::new();

    for search_path in self.search_paths.iter() {
      // A root named twice is mounted once, and its copies cannot hide themselves.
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

  /// The first search path holding an exact logical path, with the copy it holds.
  fn find_path(&self, logical_path: &str) -> XrfResult<Option<(&str, XrayAsset)>> {
    self.record_file(logical_path);

    for search_path in self.search_paths.iter() {
      if let Some(asset) = self.vfs.find_in(search_path.get_scope(), logical_path)? {
        return Ok(Some((search_path.get_label(), asset)));
      }
    }

    Ok(None)
  }

  /// The scope of the first search path holding an exact logical path, for a question about that copy alone.
  fn find_scope_of(&self, logical_path: &str) -> Option<&XrayLookupScope> {
    self
      .search_paths
      .iter()
      .map(XraySearchPath::get_scope)
      .find(|scope| matches!(self.vfs.find_in(scope, logical_path), Ok(Some(_))))
  }

  /// The first search path holding a reference, with everything it holds for it.
  fn locate_reference(&self, asset_type: XrayAssetType, reference: &str) -> XrfResult<Option<(&str, Vec<XrayAsset>)>> {
    self.record(|| {
      let rules: XrayAssetRules = XrayVfs::get_rules_of(asset_type).ok()?;

      // A mask names whatever its kind's directory holds that matches it, as `XrayVfs::resolve_all_in` lists it.
      if reference.contains('*') {
        return Some(XrayInputKind::Listing(XrayLogicalPath::new(rules.directory).ok()));
      }

      crate::path::join(rules.directory, &rules.to_logical_path(reference))
        .ok()
        .map(|path| XrayInputKind::File(XrayLogicalPath::from_normalized(path)))
    });

    for search_path in self.search_paths.iter() {
      // A search path selecting nothing is skipped rather than answered, so an unconfigured root does not end the
      // search ahead of a configured one behind it.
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

  /// Records the input `kind` names where this search records, building it only then; `None` is a lookup the search
  /// refuses anyway, which reads nothing.
  fn record(&self, kind: impl FnOnce() -> Option<XrayInputKind>) {
    if let Some(recording) = &self.recording
      && let Some(kind) = kind()
    {
      recording
        .record
        .record(&self.vfs, XrayInput::new(recording.key.clone(), kind));
    }
  }

  /// Records a lookup of one exact logical path, which an invalid path never is.
  fn record_file(&self, logical_path: &str) {
    self.record(|| XrayLogicalPath::new(logical_path).ok().map(XrayInputKind::File));
  }

  /// Records a whole listing as a listing of the directory it covers, so a change outside every search path's subtree
  /// leaves it standing.
  fn record_listing(&self) {
    self.record(|| Some(XrayInputKind::Listing(self.get_listed_directory())));
  }

  /// The directory a whole listing of this search covers: the subtree its search paths share, a common ancestor where
  /// their prefixes differ, and the root where any search path has none. Kind filters do not narrow it, since a file of
  /// another kind moving under the directory moves the listing's revision too.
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

  /// The longest directory both normalized paths sit under, matching whole components; empty where they share none.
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

  /// Keeps the key a recording search files its inputs under in step with its search paths.
  fn refresh_key(&mut self) {
    if let Some(recording) = &mut self.recording {
      recording.key = XraySearchKey::of(&self.search_paths);
    }
  }
}
