use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LockResult, Mutex, MutexGuard, RwLock};

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};

use crate::change::{XrayChange, XrayChangeSet, XrayDiskReading, XrayTransaction, XrayWalkedMount};
use crate::mount::{XrayMountId, XrayMountMode, XrayMountPlan, XrayOpenedSources, XrayRoots};
use crate::search::{XrayLookupScope, XraySearch, XraySearchPath, XraySearchPlan};
use crate::source::XrayUnlistedSource;
use crate::vfs::{XrayHostOpening, XrayVfs};

/// Owner of the current VFS snapshot, through which every mount and commit goes.
///
/// One snapshot serves the whole process, so each root is indexed once however many requests name it. Callers get a
/// search over the roots they asked for, so a lookup cannot span unrelated roots.
///
/// Mounting is copy-on-write: a search reads an immutable snapshot under no lock, while a mount forks the newest
/// snapshot, mounts into the fork and publishes it. Neither waits for the other, and a search does not see mounts
/// published after its snapshot was taken. Forks share the retained assets.
///
/// Sources are opened in parallel on the caller's pool before the mount lock is taken, so call a search under no lock
/// that a job of the pool may want. Interrupted commits are settled only under the mount lock, where sources are opened
/// again if files changed meanwhile.
#[derive(Debug)]
pub struct XrayVfsHost {
  /// Newest snapshot, locked only while it is read out or replaced.
  current: RwLock<Arc<XrayVfs>>,
  /// Held while a mount publishes and for the whole of a change, so neither publishes a fork missing the other's work.
  /// Nothing under it may use the pool, whose workers may be waiting for it.
  mounting: Mutex<()>,
  /// Number of runs under the mount lock that may have created or deleted files, counted as each ends, published or
  /// not. A tree walked during such a run may be stale.
  disk_changes: AtomicU64,
  /// Search plans by roots, planned once and again only by [`Self::search_fresh`].
  plans: Mutex<HashMap<XrayRoots, Arc<XraySearchPlan>>>,
  is_poison_reported: AtomicBool,
}

impl XrayVfsHost {
  /// Creates a host with `vfs` as its first snapshot, whose cache policy and read trace every later one shares.
  pub fn new(vfs: XrayVfs) -> Self {
    Self {
      current: RwLock::new(Arc::new(vfs)),
      mounting: Mutex::new(()),
      disk_changes: AtomicU64::new(0),
      plans: Mutex::new(HashMap::new()),
      is_poison_reported: AtomicBool::new(false),
    }
  }

  /// Returns the newest snapshot, which never changes while it is held.
  pub fn get_vfs(&self) -> Arc<XrayVfs> {
    self.recover(self.current.read()).clone()
  }

  /// Returns a search over `roots`, mounting what is not mounted yet. A source that failed to open before is not tried
  /// again, so ordinary reads do not pay for a broken volume.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be planned, or a plan cannot be applied.
  pub fn search(&self, roots: &XrayRoots) -> XrfResult<XraySearch> {
    let plan: Arc<XraySearchPlan> = self.plan(roots)?;
    let (vfs, search_paths): (Arc<XrayVfs>, Vec<XraySearchPath>) = self.mount(&plan, false)?;

    // todo: Prepend open editor buffers as an in-memory search path of their own, read before every file on disk, which
    // a save's transaction skips when it places its writes, so unsaved text is what every reader sees.
    Ok(XraySearch::new(vfs).with_search_paths(search_paths))
  }

  /// Returns a search as [`Self::search`] does, but plans the roots from disk again and retries every source that
  /// failed to open, such as a volume that was locked. For a user opening the roots.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::search`] does.
  pub fn search_fresh(&self, roots: &XrayRoots) -> XrfResult<XraySearch> {
    self.plans().remove(roots);

    let plan: Arc<XraySearchPlan> = self.plan(roots)?;
    let (vfs, search_paths): (Arc<XrayVfs>, Vec<XraySearchPath>) = self.mount(&plan, true)?;

    Ok(XraySearch::new(vfs).with_search_paths(search_paths))
  }

  /// Mounts the directory `root` without walking it, unless it is mounted already. Later searches that name it by
  /// [`XrayMountMode::Directory`] find its files, but list none and write none.
  ///
  /// It is for a directory that is no game tree, which may hold any number of other files.
  ///
  /// # Errors
  ///
  /// Returns an error when the mount cannot be planned.
  pub fn mount_unlisted(&self, root: &Path) -> XrfResult {
    let plan: XrayMountPlan = XrayMountMode::Directory.plan(root)?;
    let _mounting: MutexGuard<'_, ()> = self.recover(self.mounting.lock());
    let mut fork: XrayVfs = self.get_vfs().fork();

    for planned in plan.get_mounts() {
      if fork.planned_mount(planned).is_none() {
        let id: XrayMountId = fork.mount(&planned.base, Box::new(XrayUnlistedSource::new(&planned.path)))?;

        fork.record_planned(planned, id);
      }
    }

    *self.recover(self.current.write()) = Arc::new(fork);

    Ok(())
  }

  /// Returns a search over every writable loose mount of the newest snapshot in mount order, for writes that name host
  /// files ([`XrayTransaction::with_file_write`]).
  pub fn search_writable(&self) -> XraySearch {
    XraySearch::new(self.get_vfs()).with_search_path("writable", XrayLookupScope::writable())
  }

  /// Reads again from disk the writable loose mounts `search` reaches, for [`Self::apply_changed_on_disk`]. Only mounts
  /// that `known` holds are read, because a newer one was read as it was mounted.
  ///
  /// It reads on the caller's pool, so call it under no lock that a job of the pool may want.
  pub fn read_again(&self, known: &XrayVfs, search: &XraySearch) -> XrayDiskReading {
    xrf_profiler::scope!("vfs read mounts again");

    let disk_changes: u64 = self.disk_changes.load(Ordering::Acquire);
    let current: Arc<XrayVfs> = self.get_vfs();
    let mounts: Vec<XrayMountId> = current.list_known_writable(known, &Self::list_scopes(search));

    XrayDiskReading {
      disk_changes,
      walked: current.read_mounts_again(&mounts, true),
      mounts,
    }
  }

  /// Applies a change for each loose file of `reading` created or deleted on disk behind this host, and for each
  /// retained one modified or deleted in the mounts `search` reaches, and publishes the new snapshot. Without changes
  /// nothing is published.
  ///
  /// The check runs under the mount lock, so two calls at once apply one change once. There the mounts are read once
  /// more when this host changed files after `reading`.
  ///
  /// # Errors
  ///
  /// Returns an error as [`XrayVfs::apply`] does, with nothing in the host changed.
  pub fn apply_changed_on_disk(&self, search: &XraySearch, reading: XrayDiskReading) -> XrfResult<XrayChangeSet> {
    let _mounting: MutexGuard<'_, ()> = self.recover(self.mounting.lock());
    let current: Arc<XrayVfs> = self.get_vfs();
    let walked: Vec<XrayWalkedMount> = if reading.disk_changes == self.disk_changes.load(Ordering::Acquire) {
      reading.walked
    } else {
      current.read_mounts_again(&reading.mounts, false)
    };
    let changes: Vec<XrayChange> = current.list_changed_on_disk(&Self::list_scopes(search), &walked);

    if changes.is_empty() {
      return Ok(XrayChangeSet::new(current.get_revision(), changes));
    }

    // A file modified in place is not counted, since an index already holds it.
    if changes.iter().any(XrayChange::is_structural) {
      self.disk_changes.fetch_add(1, Ordering::AcqRel);
    }

    let (next, changes): (XrayVfs, XrayChangeSet) = current.with_walked(walked).apply(changes)?;

    *self.recover(self.current.write()) = Arc::new(next);

    Ok(changes)
  }

  /// Returns the scopes of a search's paths, in order.
  fn list_scopes(search: &XraySearch) -> Vec<XrayLookupScope> {
    search
      .get_search_paths()
      .iter()
      .map(|search_path| search_path.get_scope().clone())
      .collect()
  }

  /// Commits a transaction against the newest snapshot, publishes the new one and returns the changes. Runs under the
  /// mount lock.
  ///
  /// # Errors
  ///
  /// Returns an error as [`XrayVfs::commit`] does, with nothing on disk or in the host changed.
  pub fn commit(&self, transaction: &XrayTransaction) -> XrfResult<XrayChangeSet> {
    self.change(|current| current.commit(transaction))
  }

  /// Applies changes already on disk to the newest snapshot, as [`XrayVfs::apply`] does, and publishes the new one.
  ///
  /// # Errors
  ///
  /// Returns an error as [`XrayVfs::apply`] does, with nothing in the host changed.
  pub fn apply(&self, changes: Vec<XrayChange>) -> XrfResult<XrayChangeSet> {
    self.change(|current| current.apply(changes))
  }

  /// Runs a change against the newest snapshot under the mount lock and publishes the snapshot it returns.
  fn change(&self, change: impl FnOnce(&XrayVfs) -> XrfResult<(XrayVfs, XrayChangeSet)>) -> XrfResult<XrayChangeSet> {
    let _mounting: MutexGuard<'_, ()> = self.recover(self.mounting.lock());
    let changed: XrfResult<(XrayVfs, XrayChangeSet)> = change(&self.get_vfs());

    self.disk_changes.fetch_add(1, Ordering::AcqRel);

    let (next, changes): (XrayVfs, XrayChangeSet) = changed?;

    *self.recover(self.current.write()) = Arc::new(next);

    Ok(changes)
  }

  /// Returns the search plan of `roots`, planned from disk only the first time.
  fn plan(&self, roots: &XrayRoots) -> XrfResult<Arc<XraySearchPlan>> {
    if let Some(plan) = self.plans().get(roots) {
      return Ok(Arc::clone(plan));
    }

    let plan: Arc<XraySearchPlan> = Arc::new(
      roots
        .to_search_plan()
        .map_err(|error| XrfError::invalid(format!("Failed to plan the asset roots: {error}")))?,
    );

    Ok(Arc::clone(self.plans().entry(roots.clone()).or_insert(plan)))
  }

  /// Returns the snapshot and search paths of a plan: the newest snapshot when it settles every source, else a fork
  /// with the rest mounted. `is_retrying` tries recorded failures again.
  fn mount(&self, plan: &XraySearchPlan, is_retrying: bool) -> XrfResult<(Arc<XrayVfs>, Vec<XraySearchPath>)> {
    if let Some(found) = Self::find_settled(&self.get_vfs(), plan, is_retrying) {
      return Ok(found);
    }

    xrf_profiler::scope!("vfs mount");

    self.mount_opened(plan, self.open(plan, is_retrying), is_retrying)
  }

  /// Opens the plan's sources that the newest snapshot lacks, under no lock. Concurrent opens of the same roots each
  /// open them, because waiting for another worker of the pool could deadlock.
  pub(super) fn open(&self, plan: &XraySearchPlan, is_retrying: bool) -> XrayHostOpening {
    xrf_profiler::scope!("vfs open sources");

    let disk_changes: u64 = self.disk_changes.load(Ordering::Acquire);
    let mut view: XrayVfs = self.get_vfs().fork();

    if is_retrying {
      plan.forget_skipped_in(&mut view);
    }

    XrayHostOpening {
      disk_changes,
      sources: plan.open_sources(&view),
    }
  }

  /// Mounts and publishes the sources [`Self::open`] opened, unless the plan was settled meanwhile.
  pub(super) fn mount_opened(
    &self,
    plan: &XraySearchPlan,
    opening: XrayHostOpening,
    is_retrying: bool,
  ) -> XrfResult<(Arc<XrayVfs>, Vec<XraySearchPath>)> {
    let _mounting: MutexGuard<'_, ()> = {
      xrf_profiler::scope!("vfs mount lock wait");

      self.recover(self.mounting.lock())
    };
    // Another mount may have settled the plan while this one opened its sources and waited for the lock.
    let current: Arc<XrayVfs> = self.get_vfs();

    if let Some(found) = Self::find_settled(&current, plan, is_retrying) {
      return Ok(found);
    }

    let mut fork: XrayVfs = current.fork();

    // Only this plan's failures; those of other plans stay settled.
    if is_retrying {
      plan.forget_skipped_in(&mut fork);
    }

    let sources: XrayOpenedSources = if opening.disk_changes == self.disk_changes.load(Ordering::Acquire) {
      opening.sources
    } else {
      log::debug!("Opening the asset roots again, as files changed while they were opened");

      XrayOpenedSources::default()
    };
    let is_whole: bool = sources.is_whole();
    let mounted: XrfResult<Vec<XraySearchPath>> = plan.mount_opened(&mut fork, sources);

    // A source opened here may have had an interrupted commit settled in it.
    if !is_whole {
      self.disk_changes.fetch_add(1, Ordering::AcqRel);
    }

    let search_paths: Vec<XraySearchPath> =
      mounted.map_err(|error| XrfError::invalid(format!("Failed to mount the asset roots: {error}")))?;
    let published: Arc<XrayVfs> = Arc::new(fork);

    *self.recover(self.current.write()) = Arc::clone(&published);

    Ok((published, search_paths))
  }

  /// Returns the search paths of a plan when `vfs` settles every source it names; for a retry, none may be settled by a
  /// failure.
  fn find_settled(
    vfs: &Arc<XrayVfs>,
    plan: &XraySearchPlan,
    is_retrying: bool,
  ) -> Option<(Arc<XrayVfs>, Vec<XraySearchPath>)> {
    plan
      .find_mounted(vfs)
      .filter(|_| !is_retrying || !plan.has_failed_in(vfs))
      .map(|search_paths| (Arc::clone(vfs), search_paths))
  }

  fn plans(&self) -> MutexGuard<'_, HashMap<XrayRoots, Arc<XraySearchPlan>>> {
    self.recover(self.plans.lock())
  }

  /// Takes the guard of a poisoned lock, which is safe because a guarded value is only ever replaced whole.
  fn recover<G>(&self, result: LockResult<G>) -> G {
    result.unwrap_or_else(|error| {
      if !self.is_poison_reported.swap(true, Ordering::Relaxed) {
        log::warn!("Recovering the VFS host after a panic while it was held");
      }

      error.into_inner()
    })
  }
}

impl Default for XrayVfsHost {
  fn default() -> Self {
    Self::new(XrayVfs::new())
  }
}
