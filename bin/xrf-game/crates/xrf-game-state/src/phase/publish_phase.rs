use crate::phase::game_channels::GameChannels;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;

impl GameState {
  /// Hands the tick's channels out as events, in the order their phases wrote them, leaving every channel empty
  /// between ticks: the holders use keys met, movers' steps, what the firearms did, fired and sounded, where bullets
  /// met, what became of effects, the items used and their sounds, the health hits took, the deaths, the sounds of
  /// movers' contacts and A-Life's events. Exertions, hits and attribute changes stay inside the tick, told through
  /// what they caused.
  pub(crate) fn step_publish(&mut self, events: &mut Vec<GameEvent>) {
    let GameChannels {
      strikes,
      searches,
      movement_events,
      exertions,
      weapon_events,
      shots,
      cues,
      bullet_hits,
      blast_hits,
      item_uses,
      use_cues,
      attribute_changes,
      effect_events,
      hits,
      damages,
      deaths,
      contact_cues,
      alife_events,
    } = &mut self.channels;

    events.extend(searches.take().into_iter().map(GameEvent::Search));
    events.extend(movement_events.take().into_iter().map(GameEvent::Movement));
    events.extend(weapon_events.take().into_iter().map(GameEvent::Weapon));
    events.extend(shots.take().into_iter().map(GameEvent::Shot));
    events.extend(cues.take().into_iter().map(GameEvent::Sound));
    events.extend(bullet_hits.take().into_iter().map(GameEvent::Bullet));
    events.extend(effect_events.take().into_iter().map(GameEvent::Effect));
    events.extend(item_uses.take().into_iter().map(GameEvent::Use));
    events.extend(use_cues.take().into_iter().map(GameEvent::Sound));
    events.extend(damages.take().into_iter().map(GameEvent::Damage));
    events.extend(deaths.take().into_iter().map(GameEvent::Death));
    events.extend(contact_cues.take().into_iter().map(GameEvent::Sound));
    events.extend(alife_events.take().into_iter().map(GameEvent::Alife));
    strikes.clear();
    blast_hits.clear();
    exertions.clear();
    hits.clear();
    attribute_changes.clear();
  }
}
