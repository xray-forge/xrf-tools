use xrf_game_ballistics::BulletHit;
use xrf_game_combat::{Hit, Shot};
use xrf_game_health::{CreatureDamage, CreatureDeath};
use xrf_game_sound::SoundCue;
use xrf_game_weapons::{WeaponEvent, WeaponIntent};
use xrf_game_world::TickChannel;

use crate::phase::act_phase::ActPhase;
use crate::phase::resolve_phase::ResolvePhase;
use crate::phase::think_phase::ThinkPhase;

/// What a tick's phases hand later phases, each channel naming the one phase that writes it: emptied as the tick
/// starts, handed out as events as it ends, and empty between ticks.
#[derive(Debug, Default)]
pub struct GameChannels {
  /// What each creature's controller asks its weapon.
  pub intents: TickChannel<WeaponIntent, ThinkPhase>,
  /// What holders' firearms did: drawn, fired, jammed, reloaded, a mode switched.
  pub weapon_events: TickChannel<WeaponEvent, ActPhase>,
  /// Rounds the firearms fired, which ballistics flies.
  pub shots: TickChannel<Shot, ActPhase>,
  /// The firearms' sounds.
  pub cues: TickChannel<SoundCue, ActPhase>,
  /// Bullets meeting a level face or a body's bone.
  pub bullet_hits: TickChannel<BulletHit, ResolvePhase>,
  /// What strikes creatures this tick: bullets on bodies and the player's crash.
  pub hits: TickChannel<Hit, ResolvePhase>,
  /// The health each hit took.
  pub damages: TickChannel<CreatureDamage, ResolvePhase>,
  /// Each creature the tick took from alive to dead.
  pub deaths: TickChannel<CreatureDeath, ResolvePhase>,
}

impl GameChannels {
  /// Empties every channel.
  pub(crate) fn clear(&mut self) {
    let Self {
      intents,
      weapon_events,
      shots,
      cues,
      bullet_hits,
      hits,
      damages,
      deaths,
    } = self;

    intents.clear();
    weapon_events.clear();
    shots.clear();
    cues.clear();
    bullet_hits.clear();
    hits.clear();
    damages.clear();
    deaths.clear();
  }
}
