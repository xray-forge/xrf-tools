use crate::phase::game_channels::GameChannels;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;

impl GameState {
  /// Turns the tick's channels into events, in the order the phases wrote them, and empties every channel.
  ///
  /// Strikes, launches, hits, blast hits, exertions and attribute changes raise no event, since their results do;
  /// who entered or exited a volume shows nothing.
  pub(crate) fn step_publish(&mut self, events: &mut Vec<GameEvent>) {
    let GameChannels {
      strikes,
      searches,
      movement_events,
      exertions,
      weapon_events,
      shots,
      launches,
      cues,
      bullet_hits,
      blast_hits,
      explosions,
      explosion_cues,
      item_uses,
      use_cues,
      attribute_changes,
      effect_events,
      ended_effects,
      hits,
      damages,
      deaths,
      contact_cues,
      alife_events,
      volume_events,
    } = &mut self.channels;

    events.extend(searches.take().into_iter().map(GameEvent::Search));
    events.extend(movement_events.take().into_iter().map(GameEvent::Movement));
    events.extend(weapon_events.take().into_iter().map(GameEvent::Weapon));
    events.extend(shots.take().into_iter().map(GameEvent::Shot));
    events.extend(cues.take().into_iter().map(GameEvent::Sound));
    events.extend(explosions.take().into_iter().map(GameEvent::Explosion));
    events.extend(explosion_cues.take().into_iter().map(GameEvent::Sound));
    events.extend(bullet_hits.take().into_iter().map(GameEvent::Bullet));
    events.extend(effect_events.take().into_iter().map(GameEvent::Effect));
    events.extend(item_uses.take().into_iter().map(GameEvent::Use));
    events.extend(use_cues.take().into_iter().map(GameEvent::Sound));
    events.extend(damages.take().into_iter().map(GameEvent::Damage));
    events.extend(deaths.take().into_iter().map(GameEvent::Death));
    // After the deaths that ended them.
    events.extend(ended_effects.drain(..).map(GameEvent::Effect));
    events.extend(contact_cues.take().into_iter().map(GameEvent::Sound));
    events.extend(alife_events.take().into_iter().map(GameEvent::Alife));
    strikes.clear();
    launches.clear();
    blast_hits.clear();
    exertions.clear();
    hits.clear();
    attribute_changes.clear();
    volume_events.clear();
  }
}
