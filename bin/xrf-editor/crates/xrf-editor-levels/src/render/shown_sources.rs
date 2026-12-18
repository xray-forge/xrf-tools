use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use xrf_collections::HashMap;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::render::ShownSource;

/// The source each session is drawn from, while anything draws it: every viewport showing a snapshot shares one, and a
/// commit moving the session moves its scene onto the next. A clone holds the same sources.
pub(crate) struct ShownSources<S> {
  sources: Arc<Mutex<HashMap<SessionId, Weak<S>>>>,
}

impl<S: ShownSource> ShownSources<S> {
  /// The source drawing `snapshot`: the one drawing it already, else one following the session's source onto it,
  /// else a new one `build` makes. A new source may read much of the session, so it is built outside the lock, which a
  /// commit's follow waits on; where another show placed one for the same snapshot meanwhile, that one is answered, so
  /// viewports still share one source.
  pub(crate) fn get_source(
    &self,
    snapshot: Arc<SessionSnapshot<S::Value>>,
    build: impl FnOnce(Arc<SessionSnapshot<S::Value>>) -> S,
  ) -> Arc<S> {
    let shown: Option<Arc<S>> = self.find_source(snapshot.session_id);

    if let Some(shown) = &shown
      && Self::is_drawing(shown, &snapshot)
    {
      return Arc::clone(shown);
    }

    let built: Arc<S> = Arc::new(match shown {
      Some(shown) => shown.follow(snapshot),
      None => build(snapshot),
    });
    let session_id: SessionId = built.get_snapshot().session_id;
    let mut sources: MutexGuard<'_, HashMap<SessionId, Weak<S>>> = self.lock();

    if let Some(placed) = sources
      .get(&session_id)
      .and_then(Weak::upgrade)
      .filter(|placed| Self::is_drawing(placed, built.get_snapshot()))
    {
      return placed;
    }

    sources.retain(|_, source| source.strong_count() > 0);
    sources.insert(session_id, Arc::downgrade(&built));

    built
  }

  /// The source a session is drawn from now, none where nothing draws it.
  pub(crate) fn find_source(&self, session_id: SessionId) -> Option<Arc<S>> {
    self.lock().get(&session_id).and_then(Weak::upgrade)
  }

  /// Takes `source` as the one its session is drawn from from now on.
  pub(crate) fn set_source(&self, source: &Arc<S>) {
    self
      .lock()
      .insert(source.get_snapshot().session_id, Arc::downgrade(source));
  }

  /// Whether `source` draws `snapshot`, or a snapshot of its session published after it.
  fn is_drawing(source: &S, snapshot: &SessionSnapshot<S::Value>) -> bool {
    source.get_snapshot().revision >= snapshot.revision
  }

  // Entries change whole, so one a panic left behind is still whole.
  fn lock(&self) -> MutexGuard<'_, HashMap<SessionId, Weak<S>>> {
    self.sources.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl<S> Clone for ShownSources<S> {
  fn clone(&self) -> Self {
    Self {
      sources: Arc::clone(&self.sources),
    }
  }
}

impl<S> Default for ShownSources<S> {
  fn default() -> Self {
    Self {
      sources: Arc::default(),
    }
  }
}
