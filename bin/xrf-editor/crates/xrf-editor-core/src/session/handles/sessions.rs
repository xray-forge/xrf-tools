use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_job::parallel::ThreadPool;
use xrf_vfs::{XrayInputRecord, XrayRevision, XrayRoots, XraySearch};

use crate::assets::{AssetFanOut, AssetMountState};
use crate::execution::ExecutionState;
use crate::session::handles::session_close_listener::SessionCloseListener;
use crate::session::handles::sessions_state::SessionsState;
use crate::session::{
  Session, SessionBindings, SessionChange, SessionDerived, SessionId, SessionOpening, SessionParts, SessionRelease,
  SessionScope, SessionScopes, SessionSnapshot, SessionSubscriber,
};
use crate::tauri_result::TauriResult;

/// Open sessions of one kind of document, each under a handle that its opener closes. Clones share the handles and the
/// derivation.
///
/// A handle opens only while it is bound to a scope, so releasing the scope closes it. Closed values are dropped on the
/// scopes' pool.
pub struct Sessions<T> {
  state: Arc<Mutex<SessionsState<T>>>,
  bindings: SessionBindings,
}

impl<T> Clone for Sessions<T> {
  fn clone(&self) -> Self {
    Self {
      state: Arc::clone(&self.state),
      bindings: self.bindings.clone(),
    }
  }
}

impl<T: Send + Sync + 'static> Sessions<T> {
  /// Creates an empty set of sessions, called `name` in messages, whose handles close with the scopes of `scopes`.
  pub fn new(name: &'static str, scopes: &SessionScopes) -> Self {
    let sessions: Self = Self {
      state: Arc::new(Mutex::new(SessionsState::new(Session::new(name)))),
      bindings: scopes.get_bindings(),
    };

    scopes.register(sessions.clone());

    sessions
  }

  /// Makes every commit of `assets` that changes a session's inputs derive its value again with `derive`.
  ///
  /// The derivation runs inside the commit, so reading the session after the commit returns the new value.
  pub fn with_derivation(
    self,
    assets: &AssetMountState,
    derive: impl Fn(&SessionSnapshot<T>, &AssetMountState) -> TauriResult<SessionDerived<T>> + Send + Sync + 'static,
  ) -> Self {
    self.update_template(|template| template.with_derivation(derive));
    assets.add_session_subscriber(self.clone());

    self
  }

  /// Makes every commit of `assets` that changes a session's inputs derive its value again with `derive` on `pool`,
  /// without delaying the commit.
  ///
  /// The commit reports the session `Deriving` and the result is announced later. The result is discarded when an open,
  /// a close or another change was published meanwhile.
  pub fn with_deferred_derivation(
    self,
    assets: &AssetMountState,
    pool: Arc<ThreadPool>,
    derive: impl Fn(&SessionSnapshot<T>, &AssetMountState) -> TauriResult<SessionDerived<T>> + Send + Sync + 'static,
  ) -> Self {
    self.update_template(|template| template.with_deferred_derivation(pool, derive));
    assets.add_session_subscriber(self.clone());

    self
  }

  /// Sets the parts a view is built from. When one goes stale, the change reports `SessionChange::is_view_renewed` even
  /// though the value was kept.
  pub fn with_view_parts(self, parts: &'static [&'static str]) -> Self {
    self.update_template(|template| template.with_view_parts(parts));

    self
  }

  /// Calls `listener` with each closed session, on the thread that closes it, once [`Self::require`] refuses it.
  pub fn with_close_listener(self, listener: impl Fn(SessionId) + Send + Sync + 'static) -> Self {
    self.lock().close_listener = Some(Arc::new(listener));

    self
  }

  /// Reserves the handle `id` before its value is read. The returned opening commits it, or gives it up when dropped.
  ///
  /// The handle is reserved before its binding is checked. A scope release unbinds first and then closes, so it is
  /// either seen by this check or finds the handle to close.
  ///
  /// # Errors
  ///
  /// Returns an error when `id` is bound to no scope, since nothing would close it.
  pub fn begin_open(&self, id: SessionId) -> TauriResult<SessionOpening<T>> {
    let handle: Session<T> = {
      let mut state: MutexGuard<'_, SessionsState<T>> = self.lock();
      let fresh: Session<T> = state.template.fresh();

      state.handles.entry(id).or_insert(fresh).clone()
    };
    // Created with the reservation, so an error below also abandons the handle.
    let opening: SessionOpening<T> = SessionOpening::new(self.clone(), id, handle.begin_open(id));

    if !self.bindings.is_bound(id) {
      return Err(format!(
        "The {} opening is bound to no tool, so nothing would close it",
        handle.get_name()
      ));
    }

    Ok(opening)
  }

  /// Opens `id` with the value `read` returns on the application's pool; no commit changes that value.
  ///
  /// The handle is reserved before the read and released when the read fails. `what` names the work in errors.
  ///
  /// # Errors
  ///
  /// Returns an error when the handle cannot be reserved, the read fails, or the handle was closed while it opened.
  pub async fn open_on_pool(
    &self,
    execution: &ExecutionState,
    id: SessionId,
    what: &str,
    read: impl FnOnce() -> TauriResult<T> + Send + 'static,
  ) -> TauriResult<Arc<SessionSnapshot<T>>> {
    let opening: SessionOpening<T> = self.begin_open(id)?;
    let value: T = execution.run_blocking(what, read).await??;

    opening.commit(value)
  }

  /// Opens `id` with the value `read` returns on the application's pool, through a fresh search of `roots`.
  ///
  /// A commit to any recorded input derives the value again. The handle is reserved before the read and released when
  /// it fails, and a change published during the read is applied before this returns.
  ///
  /// # Errors
  ///
  /// Returns an error when the handle cannot be reserved, the roots cannot be searched, the read fails, or the handle
  /// was closed while it opened.
  pub async fn open_followed(
    &self,
    execution: &ExecutionState,
    assets: &AssetMountState,
    id: SessionId,
    roots: XrayRoots,
    what: &str,
    read: impl FnOnce(XraySearch) -> TauriResult<SessionDerived<T>> + Send + 'static,
  ) -> TauriResult<Arc<SessionSnapshot<T>>> {
    let opening: SessionOpening<T> = self.begin_open(id)?;
    let reader: AssetMountState = AssetMountState::clone(assets);
    let (read, search) = execution
      .run_blocking(what, move || {
        let search: XraySearch = reader.search_fresh(&roots)?;

        TauriResult::Ok((read(search.clone())?, search))
      })
      .await??;

    opening.commit_read(read, &search, assets)
  }

  /// Opens `id` with the value `read` makes from the one `previous` holds, on the application's pool.
  ///
  /// A reload is a new handle: the opener closes `previous` after the commit, and a failed read leaves `previous`
  /// unchanged.
  ///
  /// # Errors
  ///
  /// Returns an error when `previous` holds nothing, `id` cannot be reserved, the read fails, or the handle was closed
  /// while it opened.
  pub async fn reload_on_pool(
    &self,
    execution: &ExecutionState,
    id: SessionId,
    previous: SessionId,
    what: &str,
    read: impl FnOnce(&T) -> TauriResult<T> + Send + 'static,
  ) -> TauriResult<Arc<SessionSnapshot<T>>> {
    let (opening, held): (SessionOpening<T>, Arc<SessionSnapshot<T>>) = self.begin_reload(id, previous)?;
    let value: T = execution.run_blocking(what, move || read(&held)).await??;

    opening.commit(value)
  }

  /// Reserves `id` for a reload and returns the opening with the snapshot `previous` holds.
  ///
  /// # Errors
  ///
  /// Returns an error when `previous` holds nothing, or `id` cannot be reserved.
  pub(crate) fn begin_reload(
    &self,
    id: SessionId,
    previous: SessionId,
  ) -> TauriResult<(SessionOpening<T>, Arc<SessionSnapshot<T>>)> {
    let opened: Arc<SessionSnapshot<T>> = self.require(previous)?;

    Ok((self.begin_open(id)?, opened))
  }

  /// Binds `id` to a separate fixture scope and reserves it, for tests without a tool.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn begin_fixture_open(&self, id: SessionId) -> TauriResult<SessionOpening<T>> {
    self.bindings.bind(id, SessionScope::new("fixture", id.to_string()));

    self.begin_open(id)
  }

  /// Publishes the opening of `id` at `revision`, with the inputs its value was read from and the parts it read.
  ///
  /// A handle closed during the commit is not recorded for [`Self::restore`].
  pub(super) fn commit_open_with(
    &self,
    id: SessionId,
    value: T,
    revision: XrayRevision,
    inputs: XrayInputRecord,
    parts: SessionParts,
  ) -> TauriResult<Arc<SessionSnapshot<T>>> {
    let opened: Arc<SessionSnapshot<T>> = self
      .require_handle(id)?
      .commit_open_with(id, value, revision, inputs, parts)?;
    let mut state: MutexGuard<'_, SessionsState<T>> = self.lock();

    if state.handles.contains_key(&id) {
      state.sequence += 1;

      let sequence: u64 = state.sequence;

      state.committed.insert(id, sequence);
    }

    Ok(opened)
  }

  /// Removes a handle whose open was given up before any commit. A handle that committed earlier keeps its value, and
  /// only the reservation `token` is released.
  pub(super) fn abandon(&self, id: SessionId, token: u64) {
    let handle: Option<Session<T>> = {
      let mut state: MutexGuard<'_, SessionsState<T>> = self.lock();

      if state.committed.contains_key(&id) {
        let handle: Option<Session<T>> = state.handles.get(&id).cloned();

        drop(state);

        if let Some(handle) = handle {
          handle.give_up_open(id, token);
        }

        return;
      }

      state.handles.remove(&id)
    };

    if let Some(handle) = handle {
      drop(handle.detach(&[id]));
    }

    self.bindings.unbind(&[id]);
  }

  #[cfg(test)]
  pub(crate) fn is_opening(&self, id: SessionId) -> bool {
    self.lock().handles.get(&id).is_some_and(Session::is_opening)
  }

  /// Returns the snapshot the handle `id` holds.
  ///
  /// # Errors
  ///
  /// Returns an error when the handle is closed or holds nothing yet.
  pub fn require(&self, id: SessionId) -> TauriResult<Arc<SessionSnapshot<T>>> {
    self.require_handle(id)?.require(id)
  }

  /// Runs `read` over the snapshot of `id` on the application's pool.
  ///
  /// The answer carries the snapshot's identity and revision, so a page can tell when it is older than what it shows.
  ///
  /// # Errors
  ///
  /// Returns an error when the handle holds nothing, the read fails, or the pool's task does not finish.
  pub async fn read_on_pool<U: Send + Sync + 'static>(
    &self,
    execution: &ExecutionState,
    id: SessionId,
    what: &str,
    read: impl FnOnce(&SessionSnapshot<T>) -> TauriResult<U> + Send + 'static,
  ) -> TauriResult<SessionSnapshot<U>> {
    let current: Arc<SessionSnapshot<T>> = self.require(id)?;

    execution
      .run_blocking(what, move || Ok(current.answer(read(&current)?)))
      .await?
  }

  /// Returns the newest committed snapshot among the handles bound to `scope`, or `None`, so a reloaded page can
  /// reattach.
  pub fn restore(&self, scope: &SessionScope) -> Option<Arc<SessionSnapshot<T>>> {
    let ids: Vec<SessionId> = self.bindings.list(scope);
    let newest: Option<Session<T>> = {
      let state: MutexGuard<'_, SessionsState<T>> = self.lock();

      ids
        .iter()
        .filter_map(|id| Some((*state.committed.get(id)?, state.handles.get(id)?)))
        .max_by_key(|(sequence, _)| *sequence)
        .map(|(_, handle)| handle.clone())
    };

    newest.and_then(|handle| handle.get())
  }

  /// Returns the snapshot of [`Self::restore`] with its value mapped by `describe`.
  pub fn restore_as<U>(&self, scope: &SessionScope, describe: impl FnOnce(&T) -> U) -> Option<SessionSnapshot<U>> {
    self.restore(scope).map(|opened| opened.map(describe))
  }

  /// Returns every committed snapshot.
  pub fn list_opened(&self) -> Vec<Arc<SessionSnapshot<T>>> {
    let handles: Vec<Session<T>> = self.lock().handles.values().cloned().collect();

    handles.iter().filter_map(Session::get).collect()
  }

  /// Returns the current snapshot of a just published opening, applying any change published since its search was
  /// taken.
  pub(crate) fn catch_up(&self, opened: Arc<SessionSnapshot<T>>, assets: &AssetMountState) -> Arc<SessionSnapshot<T>> {
    match self.find_handle(opened.session_id) {
      Some(handle) => handle.catch_up(opened, assets),
      None => opened,
    }
  }

  /// Closes the handles `ids`, committed or pending, and drops their values on the scopes' pool.
  pub fn close(&self, ids: &[SessionId]) {
    let (name, handles): (&'static str, Vec<(SessionId, Session<T>)>) = {
      let mut state: MutexGuard<'_, SessionsState<T>> = self.lock();
      let handles: Vec<(SessionId, Session<T>)> = ids
        .iter()
        .filter_map(|id| {
          state.committed.remove(id);
          state.handles.remove(id).map(|handle| (*id, handle))
        })
        .collect();

      (state.template.get_name(), handles)
    };

    // Unbound even without a reserved handle, so an id closed before its open can no longer open.
    self.bindings.unbind(ids);

    if handles.is_empty() {
      return;
    }

    log::info!("Closing {} {name} handle(s)", handles.len());

    // Copied out, so a listener runs outside the handles' lock.
    let listener: Option<Arc<SessionCloseListener>> = self.lock().close_listener.clone();

    if let Some(listener) = listener {
      for (id, _) in &handles {
        listener(*id);
      }
    }

    // Each handle is detached as well as removed, so a derivation finishing later publishes nothing.
    let detached: Vec<Arc<SessionSnapshot<T>>> = handles
      .into_iter()
      .filter_map(|(id, handle)| handle.detach(&[id]))
      .collect();

    if !detached.is_empty() {
      self.bindings.dispose(detached);
    }
  }

  /// Replaces the template of new handles for every clone, including the one registered with the scopes.
  fn update_template(&self, update: impl FnOnce(Session<T>) -> Session<T>) {
    let mut state: MutexGuard<'_, SessionsState<T>> = self.lock();
    let template: Session<T> = state.template.clone();

    state.template = update(template);
  }

  fn require_handle(&self, id: SessionId) -> TauriResult<Session<T>> {
    let state: MutexGuard<'_, SessionsState<T>> = self.lock();

    state
      .handles
      .get(&id)
      .cloned()
      .ok_or_else(|| format!("The {} session has changed or is closed", state.template.get_name()))
  }

  fn find_handle(&self, id: SessionId) -> Option<Session<T>> {
    self.lock().handles.get(&id).cloned()
  }

  /// Locks the handles, ignoring poison: a handle is only added or removed whole.
  fn lock(&self) -> MutexGuard<'_, SessionsState<T>> {
    self.state.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl<T: Send + Sync + 'static> SessionSubscriber for Sessions<T> {
  /// Moves every handle and returns the changes.
  fn follow_in(&self, assets: &AssetMountState, fan_out: &AssetFanOut) -> Vec<SessionChange> {
    // Copied out, so no derivation runs under the handles' lock.
    let handles: Vec<Session<T>> = self.lock().handles.values().cloned().collect();

    handles
      .iter()
      .filter_map(|handle| handle.follow_in(assets, fan_out))
      .collect()
  }
}

impl<T: Send + Sync + 'static> SessionRelease for Sessions<T> {
  fn release(&self, ids: &[SessionId]) {
    self.close(ids);
  }
}
