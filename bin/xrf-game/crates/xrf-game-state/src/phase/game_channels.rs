use xrf_game_alife::AlifeEvent;
use xrf_game_attributes::CreatureAttributeChange;
use xrf_game_ballistics::BulletHit;
use xrf_game_contract::{Hit, Shot, SoundCue, StaminaExertion};
use xrf_game_effects::EffectEvent;
use xrf_game_health::{CreatureDamage, CreatureDeath};
use xrf_game_inventory::{HolderSearch, ItemUse};
use xrf_game_movement::MoverEvent;
use xrf_game_weapons::WeaponEvent;
use xrf_game_world::TickChannel;

use crate::phase::act_phase::ActPhase;
use crate::phase::resolve_phase::ResolvePhase;
use crate::phase::simulate_phase::SimulatePhase;
use crate::phase::think_phase::ThinkPhase;

/// What a tick's phases hand later phases, each channel naming the one phase that writes it: handed out as events and
/// emptied as the tick ends, so empty between ticks. A faulted tick leaves them filled, and a fault stops the loop.
#[derive(Debug, Default)]
pub(crate) struct GameChannels {
  /// The hits creatures land with their bodies.
  pub(crate) strikes: TickChannel<Hit, ThinkPhase>,
  /// The holders creatures' use keys met, each to search.
  pub(crate) searches: TickChannel<HolderSearch, ActPhase>,
  /// Movers' steps, jumps and landings.
  pub(crate) movement_events: TickChannel<MoverEvent, ActPhase>,
  /// What each mover's step cost in stamina.
  pub(crate) exertions: TickChannel<StaminaExertion, ActPhase>,
  /// What holders' firearms did: drawn, fired, jammed, reloaded, a mode switched.
  pub(crate) weapon_events: TickChannel<WeaponEvent, ActPhase>,
  /// Rounds the firearms fired, which ballistics flies.
  pub(crate) shots: TickChannel<Shot, ActPhase>,
  /// The firearms' sounds.
  pub(crate) cues: TickChannel<SoundCue, ActPhase>,
  /// Bullets meeting a level face or a body's bone.
  pub(crate) bullet_hits: TickChannel<BulletHit, ResolvePhase>,
  /// The hits blasts land on the bodies they reach.
  pub(crate) blast_hits: TickChannel<Hit, ResolvePhase>,
  /// What strikes creatures this tick: movers' crashes, other creatures, bullets on bodies and blasts.
  pub(crate) hits: TickChannel<Hit, ResolvePhase>,
  /// The items creatures used.
  pub(crate) item_uses: TickChannel<ItemUse, ResolvePhase>,
  /// The sounds of the items used.
  pub(crate) use_cues: TickChannel<SoundCue, ResolvePhase>,
  /// Instant changes effects made to attributes health and vitals keep, for each to take its own.
  pub(crate) attribute_changes: TickChannel<CreatureAttributeChange, ResolvePhase>,
  /// What became of the effects on creatures: put on, replaced, run out.
  pub(crate) effect_events: TickChannel<EffectEvent, ResolvePhase>,
  /// The health each hit took.
  pub(crate) damages: TickChannel<CreatureDamage, ResolvePhase>,
  /// Each creature the tick took from alive to dead.
  pub(crate) deaths: TickChannel<CreatureDeath, ResolvePhase>,
  /// The sounds of the materials movers' steps, jumps and landings met.
  pub(crate) contact_cues: TickChannel<SoundCue, SimulatePhase>,
  /// What A-Life did to objects, its hooks having heard it.
  pub(crate) alife_events: TickChannel<AlifeEvent, SimulatePhase>,
}

impl GameChannels {
  /// Returns whether every channel is empty.
  pub(crate) fn is_empty(&self) -> bool {
    let Self {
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
    } = self;

    strikes.is_empty()
      && searches.is_empty()
      && movement_events.is_empty()
      && exertions.is_empty()
      && weapon_events.is_empty()
      && shots.is_empty()
      && cues.is_empty()
      && bullet_hits.is_empty()
      && blast_hits.is_empty()
      && item_uses.is_empty()
      && use_cues.is_empty()
      && attribute_changes.is_empty()
      && effect_events.is_empty()
      && hits.is_empty()
      && damages.is_empty()
      && deaths.is_empty()
      && contact_cues.is_empty()
      && alife_events.is_empty()
  }
}
