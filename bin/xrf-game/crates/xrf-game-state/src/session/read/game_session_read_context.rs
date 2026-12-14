use std::sync::Arc;

use xrf_job::parallel::ThreadPool;

use crate::session::read::game_session_read_observer::GameSessionReadObserver;

/// How a session's read runs: the pool its reads run on and the observer told of its stages.
#[derive(Clone, Copy)]
pub struct GameSessionReadContext<'a> {
  pub pool: &'a Arc<ThreadPool>,
  pub observer: &'a dyn GameSessionReadObserver,
}
