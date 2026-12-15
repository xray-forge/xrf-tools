use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::task::{Wake, Waker};
use std::time::Duration;

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{GameLoop, LoopStatus};

use crate::record::game_replay_verdict::{GameReplayVerdict, GameReplayVerdictSlot};
use crate::session::game_session::GameSession;
use crate::state::game_state::GameState;

/// A session's simulation run with nothing presenting it: the loop stepping the session's state on its own thread,
/// waking this run, and the verdict a replay's check sets at the recording's end.
pub struct GameStateRun {
  game_loop: GameLoop<GameState>,
  /// Verdict the replay's check sets at the recording's end; `None` for a session that replays nothing.
  verdict: Option<GameReplayVerdictSlot>,
  wake: Arc<GameStateRunWake>,
}

impl GameStateRun {
  /// Longest wait for the loop's wake before the run looks again: the loop wakes its reader after publishing a frame,
  /// before its observer sets the verdict, and a held loop wakes no one.
  const WAKE_TIMEOUT: Duration = Duration::from_millis(50);

  /// Starts the loop over `session`'s state from the tick it opened on, as a windowed run starts it, waking this run
  /// in place of any waker the session had.
  ///
  /// # Errors
  ///
  /// Returns an error when the loop thread cannot be started.
  pub fn start(session: GameSession) -> XrfResult<Self> {
    let GameSession {
      state,
      mut loop_session,
      replay_verdict,
      tick,
      ..
    } = session;
    let wake: Arc<GameStateRunWake> = Arc::new(GameStateRunWake::default());

    loop_session.waker = Some(Waker::from(Arc::clone(&wake)));

    Ok(Self {
      game_loop: state.start_loop(tick, loop_session)?,
      verdict: replay_verdict,
      wake,
    })
  }

  /// Returns the running loop.
  pub fn get_loop(&self) -> &GameLoop<GameState> {
    &self.game_loop
  }

  /// Waits for the replay's verdict at the recording's end, taking the loop's events as they come, since they are kept
  /// until taken; the loop stops when the run is dropped on return.
  ///
  /// # Errors
  ///
  /// Returns an error for a session that replays no recording, or the fault a step met or the loop's stop before the
  /// verdict was set.
  pub fn wait_verdict(self) -> XrfResult<GameReplayVerdict> {
    let Some(verdict) = &self.verdict else {
      return Err(XrfError::invalid(
        "the session replays no recording, so its run has no verdict to wait for",
      ));
    };

    loop {
      drop(self.game_loop.get_events().take());

      // The status before the verdict: a loop that ended set the verdict before it, if it set one.
      let status: LoopStatus = self.game_loop.get_snapshots().get_status();

      if let Some(verdict) = verdict.get() {
        return Ok(verdict.clone());
      }

      status.check()?;
      self.wake.wait(Self::WAKE_TIMEOUT);
    }
  }
}

/// The loop's waker of a run: a wake is kept until the run waits, so none is lost between its looks.
#[derive(Default)]
struct GameStateRunWake {
  is_woken: Mutex<bool>,
  woken: Condvar,
}

impl GameStateRunWake {
  /// Waits for a wake since the last wait, or `timeout`, whichever comes first.
  fn wait(&self, timeout: Duration) {
    let guard: MutexGuard<'_, bool> = self.is_woken.lock().unwrap_or_else(PoisonError::into_inner);
    let (mut is_woken, _) = self
      .woken
      .wait_timeout_while(guard, timeout, |is_woken| !*is_woken)
      .unwrap_or_else(PoisonError::into_inner);

    *is_woken = false;
  }
}

impl Wake for GameStateRunWake {
  fn wake(self: Arc<Self>) {
    self.wake_by_ref();
  }

  fn wake_by_ref(self: &Arc<Self>) {
    *self.is_woken.lock().unwrap_or_else(PoisonError::into_inner) = true;
    self.woken.notify_all();
  }
}
