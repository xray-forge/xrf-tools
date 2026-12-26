use std::sync::Arc;

use xrf_job::parallel::ThreadPool;

use crate::session::read::game_session_read_observer::GameSessionReadObserver;

/// Pool a session's read runs on, and the observer of its stages.
#[derive(Clone, Copy)]
pub(crate) struct GameSessionReadContext<'a> {
  pub(crate) pool: &'a Arc<ThreadPool>,
  pub(crate) observer: &'a dyn GameSessionReadObserver,
}
