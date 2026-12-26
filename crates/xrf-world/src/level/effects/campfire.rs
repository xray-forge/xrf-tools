use std::time::Duration;

use crate::level::effects::campfire_frame::CampfireFrame;
use crate::level::effects::campfire_state::CampfireState;

/// Switching state of a campfire (`CZoneCampfire`): lit or out, and the turn between them.
///
/// During a turn the light ramps (`OVL_TIME`), and the idle effect starts and stops with a delay (`PlayIdleParticles`,
/// `StopIdleParticles`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Campfire {
  state: CampfireState,
  /// End of the current turn on the engine's clock (`m_turn_time`), if any.
  turn_end: Option<Duration>,
}

impl Campfire {
  /// Length of a turn, `OVL_TIME`.
  pub(crate) const TURN_TIME: Duration = Duration::from_millis(3000);

  /// Time into a turn after which the idle effect may play and stop the enabling one, with `OVL_TIME - 2000` left.
  const IDLE_PLAY_DELAY: Duration = Duration::from_millis(2000);

  /// Time into a turn after which the idle effect may stop, with `OVL_TIME - 500` left.
  const IDLE_STOP_DELAY: Duration = Duration::from_millis(500);

  /// Creates a campfire settled in `state`: lit as it spawns (`m_turned_on`), or put out by a script.
  pub(crate) fn new(state: CampfireState) -> Self {
    Self { state, turn_end: None }
  }

  pub(crate) fn is_lit(&self) -> bool {
    self.state == CampfireState::Lit
  }

  /// Starts the turn to `state`, as `turn_on_script` and `turn_off_script` do.
  pub(crate) fn turn(&mut self, state: CampfireState, now: Duration) {
    self.state = state;
    self.turn_end = Some(now + Self::TURN_TIME);
  }

  /// Ends the turn once its time is up, as `UpdateWorkload` does.
  pub(crate) fn settle(&mut self, now: Duration) {
    if self.turn_end.is_some_and(|end| end <= now) {
      self.turn_end = None;
    }
  }

  /// Returns whether the campfire is turning.
  pub(crate) fn is_turning(&self) -> bool {
    self.turn_end.is_some()
  }

  /// Returns the campfire's state at `now`.
  pub(crate) fn get_frame(&self, now: Duration) -> CampfireFrame {
    CampfireFrame {
      is_lit: self.is_lit(),
      is_turning: self.is_turning(),
      can_play_idle: self.can_play_idle(now),
      can_stop_idle: self.can_stop_idle(now),
    }
  }

  /// Returns the share of the idle light that shows, `k` of `UpdateWorkload`: 1 while lit, 0 while out, and a ramp
  /// during a turn.
  pub(crate) fn get_light_share(&self, now: Duration) -> f32 {
    let left: f32 = self.turn_end.map_or(0.0, |end| {
      end.saturating_sub(now).as_secs_f32() / Self::TURN_TIME.as_secs_f32()
    });

    if self.is_lit() { 1.0 - left } else { left }
  }

  /// Returns whether the idle effect may play (`CZoneCampfire::PlayIdleParticles`): settled, or in the last second of a
  /// turn.
  pub(crate) fn can_play_idle(&self, now: Duration) -> bool {
    self.is_turned_past(now, Self::IDLE_PLAY_DELAY)
  }

  /// Returns whether the idle effect may stop (`CZoneCampfire::StopIdleParticles`): settled, or half a second into a
  /// turn.
  pub(crate) fn can_stop_idle(&self, now: Duration) -> bool {
    self.is_turned_past(now, Self::IDLE_STOP_DELAY)
  }

  /// Returns whether no turn is running, or more than `delay` of it has passed.
  fn is_turned_past(&self, now: Duration, delay: Duration) -> bool {
    self
      .turn_end
      .is_none_or(|end| end.saturating_sub(now) < Self::TURN_TIME - delay)
  }
}
