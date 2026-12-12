use crate::phase::game_channels::GameChannels;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;

impl GameState {
  /// Hands the tick's channels out as events, in the order their phases wrote them, leaving every channel empty
  /// between ticks: movers' steps, what the firearms did, fired and sounded, where bullets met, what became of effects,
  /// the health hits took and the deaths. Exertions and hits stay inside the tick, told through what they caused.
  pub(crate) fn step_publish(&mut self, events: &mut Vec<GameEvent>) {
    xrf_profiler::scope!("publish");

    let GameChannels {
      movement_events,
      exertions,
      weapon_events,
      shots,
      cues,
      bullet_hits,
      effect_events,
      hits,
      damages,
      deaths,
    } = &mut self.channels;

    events.extend(movement_events.take().into_iter().map(GameEvent::Movement));
    events.extend(weapon_events.take().into_iter().map(GameEvent::Weapon));
    events.extend(shots.take().into_iter().map(GameEvent::Shot));
    events.extend(cues.take().into_iter().map(GameEvent::Sound));
    events.extend(bullet_hits.take().into_iter().map(GameEvent::Bullet));
    events.extend(effect_events.take().into_iter().map(GameEvent::Effect));
    events.extend(damages.take().into_iter().map(GameEvent::Damage));
    events.extend(deaths.take().into_iter().map(GameEvent::Death));
    exertions.clear();
    hits.clear();
  }
}
