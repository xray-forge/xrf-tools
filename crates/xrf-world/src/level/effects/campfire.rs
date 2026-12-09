use std::time::Duration;

use crate::level::effects::campfire_frame::CampfireFrame;
use crate::level::effects::campfire_state::CampfireState;

/// `CZoneCampfire`'s switching: lit or out, and the turn between them, over which its idle effect starts and stops
/// late (`PlayIdleParticles` and `StopIdleParticles`) and its light ramps (`OVL_TIME`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Campfire {
  state: CampfireState,
  /// When the turn under way ends, on the engine's clock (`m_turn_time`); none once it has.
  turn_end: Option<Duration>,
}

impl Campfire {
  /// `OVL_TIME`: how long a turn takes.
  pub(crate) const TURN_TIME: Duration = Duration::from_millis(3000);

  /// How far into a turn the idle effect may play, which stops the enabling one: `OVL_TIME - 2000` left.
  const IDLE_PLAY_DELAY: Duration = Duration::from_millis(2000);

  /// How far into a turn the idle effect may stop: `OVL_TIME - 500` left.
  const IDLE_STOP_DELAY: Duration = Duration::from_millis(500);

  /// One settled in a state, as a campfire spawns lit (`m_turned_on`) or stands once a script has put it out.
  pub(crate) fn new(state: CampfireState) -> Self {
    Self { state, turn_end: None }
  }

  pub(crate) fn is_lit(&self) -> bool {
    self.state == CampfireState::Lit
  }

  /// `turn_on_script` and `turn_off_script`: starts the turn to a state.
  pub(crate) fn turn(&mut self, state: CampfireState, now: Duration) {
    self.state = state;
    self.turn_end = Some(now + Self::TURN_TIME);
  }

  /// `UpdateWorkload`: ends the turn once its time is up.
  pub(crate) fn settle(&mut self, now: Duration) {
    if self.turn_end.is_some_and(|end| end <= now) {
      self.turn_end = None;
    }
  }

  /// Whether a turn is under way.
  pub(crate) fn is_turning(&self) -> bool {
    self.turn_end.is_some()
  }

  /// How it stands at `now`.
  pub(crate) fn get_frame(&self, now: Duration) -> CampfireFrame {
    CampfireFrame {
      is_lit: self.is_lit(),
      is_turning: self.is_turning(),
      can_play_idle: self.can_play_idle(now),
      can_stop_idle: self.can_stop_idle(now),
    }
  }

  /// `UpdateWorkload`'s `k`: how much of its idle light shows, ramping up over a turn on and down over a turn off; all
  /// of it while lit, none while out.
  pub(crate) fn get_light_share(&self, now: Duration) -> f32 {
    let left: f32 = self.turn_end.map_or(0.0, |end| {
      end.saturating_sub(now).as_secs_f32() / Self::TURN_TIME.as_secs_f32()
    });

    if self.is_lit() { 1.0 - left } else { left }
  }

  /// `CZoneCampfire::PlayIdleParticles`' gate: settled, or within the turn's last second.
  pub(crate) fn can_play_idle(&self, now: Duration) -> bool {
    self.is_turned_past(now, Self::IDLE_PLAY_DELAY)
  }

  /// `CZoneCampfire::StopIdleParticles`' gate: settled, or half a second into the turn.
  pub(crate) fn can_stop_idle(&self, now: Duration) -> bool {
    self.is_turned_past(now, Self::IDLE_STOP_DELAY)
  }

  /// Whether no turn is under way, or more than a delay of it has passed.
  fn is_turned_past(&self, now: Duration, delay: Duration) -> bool {
    self
      .turn_end
      .is_none_or(|end| end.saturating_sub(now) < Self::TURN_TIME - delay)
  }
}
