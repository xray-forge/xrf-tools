use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};

use tauri::ipc::Channel;
use xrf_collections::BTreeMap;
use xrf_engine_target::{XrayEngineDetector, XrayEngineResolution};
use xrf_error::XrfResult;
use xrf_fs::{StagedFile, format_path};
use xrf_vfs::{
  XrayAssetType, XrayCachePolicy, XrayCacheStats, XrayChangeSet, XrayDiskReading, XrayInputRecord, XrayRevision,
  XrayRoots, XraySearch, XrayTransaction, XrayVfs, XrayVfsHost,
};

use crate::assets::change::{AssetChangeOrder, AssetChangeTicket};
use crate::assets::{AssetChangeEvent, AssetChangeSubscriber, AssetFanOut, FileStamp};
use crate::session::{SessionChange, SessionSubscriber};
use crate::tauri_result::TauriResult;

/// Ticket of a published change, with the snapshot it published.
type AssetPublished = (AssetChangeTicket, Arc<XrayVfs>);

/// Application's VFS host, which every asset read searches through.
///
/// A commit moves every followed session to the new snapshot, then notifies the subscribers and the listening pages.
#[derive(Clone)]
pub struct AssetMountState {
  host: Arc<XrayVfsHost>,
  /// Sessions a commit moves to the next snapshot.
  session_subscribers: Arc<RwLock<Vec<Arc<dyn SessionSubscriber>>>>,
  /// Backend subscribers notified of every commit.
  subscribers: Arc<RwLock<Vec<Arc<dyn AssetChangeSubscriber>>>>,
  /// Channels of the pages notified of every commit; a closed one is dropped at the next send.
  listeners: Arc<Mutex<Vec<Channel<AssetChangeEvent>>>>,
  /// Delivery order of change events, the same as their publication order.
  ///
  /// No lock is held while sessions move or subscribers run, because a derivation on the worker pool may take a job
  /// that commits or announces.
  order: Arc<AssetChangeOrder>,
}

impl Default for AssetMountState {
  fn default() -> Self {
    Self::new()
  }
}

impl AssetMountState {
  /// Budget of the parsed cache over every snapshot, in source bytes; past it, entries no reader holds are dropped.
  ///
  /// It is about twice the measured steady size of one session, 30.3 MiB in 1,433 entries.
  const CACHE_BUDGET: u64 = 64 * 1024 * 1024;

  /// Creates an empty host with the application's cache policy and no followers.
  pub fn new() -> Self {
    Self {
      host: Arc::new(XrayVfsHost::new(XrayVfs::new().with_cache_policy(Self::cache_policy()))),
      session_subscribers: Arc::new(RwLock::new(Vec::new())),
      subscribers: Arc::new(RwLock::new(Vec::new())),
      listeners: Arc::new(Mutex::new(Vec::new())),
      order: Arc::default(),
    }
  }

  /// Returns the policy that caches configs, models and texture descriptors. Textures are left out: they are large, and
  /// the renderer keeps its own.
  fn cache_policy() -> XrayCachePolicy {
    XrayCachePolicy::configs()
      .with(XrayAssetType::Ogf)
      .with(XrayAssetType::Thm)
      .with_budget(Self::CACHE_BUDGET)
  }

  /// Returns the VFS host for readers that only search.
  pub fn get_host(&self) -> &Arc<XrayVfsHost> {
    &self.host
  }

  /// Returns the newest snapshot, the one a new search reads.
  pub fn get_vfs(&self) -> Arc<XrayVfs> {
    self.host.get_vfs()
  }

  /// Returns a search over the roots of `spec`, mounting those not mounted yet.
  ///
  /// A source that failed to open earlier is not tried again; use [`Self::search_fresh`] for that.
  pub fn search(&self, spec: &XrayRoots) -> TauriResult<XraySearch> {
    self.host.search(spec).map_err(|error| error.to_string())
  }

  /// Returns a search over the roots of `spec`, planned again from disk, for a user opening them.
  ///
  /// It retries every source that failed to open, such as a volume locked by a running game. It also finds the loose
  /// files of the roots created, deleted or, where retained, modified outside the editor, and reports them as a commit
  /// does.
  pub fn search_fresh(&self, spec: &XrayRoots) -> TauriResult<XraySearch> {
    // todo: Run this check for the open roots when the editor window regains focus too, at most once in a few seconds,
    //  so open pages follow a file changed outside without being opened again. First check that no editor loses unsaved
    //  edits to it, and time the walk on Windows.
    let known: Arc<XrayVfs> = self.get_vfs();
    let opened: XraySearch = self.host.search_fresh(spec)?;
    // Read before `publish`, whose lock must not wait on the pool.
    let reading: XrayDiskReading = self.host.read_again(&known, &opened);
    let (changes, published) = self.publish(|host| host.apply_changed_on_disk(&opened, reading))?;

    let search: XraySearch = match published {
      None => opened,
      Some(published) => {
        log::info!(
          "Took {} file(s) changed on disk outside the editor, at {:?}",
          changes.get_changes().len(),
          changes.get_revision()
        );

        self.fan_out(published, changes.get_revision());

        // The plan is settled by now, so this is the published snapshot or a newer one.
        self.search(spec)?
      }
    };
    let stats: XrayCacheStats = search.get_vfs().get_cache_stats();

    // Logged once per user open, to judge the cache budget by.
    log::info!(
      "Asset cache holds {} entries, {:.1} MiB ({} hits, {} misses, {} refused)",
      stats.entries,
      stats.bytes as f64 / (1024.0 * 1024.0),
      stats.hits,
      stats.misses,
      stats.refused
    );

    Ok(search)
  }

  /// Detects the engine `roots` target, mounting them only when their installation layout does not tell.
  pub fn detect_engine(&self, roots: &XrayRoots) -> XrayEngineResolution {
    XrayEngineDetector::detect(roots, |logical_path| {
      let search: XraySearch = self
        .search(roots)
        .map_err(|error| log::warn!("Engine detection read no data of {}: {error}", roots.describe()))
        .ok()?;

      search.read(logical_path).ok()
    })
  }

  /// Returns a search over every writable loose mount, for writers that name files by disk path. No snapshot reads a
  /// file it does not hold.
  pub fn search_writable(&self) -> XraySearch {
    self.host.search_writable()
  }

  /// Writes a transaction's files, all or none, publishes the new snapshot and returns the changes.
  ///
  /// Followed sessions move before this returns, so a caller reads what it committed. A session with a deferred
  /// derivation is reported `Deriving`, and its result is announced later.
  ///
  /// Subscribers and then pages are notified before this returns too, unless an earlier change is still being
  /// delivered; its thread then delivers this one.
  pub fn commit(&self, transaction: &XrayTransaction) -> TauriResult<XrayChangeSet> {
    let (changes, published) = self.publish(|host| host.commit(transaction))?;

    // todo: Record the transaction in an undo history of its session scope, with the content it replaced. Cap the
    // history by total bytes, dropping the oldest, and drop it when `SessionScopes` releases the scope. Undo and redo
    // then commit here as separate transactions.

    if let Some(published) = published {
      self.fan_out(published, changes.get_revision());
    }

    Ok(changes)
  }

  /// Publishes staged files and returns every written one, mounted ones first, as
  /// [`crate::assets::AssetWrites::publish`] describes.
  ///
  /// Files in a writable loose mount go as one commit, refused when `expected` inputs changed or a file of `unchanged`
  /// no longer carries its stamp. Files outside every mount are then renamed one by one.
  ///
  /// # Errors
  ///
  /// Returns an error, writing no mounted file, when the commit is refused or fails; a file outside the mounts that
  /// cannot be moved is reported and stops the remaining ones.
  pub(crate) fn write_files(
    &self,
    files: Vec<StagedFile>,
    expected: Option<&XrayInputRecord>,
    unchanged: &BTreeMap<PathBuf, Option<FileStamp>>,
  ) -> TauriResult<Vec<PathBuf>> {
    let search: XraySearch = self.search_writable();
    let (mounted, loose): (Vec<StagedFile>, Vec<StagedFile>) =
      files.into_iter().partition(|file| search.holds_file(file.get_target()));
    let mut written: Vec<PathBuf> = mounted.iter().map(|file| file.get_target().to_path_buf()).collect();

    if mounted.is_empty() {
      // With no commit to check the stamps, check them just before the moves.
      for (path, stamp) in unchanged {
        FileStamp::check_unchanged(path, *stamp)?;
      }
    } else {
      let transaction: XrayTransaction = unchanged.iter().fold(
        mounted
          .into_iter()
          .fold(XrayTransaction::new(&search), XrayTransaction::with_staged_file_write),
        |transaction, (path, stamp)| transaction.with_unchanged_file(path, stamp.map(FileStamp::to_vfs)),
      );

      self.commit(&match expected {
        Some(expected) => transaction.with_expected(expected),
        None => transaction,
      })?;
    }

    for file in loose {
      let target: PathBuf = file.get_target().to_path_buf();

      file
        .publish()
        .map_err(|error| format!("Cannot write '{}': {error}", format_path(&target)))?;
      written.push(target);
    }

    Ok(written)
  }

  /// Runs a change through the host and, when it moved the project revision, returns its ticket with the published
  /// snapshot.
  fn publish(
    &self,
    change: impl FnOnce(&XrayVfsHost) -> XrfResult<XrayChangeSet>,
  ) -> TauriResult<(XrayChangeSet, Option<AssetPublished>)> {
    let ((changes, vfs), ticket) = self.order.issue(|| {
      let changes: XrayChangeSet = change(&self.host)?;
      // Every change takes the order's lock, so nothing newer has been published yet.
      let vfs: Arc<XrayVfs> = self.host.get_vfs();
      // The project revision moves only when something was written.
      let is_changed: bool = !changes.get_changes().is_empty();

      XrfResult::Ok(((changes, vfs), is_changed))
    })?;

    Ok((changes, ticket.map(|ticket| (ticket, vfs))))
  }

  /// Moves every followed session to the published snapshot, then delivers the change event in its turn.
  fn fan_out(&self, (ticket, vfs): AssetPublished, revision: XrayRevision) {
    let fan_out: AssetFanOut = AssetFanOut::new(vfs);
    let sessions: Vec<SessionChange> = self.move_sessions(&fan_out);

    self.deliver(ticket, AssetChangeEvent { revision, sessions }, fan_out);
  }

  /// Notifies subscribers and pages of `sessions` moved by a derivation that finished after its commit, at the current
  /// project revision, then runs the work deferred on `fan_out`.
  pub(crate) fn announce_sessions(&self, sessions: Vec<SessionChange>, fan_out: AssetFanOut) {
    let ticket: AssetChangeTicket = self.order.issue_next();
    let event: AssetChangeEvent = AssetChangeEvent {
      revision: self.get_vfs().get_revision(),
      sessions,
    };

    self.deliver(ticket, event, fan_out);
  }

  /// Moves `subscriber` to the newest snapshot and announces the result.
  ///
  /// An open that published after a change it did not read needs this, because that change's fan-out did not see it.
  pub(crate) fn catch_up(&self, subscriber: &dyn SessionSubscriber) {
    let fan_out: AssetFanOut = AssetFanOut::new(self.get_vfs());
    let changes: Vec<SessionChange> = subscriber.follow_in(self, &fan_out);

    if changes.is_empty() {
      for start in fan_out.into_starts() {
        start();
      }
    } else {
      self.announce_sessions(changes, fan_out);
    }
  }

  /// Notifies every subscriber and then every page of `event`, then runs the work deferred on `fan_out`, all in the
  /// turn of `ticket`. A subscriber that panics is logged and skipped.
  fn deliver(&self, ticket: AssetChangeTicket, event: AssetChangeEvent, fan_out: AssetFanOut) {
    let state: Self = self.clone();

    ticket.deliver(move || {
      // Copied out, so no subscriber runs under the subscribers' lock.
      let subscribers: Vec<Arc<dyn AssetChangeSubscriber>> =
        state.subscribers.read().unwrap_or_else(PoisonError::into_inner).clone();

      for subscriber in &subscribers {
        if panic::catch_unwind(AssertUnwindSafe(|| subscriber.take_change(&state, &event))).is_err() {
          log::error!("A subscriber panicked hearing the change at {:?}", event.revision);
        }
      }

      state.announce(event);

      for start in fan_out.into_starts() {
        start();
      }
    });
  }

  /// Moves `session` to the new snapshot on every later commit.
  pub(crate) fn add_session_subscriber(&self, session: impl SessionSubscriber + 'static) {
    self
      .session_subscribers
      .write()
      .unwrap_or_else(PoisonError::into_inner)
      .push(Arc::new(session));
  }

  /// Notifies `subscriber` of every later commit, in the backend.
  pub fn add_subscriber(&self, subscriber: impl AssetChangeSubscriber + 'static) {
    self
      .subscribers
      .write()
      .unwrap_or_else(PoisonError::into_inner)
      .push(Arc::new(subscriber));
  }

  /// Notifies `channel` of every later commit, until its page closes.
  pub(crate) fn listen(&self, channel: Channel<AssetChangeEvent>) {
    self.lock_listeners().push(channel);
  }

  /// Moves each followed session to the snapshot of `fan_out` and returns the changes.
  fn move_sessions(&self, fan_out: &AssetFanOut) -> Vec<SessionChange> {
    // Copied out, so no derivation runs under the subscribers' lock.
    let session_subscribers: Vec<Arc<dyn SessionSubscriber>> = self
      .session_subscribers
      .read()
      .unwrap_or_else(PoisonError::into_inner)
      .clone();

    session_subscribers
      .iter()
      .flat_map(|subscriber| subscriber.follow_in(self, fan_out))
      .collect()
  }

  /// Sends `event` to every listening page and drops the channels of closed ones.
  fn announce(&self, event: AssetChangeEvent) {
    self
      .lock_listeners()
      .retain(|channel| match channel.send(event.clone()) {
        Ok(()) => true,
        Err(error) => {
          log::debug!("Dropped a change listener: {error}");

          false
        }
      });
  }

  /// Locks the listeners, ignoring poison: the channels stay valid after a panic, and refusing to send would leave
  /// every page outdated.
  fn lock_listeners(&self) -> MutexGuard<'_, Vec<Channel<AssetChangeEvent>>> {
    self.listeners.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
