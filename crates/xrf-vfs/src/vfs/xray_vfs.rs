use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use xrf_collections::{HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::asset::{XrayAsset, XrayAssetContainer, XrayAssetRules, XrayAssetType};
use crate::input::{XrayRevision, XrayRevisions};
use crate::mount::{XrayMount, XrayMountId, XrayPlannedMount, XraySkippedMount};
use crate::path::{XrayLogicalPath, normalize, normalize_base};
use crate::search::{
  XrayDirectoryListing, XrayLookupScope, XrayMountSelection, XrayMountedEntry, XrayShadowedCopy, XrayShadowingEntry,
};
use crate::source::{XrayAssetSource, XrayDirectorySource, XrayFileStamp, XraySourceKind};
use crate::vfs::PlannedOpening;
use crate::vfs::cache::{XrayAssetCache, XrayCacheKey, XrayCachePolicy, XrayCacheStats};
use crate::vfs::trace::XrayReadTrace;

/// Snapshot of the mounted sources in priority order, with the revisions of their content and the parsed assets it
/// retains.
#[derive(Debug, Default)]
pub struct XrayVfs {
  mounts: Vec<XrayMount>,
  /// Parsed assets shared with every fork and keyed by the copy they came from, under one policy that retains nothing
  /// by default.
  cache: Arc<XrayAssetCache>,
  /// Physical reads per path, shared with every fork; `None` unless tracing was asked for.
  trace: Option<Arc<XrayReadTrace>>,
  skipped: Vec<XraySkippedMount>,
  /// Index in `skipped` of each planned source that failed to open, by path and kind, so it is not tried again. A
  /// lookup borrows its path.
  failed: HashMap<PathBuf, Vec<(XraySourceKind, usize)>>,
  /// Mounts opened from plans, by path and data root, so later plans naming the same source reuse them.
  planned: HashMap<PathBuf, Vec<PlannedOpening>>,
  /// Revision of the last change in this snapshot.
  revision: XrayRevision,
  /// Revisions of the loose files and indexed directories that have changed.
  revisions: XrayRevisions,
}

impl XrayVfs {
  /// Creates an empty VFS without mounts.
  pub fn new() -> Self {
    Self::default()
  }

  /// Sets which assets are retained after parsing, starting a new cache that forks share.
  pub fn with_cache_policy(mut self, policy: XrayCachePolicy) -> Self {
    self.cache = Arc::new(XrayAssetCache::new(policy));

    self
  }

  /// Returns the policy for retaining parsed assets.
  pub fn get_cache_policy(&self) -> &XrayCachePolicy {
    self.cache.get_policy()
  }

  /// Returns the cache statistics of this snapshot's lineage.
  pub fn get_cache_stats(&self) -> XrayCacheStats {
    self.cache.get_stats()
  }

  pub(crate) fn get_cache(&self) -> &XrayAssetCache {
    &self.cache
  }

  /// Starts tracing every physical read.
  pub fn with_read_trace(mut self) -> Self {
    self.trace = Some(Arc::default());

    self
  }

  /// Returns the read trace, or `None` when tracing was not asked for.
  pub fn get_read_trace(&self) -> Option<&XrayReadTrace> {
    self.trace.as_deref()
  }

  /// Returns a snapshot over the same mounts, sharing their sources, indexes and retained assets. More can be mounted
  /// into it while this one goes on serving reads.
  pub fn fork(&self) -> Self {
    Self {
      cache: Arc::clone(&self.cache),
      failed: self.failed.clone(),
      mounts: self.mounts.clone(),
      planned: self.planned.clone(),
      revision: self.revision,
      revisions: self.revisions.clone(),
      skipped: self.skipped.clone(),
      trace: self.trace.clone(),
    }
  }

  /// Returns the project revision of the last change in this snapshot. Each change gets its own, larger number within
  /// the lineage.
  pub fn get_revision(&self) -> XrayRevision {
    self.revision
  }

  pub(crate) fn get_revisions(&self) -> &XrayRevisions {
    &self.revisions
  }

  pub(crate) fn get_revisions_mut(&mut self) -> &mut XrayRevisions {
    &mut self.revisions
  }

  pub(crate) fn set_revision(&mut self, revision: XrayRevision) {
    self.revision = revision;
  }

  /// Replaces a mount's source with a changed copy, keeping its opening, so retained values of unchanged files stay
  /// valid.
  pub(crate) fn replace_source(&mut self, id: XrayMountId, source: Box<dyn XrayAssetSource>) {
    if let Some(mount) = self.mounts.get_mut(id.0) {
      *mount = mount.with_source(source);
    }
  }

  /// Drops the retained values of a changed copy, which nothing would read again but which would still use the budget.
  pub(crate) fn forget_retained(&self, mount: &XrayMount, source_path: &str) {
    self.cache.forget_copy(mount.get_opening(), source_path);
  }

  /// Sets the revision of a mount's copy of a logical path, as a commit would.
  #[cfg(test)]
  pub(crate) fn set_file_revision(&mut self, mount: XrayMountId, logical_path: &str, revision: XrayRevision) {
    self.revisions.set_file(mount, logical_path, revision);
  }

  /// Reads through a mount, recording the read when tracing.
  fn read_from_mount(&self, mount: &XrayMount, source_path: &str, logical_path: &str) -> XrfResult<Vec<u8>> {
    let bytes: Vec<u8> = mount.get_source().read(source_path)?;

    self.trace_read(logical_path, &bytes);

    Ok(bytes)
  }

  fn trace_read(&self, logical_path: &str, bytes: &[u8]) {
    if let Some(trace) = &self.trace {
      trace.record(logical_path, bytes.len() as u64);
    }
  }

  /// Returns the planned sources that could not be opened.
  pub fn get_skipped_mounts(&self) -> &[XraySkippedMount] {
    &self.skipped
  }

  /// Records a planned source that could not be opened, once however many plans name it.
  pub(crate) fn record_skipped(&mut self, kind: XraySourceKind, skipped: XraySkippedMount) {
    if self.skipped_mount(&skipped.path, kind).is_some() {
      return;
    }

    let index: usize = self.skipped.len();

    self.failed.entry(skipped.path.clone()).or_default().push((kind, index));
    self.skipped.push(skipped);
  }

  /// Returns the recorded failure of a planned source, which is not tried again until it is forgotten
  /// ([`Self::forget_skipped`]).
  pub(crate) fn skipped_mount(&self, path: &Path, kind: XraySourceKind) -> Option<&XraySkippedMount> {
    self
      .failed
      .get(path)?
      .iter()
      .find(|(failed, _)| *failed == kind)
      .and_then(|(_, index)| self.skipped.get(*index))
  }

  /// Forgets the failures `is_forgotten` accepts by path and kind, so the next plan naming those sources tries them
  /// again. The rest keep their order.
  pub(crate) fn forget_skipped(&mut self, is_forgotten: impl Fn(&Path, XraySourceKind) -> bool) {
    let mut kinds: Vec<Option<XraySourceKind>> = vec![None; self.skipped.len()];

    for (kind, index) in self.failed.values().flatten() {
      if let Some(slot) = kinds.get_mut(*index) {
        *slot = Some(*kind);
      }
    }

    let recorded: Vec<XraySkippedMount> = std::mem::take(&mut self.skipped);

    self.failed.clear();

    for (skipped, kind) in recorded.into_iter().zip(kinds) {
      if let Some(kind) = kind.filter(|kind| !is_forgotten(&skipped.path, *kind)) {
        self.record_skipped(kind, skipped);
      }
    }
  }

  /// Returns the mount already opened for a planned path of the same kind and, for an archive, the same data root.
  pub(crate) fn planned_mount(&self, planned: &XrayPlannedMount) -> Option<XrayMountId> {
    self
      .planned
      .get(&planned.path)?
      .iter()
      .filter(|opening| planned.kind != XraySourceKind::Archive || opening.data_root == planned.data_root)
      .map(|opening| opening.id)
      .find(|id| {
        self
          .mounts
          .get(id.0)
          .is_some_and(|mount| mount.get_kind() == planned.kind)
      })
  }

  /// Records the mount of a planned source, beside mounts of the same path under other data roots.
  pub(crate) fn record_planned(&mut self, planned: &XrayPlannedMount, id: XrayMountId) {
    self
      .planned
      .entry(planned.path.clone())
      .or_default()
      .push(PlannedOpening {
        id,
        data_root: planned.data_root.clone(),
      });
  }

  /// Records the plan's label of a mount, for reports.
  pub(crate) fn record_origin(&mut self, id: XrayMountId, origin: &str) {
    if let Some(mount) = self.mounts.get_mut(id.0) {
      mount.set_origin(origin);
    }
  }

  /// Appends a source at a logical base with lower priority than existing mounts.
  ///
  /// # Errors
  ///
  /// Returns an error when a non-empty base is not a valid X-Ray logical path.
  pub fn mount(&mut self, base: &str, source: Box<dyn XrayAssetSource>) -> XrfResult<XrayMountId> {
    let id: XrayMountId = XrayMountId(self.mounts.len());

    log::info!("Mounting {} at base '{base}' as {id:?}", source.get_label());

    // Retained values stay valid, because each belongs to the copy it was parsed from.
    self.mounts.push(XrayMount::new(id, base, source)?);

    Ok(id)
  }

  /// Mounts a directory once per logical base, reusing the existing mount of the same root at the same base.
  ///
  /// # Errors
  ///
  /// Returns an error when the base is invalid or the directory cannot be indexed.
  pub fn mount_directory(&mut self, base: &str, root: impl AsRef<Path>) -> XrfResult<XrayMountId> {
    let root: &Path = root.as_ref();

    if let Some(mount) = self.find_directory_mount(&normalize_base(base)?, root) {
      return Ok(mount);
    }

    self.mount(base, Box::new(XrayDirectorySource::read(root)?))
  }

  /// Finds the mount of a directory root at a normalized logical base.
  fn find_directory_mount(&self, base: &str, root: &Path) -> Option<XrayMountId> {
    self
      .mounts
      .iter()
      .find(|mount| {
        mount.get_kind() == XraySourceKind::Directory
          && mount.get_base() == base
          && mount.get_source().get_root_path() == root
      })
      .map(XrayMount::get_id)
  }

  /// Returns mounts in search priority order.
  pub fn get_mounts(&self) -> &[XrayMount] {
    &self.mounts
  }

  /// Iterates over the mounts a scope selects: named mounts in the order named, once each, and any other selection in
  /// mount order.
  pub(crate) fn mounts_in<'a>(&'a self, scope: &XrayLookupScope) -> impl Iterator<Item = &'a XrayMount> {
    let named: Option<&[XrayMountId]> = match scope.get_selection() {
      XrayMountSelection::Only(ids) => Some(ids),
      _ => None,
    };
    let in_named_order = named.into_iter().flat_map(move |ids| {
      ids
        .iter()
        .enumerate()
        .filter(move |(index, id)| !ids[..*index].contains(id))
        .filter_map(|(_, id)| self.mounts.get(id.0))
    });
    let in_mount_order = named
      .is_none()
      .then_some(&self.mounts)
      .into_iter()
      .flatten()
      .filter(move |mount| scope.includes(mount));

    in_named_order.chain(in_mount_order)
  }

  /// Finds the winning copy of a logical path within a scope, or returns `None` when no mount holds it.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is not a valid X-Ray logical path.
  pub(crate) fn find_in(&self, scope: &XrayLookupScope, logical_path: &str) -> XrfResult<Option<XrayAsset>> {
    let logical_path: Cow<'_, str> = normalize(logical_path)?;

    Ok(
      self
        .get_winner_in_scope(scope, &logical_path)
        .and_then(|(mount, source_path)| Self::locate_at(mount, &logical_path, source_path)),
    )
  }

  /// Finds the winning copy of several logical paths within a scope: the first of them that the highest-priority mount
  /// with any holds.
  pub(crate) fn find_first_in(&self, scope: &XrayLookupScope, logical_paths: &[XrayLogicalPath]) -> Option<XrayAsset> {
    self.mounts_in(scope).find_map(|mount| {
      logical_paths
        .iter()
        .map(XrayLogicalPath::as_str)
        .filter(|path| Self::is_within_prefix(scope, path))
        .find_map(|path| Self::locate_at(mount, path, mount.to_source_path(path)?))
    })
  }

  /// Reads the winning copy of a logical path within a scope.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when nothing in scope holds the path, an invalid-path error, or the source's own read
  /// error.
  #[cfg(test)]
  pub(crate) fn read_in(&self, scope: &XrayLookupScope, logical_path: &str) -> XrfResult<Vec<u8>> {
    let logical_path: Cow<'_, str> = normalize(logical_path)?;
    let (mount, source_path) = self.require_winner_in_scope(scope, &logical_path)?;

    self.read_from_mount(mount, source_path, &logical_path)
  }

  /// Finds the winner as [`Self::get_winner_in_scope`] does, for a path that must exist.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when nothing in scope holds the path.
  #[cfg(test)]
  fn require_winner_in_scope<'a>(
    &self,
    scope: &XrayLookupScope,
    logical_path: &'a str,
  ) -> XrfResult<(&XrayMount, &'a str)> {
    self.get_winner_in_scope(scope, logical_path).ok_or_else(|| {
      XrfError::not_found(format!(
        "no asset '{logical_path}' in scope across {} mount(s)",
        self.mounts_in(scope).count()
      ))
    })
  }

  /// Reads and parses the winning copy of a logical path within a scope, serving a retained value when there is one.
  ///
  /// # Errors
  ///
  /// Returns the error of reading or parsing the asset, which is not retained.
  #[cfg(test)]
  pub(crate) fn read_parsed_in<T, F>(
    &self,
    scope: &XrayLookupScope,
    kind: XrayAssetType,
    logical_path: &str,
    parse: F,
  ) -> XrfResult<Arc<T>>
  where
    T: Send + Sync + 'static,
    F: FnOnce(Vec<u8>) -> XrfResult<T>,
  {
    let logical_path: Cow<'_, str> = normalize(logical_path)?;
    let (mount, source_path) = self.require_winner_in_scope(scope, &logical_path)?;

    self.read_parsed_at(mount, source_path, &logical_path, kind, parse)
  }

  /// Reads and parses the exact copy that `asset` names, serving a value retained for its revision.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read_asset_bytes`] does, or the parse error; neither is retained.
  pub(crate) fn read_parsed_asset<T, F>(&self, asset: &XrayAsset, kind: XrayAssetType, parse: F) -> XrfResult<Arc<T>>
  where
    T: Send + Sync + 'static,
    F: FnOnce(Vec<u8>) -> XrfResult<T>,
  {
    let (mount, source_path) = self.locate_copy(asset)?;

    self.read_parsed_at(mount, source_path, asset.get_logical_path().as_str(), kind, parse)
  }

  /// Parses one mount's copy of a normalized logical path, serving a value retained for its revision.
  fn read_parsed_at<T, F>(
    &self,
    mount: &XrayMount,
    source_path: &str,
    logical_path: &str,
    kind: XrayAssetType,
    parse: F,
  ) -> XrfResult<Arc<T>>
  where
    T: Send + Sync + 'static,
    F: FnOnce(Vec<u8>) -> XrfResult<T>,
  {
    let key: XrayCacheKey = XrayCacheKey::of::<T>(
      mount.get_opening(),
      source_path,
      self.revisions.get_file(mount.get_id(), logical_path),
    );

    self.cache.get_or_load(key, kind, || {
      // Taken before the read, so a change between the two is found by the next check instead of missed.
      let stamp: Option<XrayFileStamp> = self
        .cache
        .get_policy()
        .is_allowed(kind)
        .then(|| mount.get_source().get_stamp(source_path).ok().flatten())
        .flatten();
      let bytes: Vec<u8> = self.read_from_mount(mount, source_path, logical_path)?;
      let length: u64 = bytes.len() as u64;

      Ok((parse(bytes)?, length, stamp))
    })
  }

  /// Reads the exact copy that `asset` names.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when no mount holds the asset's container, as for an asset of another VFS.
  pub(crate) fn read_asset_bytes(&self, asset: &XrayAsset) -> XrfResult<Vec<u8>> {
    let (mount, source_path) = self.locate_copy(asset)?;

    self.read_from_mount(mount, source_path, asset.get_logical_path().as_str())
  }

  /// Reads the copy that `asset` names through [`XrayAssetSource::read_parallel`], under the lock rule stated there.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read_asset_bytes`] does.
  pub(crate) fn read_asset_bytes_parallel(&self, asset: &XrayAsset) -> XrfResult<Vec<u8>> {
    let (mount, source_path) = self.locate_copy(asset)?;
    let bytes: Vec<u8> = mount.get_source().read_parallel(source_path)?;

    self.trace_read(asset.get_logical_path().as_str(), &bytes);

    Ok(bytes)
  }

  /// Reads the copy that `asset` names through [`XrayAssetSource::read_verified`].
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read_asset_bytes`] does, and an invalid error when the recorded checksum disagrees.
  pub(crate) fn read_verified_asset(&self, asset: &XrayAsset) -> XrfResult<Vec<u8>> {
    let (mount, source_path) = self.locate_copy(asset)?;
    let bytes: Vec<u8> = mount.get_source().read_verified(source_path)?;

    self.trace_read(asset.get_logical_path().as_str(), &bytes);

    Ok(bytes)
  }

  /// Reads the first `count` bytes of the copy that `asset` names, or all of a shorter one
  /// ([`XrayAssetSource::read_head`]).
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read_asset_bytes`] does.
  pub(crate) fn read_asset_head(&self, asset: &XrayAsset, count: usize) -> XrfResult<Vec<u8>> {
    let (mount, source_path) = self.locate_copy(asset)?;
    let bytes: Vec<u8> = mount.get_source().read_head(source_path, count)?;

    self.trace_read(asset.get_logical_path().as_str(), &bytes);

    Ok(bytes)
  }

  /// Finds the mount holding the copy an asset names, and its path there.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read_asset_bytes`] does.
  fn locate_copy<'a>(&self, asset: &'a XrayAsset) -> XrfResult<(&XrayMount, &'a str)> {
    let container_root: &Path = match asset.get_container() {
      XrayAssetContainer::Directory { root, .. } => root,
      XrayAssetContainer::Archive { path } => path,
    };

    // A loose container names its mount's root, but an archived one names the volume file inside the mount. Matching
    // the volume tells apart two mounts of single volumes from one directory. One root mounted at two bases is told
    // apart by the base holding the path.
    let logical_path: &str = asset.get_logical_path().as_str();
    let located: Option<(&XrayMount, &str)> = self
      .mounts
      .iter()
      .filter(|mount| {
        let source: &dyn XrayAssetSource = mount.get_source();

        source.get_root_path() == container_root
          || source.list_volumes().iter().any(|volume| volume.path == container_root)
      })
      .find_map(|mount| {
        mount
          .to_source_path(logical_path)
          .filter(|source_path| mount.get_source().contains(source_path))
          .map(|source_path| (mount, source_path))
      });

    located.ok_or_else(|| {
      XrfError::not_found(format!(
        "cannot read '{logical_path}': no mount in this VFS holds it in {}",
        format_path(container_root)
      ))
    })
  }

  /// Returns the size in bytes of the winning copy within a scope, without reading it.
  pub(crate) fn read_size_in(&self, scope: &XrayLookupScope, logical_path: &str) -> Option<u64> {
    let logical_path: Cow<'_, str> = normalize(logical_path).ok()?;
    let (mount, source_path) = self.get_winner_in_scope(scope, &logical_path)?;

    mount.get_source().get_size(source_path)
  }

  /// Returns the recorded CRC32 of the winning copy within a scope, or `None` when it would have to be read.
  pub(crate) fn read_recorded_crc_in(&self, scope: &XrayLookupScope, logical_path: &str) -> Option<u32> {
    let logical_path: Cow<'_, str> = normalize(logical_path).ok()?;
    let (mount, source_path) = self.get_winner_in_scope(scope, &logical_path)?;

    mount.get_source().get_recorded_crc(source_path)
  }

  /// Lists the winning entries within a scope, ordered by logical path.
  pub(crate) fn list_entries_in(&self, scope: &XrayLookupScope) -> Vec<XrayAsset> {
    let mut located: Vec<XrayAsset> = self.list_entries_all_in(scope);

    // The stable sort keeps mount order within one path, so the winner comes first and is the one `dedup_by` keeps.
    located.dedup_by(|first, second| first.get_logical_path() == second.get_logical_path());

    located
  }

  /// Lists the winning entries of one kind within a scope.
  pub(crate) fn list_entries_of_type_in(&self, scope: &XrayLookupScope, asset_type: XrayAssetType) -> Vec<XrayAsset> {
    self
      .list_entries_in(scope)
      .into_iter()
      .filter(|entry| entry.is_type(asset_type))
      .collect()
  }

  /// Lists the content directly inside one logical directory within a scope; an empty `directory` is the logical root.
  ///
  /// # Errors
  ///
  /// Returns an error when a non-empty `directory` is not a valid X-Ray logical path.
  pub(crate) fn list_children_in(&self, scope: &XrayLookupScope, directory: &str) -> XrfResult<XrayDirectoryListing> {
    let directory: Cow<'_, str> = if directory.is_empty() {
      Cow::Borrowed("")
    } else {
      normalize(directory)?
    };

    let Some(scope) = Self::get_listing_scope(scope, &directory)? else {
      return Ok(XrayDirectoryListing::default());
    };

    let mut listing: XrayDirectoryListing = Default::default();
    let mut directories: HashSet<String> = HashSet::new();

    for entry in self.list_entries_in(&scope) {
      let Some(remainder) = Self::remainder_under(entry.get_logical_path().as_str(), &directory) else {
        continue;
      };

      match remainder.split_once('\\') {
        Some((child, _)) => {
          if directories.insert(child.to_string()) {
            listing.directories.push(child.to_string());
          }
        }
        None => listing.files.push(entry),
      }
    }

    listing.directories.sort();
    listing
      .files
      .sort_by(|a, b| a.get_logical_path().cmp(b.get_logical_path()));

    Ok(listing)
  }

  /// Returns the scope of a listing: the narrower of the scope's own subtree and `directory`, or `None` when they do
  /// not overlap. `directory` must be normalized, and is empty for the logical root.
  fn get_listing_scope(scope: &XrayLookupScope, directory: &str) -> XrfResult<Option<XrayLookupScope>> {
    let Some(prefix) = scope.get_prefix() else {
      return Ok(Some(if directory.is_empty() {
        scope.clone()
      } else {
        scope.clone().with_prefix(directory)?
      }));
    };

    // The scope is already at or below the directory, so its own prefix is the narrower.
    if directory.is_empty() || crate::path::is_component_prefix(prefix, directory) {
      return Ok(Some(scope.clone()));
    }

    if crate::path::is_component_prefix(directory, prefix) {
      return Ok(Some(scope.clone().with_prefix(directory)?));
    }

    Ok(None)
  }

  /// Returns the part of a logical path below `directory`, or `None` when it is not under it.
  fn remainder_under<'a>(logical_path: &'a str, directory: &str) -> Option<&'a str> {
    if directory.is_empty() {
      return Some(logical_path);
    }

    logical_path
      .strip_prefix(directory)
      .and_then(|rest| rest.strip_prefix('\\'))
  }

  /// Lists every entry within a scope, shadowed copies included, ordered by logical path.
  pub(crate) fn list_entries_all_in(&self, scope: &XrayLookupScope) -> Vec<XrayAsset> {
    let mut located: Vec<XrayAsset> = Vec::new();

    self.for_each_copy(scope, |_, _, asset, _| located.push(asset));

    // Stable, so copies of one logical path keep their mount order.
    located.sort_by(|first, second| first.get_logical_path().cmp(second.get_logical_path()));

    located
  }

  /// Visits every copy held by the mounts in scope: each mount's own winner, then the copies the mount hides behind it.
  fn for_each_copy(&self, scope: &XrayLookupScope, mut visit: impl FnMut(&XrayMount, &str, XrayAsset, Option<u64>)) {
    for mount in self.mounts_in(scope) {
      let Some(source_prefix) = mount.to_source_prefix(scope.get_prefix()) else {
        continue;
      };

      // Grouped once per mount instead of looked up per entry; empty for a source that hides nothing.
      let hidden: HashMap<&str, Vec<&XrayShadowedCopy>> = Self::group_hidden(mount.get_source());

      for (source_path, container) in mount.get_source().list_located_entries(source_prefix.as_deref()) {
        let logical_path: Cow<'_, str> = mount.to_listed_logical_path(&source_path);
        let asset: XrayAsset = XrayAsset::new(XrayLogicalPath::from_normalized(logical_path.to_string()), container);

        visit(mount, &source_path, asset, None);

        for copy in hidden.get(source_path.as_str()).into_iter().flatten() {
          // A source names its copies by its own paths, so the mount's base is added.
          let asset: XrayAsset = XrayAsset::new(
            XrayLogicalPath::from_normalized(logical_path.to_string()),
            copy.asset.get_container().clone(),
          );

          visit(mount, &source_path, asset, Some(copy.size));
        }
      }
    }
  }

  /// Groups the copies a source hides by their logical path in that source.
  fn group_hidden(source: &dyn XrayAssetSource) -> HashMap<&str, Vec<&XrayShadowedCopy>> {
    let mut hidden: HashMap<&str, Vec<&XrayShadowedCopy>> = HashMap::new();

    for copy in source.list_shadowed() {
      hidden
        .entry(copy.asset.get_logical_path().as_str())
        .or_default()
        .push(copy);
    }

    hidden
  }

  /// Lists the winning entries within a scope with their sizes, ordered by logical path.
  pub(crate) fn list_mounted_entries_in(&self, scope: &XrayLookupScope) -> Vec<XrayMountedEntry> {
    let mut entries: Vec<XrayMountedEntry> = Vec::new();

    for (asset, size) in self.locate_sized_in(scope) {
      match entries.last() {
        // A copy behind the winner is dropped, because this listing does not report it.
        Some(previous) if previous.get_logical_path() == asset.get_logical_path().as_str() => {}
        _ => entries.push(XrayMountedEntry::new(asset, size)),
      }
    }

    entries
  }

  /// Lists the winning entries within a scope with the sized copies each one hides, ordered by logical path.
  pub(crate) fn list_shadowing_entries_in(&self, scope: &XrayLookupScope) -> Vec<XrayShadowingEntry> {
    let mut entries: Vec<XrayShadowingEntry> = Vec::new();

    for (asset, size) in self.locate_sized_in(scope) {
      match entries.last_mut() {
        Some(previous) if previous.get_logical_path() == asset.get_logical_path().as_str() => {
          previous.shadowed.push(XrayShadowedCopy::new(asset, size));
        }
        _ => entries.push(XrayShadowingEntry::new(asset, size)),
      }
    }

    entries
  }

  /// Lists every copy held by the mounts in scope with its size, ordered by logical path, then mount priority.
  fn locate_sized_in(&self, scope: &XrayLookupScope) -> Vec<(XrayAsset, u64)> {
    let mut located: Vec<(XrayAsset, u64)> = Vec::new();

    self.for_each_copy(scope, |mount, source_path, asset, recorded| {
      let size: u64 = recorded.unwrap_or_else(|| mount.get_source().get_size(source_path).unwrap_or_default());

      located.push((asset, size));
    });

    // Stable, so copies of one logical path keep their mount order and the winner stays first.
    located.sort_by(|first, second| first.0.get_logical_path().cmp(second.0.get_logical_path()));

    located
  }

  /// Resolves an engine reference of one kind within a scope, under that kind's directory and extension.
  ///
  /// # Errors
  ///
  /// Returns an error when `asset_type` has no canonical home, or the reference cannot be normalized as an X-Ray path.
  fn resolve_in(
    &self,
    scope: &XrayLookupScope,
    asset_type: XrayAssetType,
    reference: &str,
  ) -> XrfResult<Option<XrayAsset>> {
    let rules: XrayAssetRules = Self::get_rules_of(asset_type)?;

    self.find_in(
      scope,
      &crate::path::join(rules.directory, &rules.to_logical_path(reference))?,
    )
  }

  /// Resolves every asset of one kind that a reference, possibly a `*` mask, names within a scope.
  ///
  /// # Errors
  ///
  /// Returns an error when the kind has no canonical home, the reference is not a valid X-Ray path, or a mask has more
  /// than one `*`.
  pub(crate) fn resolve_all_in(
    &self,
    scope: &XrayLookupScope,
    asset_type: XrayAssetType,
    reference: &str,
  ) -> XrfResult<Vec<XrayAsset>> {
    if !reference.contains('*') {
      return Ok(self.resolve_in(scope, asset_type, reference)?.into_iter().collect());
    }

    let rules: XrayAssetRules = Self::get_rules_of(asset_type)?;

    let mask: String = crate::path::join(rules.directory, &rules.to_logical_path(reference))?;
    let Some((start, end)) = mask.split_once('*') else {
      return Ok(Vec::new());
    };

    if end.contains('*') {
      return Err(XrfError::invalid("X-Ray asset mask must contain exactly one '*'"));
    }

    Ok(
      self
        .list_entries_in(&scope.clone().with_prefix(rules.directory)?)
        .into_iter()
        .filter(|entry| {
          let path: &str = entry.get_logical_path().as_str();

          path.starts_with(start) && path.ends_with(end)
        })
        .collect(),
    )
  }

  /// Returns the resolution rules of a kind.
  ///
  /// # Errors
  ///
  /// Returns an error naming the kind when it has no canonical home.
  pub(crate) fn get_rules_of(asset_type: XrayAssetType) -> XrfResult<XrayAssetRules> {
    asset_type.get_rules().ok_or_else(|| {
      XrfError::invalid(format!(
        "asset kind {asset_type:?} has no single directory to resolve under"
      ))
    })
  }

  /// Returns whether a logical path is inside the scope's subtree.
  fn is_within_prefix(scope: &XrayLookupScope, logical_path: &str) -> bool {
    scope
      .get_prefix()
      .is_none_or(|prefix| crate::path::is_component_prefix(logical_path, prefix))
  }

  /// Finds the highest-priority mount in scope holding a logical path, with the path in that mount's source.
  pub(crate) fn get_winner_in_scope<'a>(
    &self,
    scope: &XrayLookupScope,
    logical_path: &'a str,
  ) -> Option<(&XrayMount, &'a str)> {
    if !Self::is_within_prefix(scope, logical_path) {
      return None;
    }

    self.mounts_in(scope).find_map(|mount| {
      mount
        .to_source_path(logical_path)
        .filter(|source_path| mount.get_source().contains(source_path))
        .map(|source_path| (mount, source_path))
    })
  }

  /// Creates the asset of a mount's copy, or returns `None` when the mount does not hold the source path.
  fn locate_at(mount: &XrayMount, logical_path: &str, source_path: &str) -> Option<XrayAsset> {
    let container: XrayAssetContainer = mount.get_source().locate(source_path)?;

    Some(XrayAsset::new(
      XrayLogicalPath::from_normalized(logical_path.to_string()),
      container,
    ))
  }
}
