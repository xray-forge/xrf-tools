use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Instant;

use xrf_job::parallel::ThreadPool;
use xrf_vfs::{XrayInputRecord, XrayRevision, XrayVfs};

use crate::assets::{AssetFanOut, AssetMountState};
use crate::session::opening::{SessionDerivation, SessionDerive, SessionState};
use crate::session::{
  SessionCarriedParts, SessionChange, SessionDerived, SessionId, SessionParts, SessionRootChange, SessionSnapshot,
};
use crate::tauri_result::TauriResult;

/// Slot of one handle in [`crate::session::Sessions`]. It publishes snapshots atomically and keeps the last one while a
/// replacement is pending.
pub(crate) struct Session<T> {
  name: &'static str,
  state: Arc<Mutex<SessionState<T>>>,
  derivation: Option<SessionDerivation<T>>,
  /// Parts a view is built from; the view is renewed when one goes stale.
  view_parts: &'static [&'static str],
}

impl<T> Clone for Session<T> {
  fn clone(&self) -> Self {
    Self {
      name: self.name,
      state: Arc::clone(&self.state),
      derivation: self.derivation.clone(),
      view_parts: self.view_parts,
    }
  }
}

impl<T> Session<T> {
  /// Creates an empty slot, called `name` in messages, without a derivation or view parts.
  pub(crate) fn new(name: &'static str) -> Self {
    Self {
      name,
      state: Self::empty(),
      derivation: None,
      view_parts: &[],
    }
  }

  /// Creates an empty session with this one's name, derivation and view parts.
  pub(crate) fn fresh(&self) -> Self {
    Self {
      name: self.name,
      state: Self::empty(),
      derivation: self.derivation.clone(),
      view_parts: self.view_parts,
    }
  }

  fn empty() -> Arc<Mutex<SessionState<T>>> {
    Arc::new(Mutex::new(SessionState {
      opening: None,
      reservations: 0,
      opened: None,
      deriving: None,
      stale: Weak::new(),
    }))
  }

  /// Sets a derivation that runs inside the commit that changed the value's inputs. Without one, the old value is kept
  /// and reported stale.
  pub(crate) fn with_derivation(
    mut self,
    derive: impl Fn(&SessionSnapshot<T>, &AssetMountState) -> TauriResult<SessionDerived<T>> + Send + Sync + 'static,
  ) -> Self {
    self.derivation = Some(SessionDerivation::Inline(Arc::new(derive)));

    self
  }

  /// Sets a derivation that runs on `pool`, without delaying the commit.
  ///
  /// The commit reports the session `Deriving`. The result is later announced as `Derived` or `Failed`, unless an open,
  /// a close or another change was published meanwhile.
  pub(crate) fn with_deferred_derivation(
    mut self,
    pool: Arc<ThreadPool>,
    derive: impl Fn(&SessionSnapshot<T>, &AssetMountState) -> TauriResult<SessionDerived<T>> + Send + Sync + 'static,
  ) -> Self {
    self.derivation = Some(SessionDerivation::Deferred {
      derive: Arc::new(derive),
      pool,
    });

    self
  }

  /// Sets the parts a view is built from. When one goes stale, the change reports `SessionChange::is_view_renewed` even
  /// though the value was kept.
  pub(crate) fn with_view_parts(mut self, parts: &'static [&'static str]) -> Self {
    self.view_parts = parts;

    self
  }

  /// Reserves the next publication for `id` and returns the reservation's token. The committed snapshot stays readable.
  pub(crate) fn begin_open(&self, id: SessionId) -> u64 {
    let mut state: MutexGuard<'_, SessionState<T>> = self.lock();

    state.reservations += 1;
    state.opening = Some((id, state.reservations));

    state.reservations
  }

  /// Releases the reservation `token`, keeping the committed snapshot and any later reservation.
  pub(crate) fn give_up_open(&self, id: SessionId, token: u64) {
    let mut state: MutexGuard<'_, SessionState<T>> = self.lock();

    if state.opening == Some((id, token)) {
      state.opening = None;
    }
  }

  #[cfg(test)]
  pub(crate) fn is_opening(&self) -> bool {
    self.lock().opening.is_some()
  }

  #[cfg(test)]
  pub(crate) fn commit_open(&self, id: SessionId, value: T) -> TauriResult<Arc<SessionSnapshot<T>>> {
    self.commit_open_with(
      id,
      value,
      XrayRevision::MOUNTED,
      XrayInputRecord::new(),
      SessionParts::new(),
    )
  }

  /// Publishes the value of the newest opening, at the `revision` of the search it read, with the `inputs` it was
  /// derived from and the `parts` it read.
  ///
  /// # Errors
  ///
  /// Returns an error when the opening was closed or replaced meanwhile.
  pub(crate) fn commit_open_with(
    &self,
    id: SessionId,
    value: T,
    revision: XrayRevision,
    inputs: XrayInputRecord,
    parts: SessionParts,
  ) -> TauriResult<Arc<SessionSnapshot<T>>> {
    let opened: Arc<SessionSnapshot<T>> = Arc::new(SessionSnapshot {
      revision,
      inputs,
      parts,
      ..SessionSnapshot::new(id, value)
    });

    let mut state: MutexGuard<'_, SessionState<T>> = self.lock();

    if state.opening.map(|(opening, _)| opening) != Some(id) {
      return Err(self.superseded());
    }

    let previous: Option<Arc<SessionSnapshot<T>>> = state.opened.replace(Arc::clone(&opened));

    state.opening = None;

    drop(state);
    drop(previous);

    Ok(opened)
  }

  /// Returns the session's name in messages.
  pub(crate) fn get_name(&self) -> &'static str {
    self.name
  }

  /// Returns the error for committing an opening that was closed or replaced meanwhile.
  fn superseded(&self) -> String {
    format!("The {} opening was closed or replaced while it opened", self.name)
  }

  /// Returns the committed snapshot, if any.
  pub(crate) fn get(&self) -> Option<Arc<SessionSnapshot<T>>> {
    self.lock().opened.clone()
  }

  /// Returns the committed snapshot when it belongs to `id`, or an error.
  pub(crate) fn require(&self, id: SessionId) -> TauriResult<Arc<SessionSnapshot<T>>> {
    self
      .get()
      .filter(|opened| opened.session_id == id)
      .ok_or_else(|| format!("The {} session has changed or is closed", self.name))
  }

  #[cfg(test)]
  pub(crate) fn close(&self, ids: &[SessionId]) {
    drop(self.detach(ids));
  }

  /// Removes the opening and the snapshot that belong to `ids`, and returns the snapshot so the caller can drop a large
  /// value on a pool.
  pub(crate) fn detach(&self, ids: &[SessionId]) -> Option<Arc<SessionSnapshot<T>>> {
    let mut state: MutexGuard<'_, SessionState<T>> = self.lock();

    if state.opening.is_some_and(|(id, _)| ids.contains(&id)) {
      state.opening = None;
    }

    if state
      .opened
      .as_ref()
      .is_some_and(|opened| ids.contains(&opened.session_id))
    {
      state.opened.take()
    } else {
      None
    }
  }

  /// Clears the running derivation when it is the one of `current`.
  fn end_deriving(state: &mut SessionState<T>, current: &Arc<SessionSnapshot<T>>) {
    if state
      .deriving
      .as_ref()
      .is_some_and(|deriving| Arc::ptr_eq(deriving, current))
    {
      state.deriving = None;
    }
  }

  /// Locks the state, ignoring poison: every change replaces a field whole, so a panic leaves the state usable.
  fn lock(&self) -> MutexGuard<'_, SessionState<T>> {
    self.state.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl<T: Send + Sync + 'static> Session<T> {
  /// Moves the session to the current revision of `assets` and runs its deferred work at once.
  #[cfg(test)]
  pub(crate) fn follow(&self, assets: &AssetMountState) -> Option<SessionChange> {
    let fan_out: AssetFanOut = AssetFanOut::new(assets.get_vfs());
    let change: Option<SessionChange> = self.follow_in(assets, &fan_out);

    for start in fan_out.into_starts() {
      start();
    }

    change
  }

  /// Returns `opened`, or the session's current snapshot after applying a change published since its search was taken.
  ///
  /// That change's fan-out did not see the opening, so the result is announced here.
  pub(crate) fn catch_up(&self, opened: Arc<SessionSnapshot<T>>, assets: &AssetMountState) -> Arc<SessionSnapshot<T>> {
    if assets.get_vfs().get_revision() <= opened.revision {
      return opened;
    }

    assets.catch_up(self);

    self.require(opened.session_id).unwrap_or(opened)
  }

  /// Moves the committed snapshot to the one `fan_out` carries and returns the change, or `None` when nothing is open,
  /// the session is already at that revision, or it was reported stale before.
  ///
  /// - When no input of the value changed, the next snapshot shares the value and keeps every part whose inputs are
  ///   current.
  /// - When one did, an inline derivation reads the value again and the next snapshot starts without parts. A deferred
  ///   one is reported `Deriving` and starts after `fan_out` is delivered, unless it already runs for this snapshot.
  /// - Without a derivation, the snapshot stays and is reported stale once.
  ///
  /// A failed derivation is reported and keeps the snapshot, and the next change tries again. When an open, a close or
  /// another change is published meanwhile, the move restarts from the new snapshot.
  pub(crate) fn follow_in(&self, assets: &AssetMountState, fan_out: &AssetFanOut) -> Option<SessionChange> {
    let vfs: &Arc<XrayVfs> = fan_out.get_vfs();
    let revision: XrayRevision = vfs.get_revision();

    loop {
      let current: Arc<SessionSnapshot<T>> = self.get()?;

      if current.revision >= revision || self.is_reported_stale(&current) {
        return None;
      }

      let session_id: SessionId = current.session_id;
      let (next, root, stale_parts) = if current.inputs.is_current_in(vfs) {
        let carried: SessionCarriedParts = current.parts.to_current(vfs);
        let next: SessionSnapshot<T> = SessionSnapshot {
          session_id,
          revision,
          value: Arc::clone(&current.value),
          inputs: current.inputs.clone(),
          parts: carried.parts,
        };

        (next, SessionRootChange::Kept, carried.stale)
      } else {
        let derive: &Arc<SessionDerive<T>> = match &self.derivation {
          Some(SessionDerivation::Inline(derive)) => derive,
          Some(SessionDerivation::Deferred { derive, pool }) => {
            return Some(self.defer(&current, derive, pool, assets, fan_out));
          }
          None => {
            if !self.mark_stale(&current) {
              continue;
            }

            return Some(self.to_change(
              session_id,
              current.revision,
              SessionRootChange::Stale,
              current.parts.list_built(),
            ));
          }
        };

        match derive(&current, assets) {
          Ok(derived) => (
            current.with_derived(revision, derived),
            SessionRootChange::Derived,
            current.parts.list_built(),
          ),
          Err(reason) => return Some(self.to_failed(&current, reason)),
        }
      };

      if self.publish_next(&current, next) {
        return Some(self.to_change(session_id, revision, root, stale_parts));
      }
    }
  }

  /// Returns whether `current` was already reported stale.
  fn is_reported_stale(&self, current: &Arc<SessionSnapshot<T>>) -> bool {
    std::ptr::eq(self.lock().stale.as_ptr(), Arc::as_ptr(current))
  }

  /// Marks `current` as reported stale and returns whether it is still the committed snapshot; otherwise nothing is
  /// marked.
  fn mark_stale(&self, current: &Arc<SessionSnapshot<T>>) -> bool {
    let mut state: MutexGuard<'_, SessionState<T>> = self.lock();

    if !state.opened.as_ref().is_some_and(|opened| Arc::ptr_eq(opened, current)) {
      return false;
    }

    state.stale = Arc::downgrade(current);

    true
  }

  /// Schedules the derivation of `current` on `pool` for after `fan_out` is delivered, unless one already runs, and
  /// returns the `Deriving` change.
  ///
  /// A guard clears the running mark when the start is dropped unrun with its fan-out, so the next change schedules
  /// again.
  fn defer(
    &self,
    current: &Arc<SessionSnapshot<T>>,
    derive: &Arc<SessionDerive<T>>,
    pool: &Arc<ThreadPool>,
    assets: &AssetMountState,
    fan_out: &AssetFanOut,
  ) -> SessionChange {
    let mut state: MutexGuard<'_, SessionState<T>> = self.lock();
    let is_under_way: bool = state
      .deriving
      .as_ref()
      .is_some_and(|deriving| Arc::ptr_eq(deriving, current));

    if !is_under_way {
      state.deriving = Some(Arc::clone(current));
    }

    drop(state);

    if !is_under_way {
      let mut guard: SessionDerivingGuard<T> = SessionDerivingGuard {
        session: self.clone(),
        current: Arc::clone(current),
        is_started: false,
      };
      let (derive, pool, landing) = (Arc::clone(derive), Arc::clone(pool), AssetMountState::clone(assets));

      // Started only after this change is delivered, so the derived one never overtakes it.
      fan_out.after(move || {
        guard.is_started = true;

        let (session, current) = (guard.session.clone(), Arc::clone(&guard.current));

        pool.spawn(move || session.land(&current, derive.as_ref(), &landing));
      });
    }

    self.to_change(
      current.session_id,
      current.revision,
      SessionRootChange::Deriving,
      Vec::new(),
    )
  }

  /// Derives `current` again and, while it is still the committed snapshot, publishes the result and announces it or
  /// the failure. Then it applies any change published during the derivation.
  fn land(&self, current: &Arc<SessionSnapshot<T>>, derive: &SessionDerive<T>, assets: &AssetMountState) {
    let started: Instant = Instant::now();
    let revision: XrayRevision = assets.get_vfs().get_revision();
    // A panic on the pool would abort the process, so it is reported as a failed derivation.
    let derived: TauriResult<SessionDerived<T>> = panic::catch_unwind(AssertUnwindSafe(|| derive(current, assets)))
      .unwrap_or_else(|_| Err(String::from("the derivation panicked")));
    let (next, change) = match derived {
      Ok(derived) => {
        log::info!(
          "The {} session was derived again in {} ms",
          self.name,
          started.elapsed().as_millis()
        );

        let change: SessionChange = self.to_change(
          current.session_id,
          revision,
          SessionRootChange::Derived,
          current.parts.list_built(),
        );

        (Some(current.with_derived(revision, derived)), change)
      }
      Err(reason) => (None, self.to_failed(current, reason)),
    };

    if self.settle(current, next) {
      assets.announce_sessions(vec![change], AssetFanOut::new(assets.get_vfs()));
    } else {
      log::info!(
        "A derivation of the {} session gave way to an open, a close or a change published while it read",
        self.name
      );
    }

    if assets.get_vfs().get_revision() > revision {
      assets.catch_up(self);
    }
  }

  /// Ends the derivation of `current` and publishes `next` when `current` is still the committed snapshot. Returns
  /// whether it was.
  fn settle(&self, current: &Arc<SessionSnapshot<T>>, next: Option<SessionSnapshot<T>>) -> bool {
    let next: Option<Arc<SessionSnapshot<T>>> = next.map(Arc::new);
    let mut state: MutexGuard<'_, SessionState<T>> = self.lock();

    Self::end_deriving(&mut state, current);

    let is_current: bool = state.opened.as_ref().is_some_and(|opened| Arc::ptr_eq(opened, current));
    let previous: Option<Arc<SessionSnapshot<T>>> = match (is_current, next) {
      (true, Some(next)) => state.opened.replace(next),
      _ => None,
    };

    drop(state);
    drop(previous);

    is_current
  }

  /// Publishes `next` when `current` is still the committed snapshot, and returns whether it was.
  fn publish_next(&self, current: &Arc<SessionSnapshot<T>>, next: SessionSnapshot<T>) -> bool {
    let next: Arc<SessionSnapshot<T>> = Arc::new(next);
    let mut state: MutexGuard<'_, SessionState<T>> = self.lock();

    if !state.opened.as_ref().is_some_and(|opened| Arc::ptr_eq(opened, current)) {
      return false;
    }

    let previous: Option<Arc<SessionSnapshot<T>>> = state.opened.replace(next);

    drop(state);
    drop(previous);

    true
  }

  /// Logs a failed derivation of `current` and returns its change, at the revision the session had.
  fn to_failed(&self, current: &SessionSnapshot<T>, reason: String) -> SessionChange {
    log::warn!("The {} session could not be derived again: {reason}", self.name);

    self.to_change(
      current.session_id,
      current.revision,
      SessionRootChange::Failed { reason },
      Vec::new(),
    )
  }

  /// Returns the change to report, deciding whether it renews a view.
  fn to_change(
    &self,
    session_id: SessionId,
    revision: XrayRevision,
    root: SessionRootChange,
    stale_parts: Vec<&'static str>,
  ) -> SessionChange {
    let is_view_renewed: bool = match root {
      SessionRootChange::Derived => true,
      SessionRootChange::Kept => stale_parts.iter().any(|part| self.view_parts.contains(part)),
      SessionRootChange::Deriving | SessionRootChange::Stale | SessionRootChange::Failed { .. } => false,
    };

    SessionChange {
      session_id,
      revision,
      root,
      stale_parts,
      is_view_renewed,
    }
  }
}

/// Guard of a scheduled derivation. Dropped before the start, it clears the session's running mark; otherwise the
/// session would report `Deriving` to every later change and never derive again.
struct SessionDerivingGuard<T> {
  session: Session<T>,
  current: Arc<SessionSnapshot<T>>,
  is_started: bool,
}

impl<T> Drop for SessionDerivingGuard<T> {
  fn drop(&mut self) {
    if !self.is_started {
      Session::end_deriving(&mut self.session.lock(), &self.current);
    }
  }
}
