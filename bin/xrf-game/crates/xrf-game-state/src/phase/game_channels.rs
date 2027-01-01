use xrf_game_alife::AlifeEvent;
use xrf_game_attributes::CreatureAttributeChange;
use xrf_game_ballistics::{BulletHit, Explosion};
use xrf_game_contract::{Hit, ProjectileLaunch, Shot, SoundCue, StaminaExertion, Strike};
use xrf_game_effects::EffectEvent;
use xrf_game_health::{CreatureDamage, CreatureDeath};
use xrf_game_inventory::{HolderSearch, ItemUse};
use xrf_game_movement::MoverEvent;
use xrf_game_script::RefusedHit;
use xrf_game_volumes::VolumeEvent;
use xrf_game_weapons::WeaponEvent;
use xrf_game_world::TickChannel;

use crate::phase::act_phase::ActPhase;
use crate::phase::creature_decision::CreatureDecision;
use crate::phase::resolve_phase::ResolvePhase;
use crate::phase::simulate_phase::SimulatePhase;
use crate::phase::think_phase::ThinkPhase;

/// Results a tick's phases pass to later systems; each `TickChannel` names the one phase that writes it.
///
/// Publish turns them into events and empties them, so they are empty between ticks. A faulted tick leaves them filled,
/// but a fault stops the loop.
#[derive(Debug, Default)]
pub(crate) struct GameChannels {
  /// What each living creature with a mind of its own does, in id order.
  pub(crate) decisions: TickChannel<CreatureDecision, ThinkPhase>,
  /// Hits creatures land with their bodies.
  pub(crate) creature_strikes: TickChannel<Hit, ThinkPhase>,
  /// Holders that creatures' use keys reached, each to be searched.
  pub(crate) searches: TickChannel<HolderSearch, ActPhase>,
  /// Movers' steps, jumps and landings.
  pub(crate) movement_events: TickChannel<MoverEvent, ActPhase>,
  /// Stamina cost of each mover's step.
  pub(crate) exertions: TickChannel<StaminaExertion, ActPhase>,
  /// Firearm events: drawn, fired, jammed, reloaded, mode switched.
  pub(crate) weapon_events: TickChannel<WeaponEvent, ActPhase>,
  /// Rounds fired, which ballistics simulates.
  pub(crate) shots: TickChannel<Shot, ActPhase>,
  /// Projectiles launched by weapons, which become objects of the level.
  pub(crate) launches: TickChannel<ProjectileLaunch, ActPhase>,
  /// Strikes with weapons that land.
  pub(crate) strikes: TickChannel<Strike, ActPhase>,
  /// Sounds of firearms.
  pub(crate) cues: TickChannel<SoundCue, ActPhase>,
  /// Hits of bullets and fragments on a level face or a body's bone.
  pub(crate) bullet_hits: TickChannel<BulletHit, ResolvePhase>,
  /// Hits of strikes with weapons on creatures.
  pub(crate) strike_hits: TickChannel<Hit, ResolvePhase>,
  /// Hits of explosions' blasts on the bodies they reach.
  pub(crate) blast_hits: TickChannel<Hit, ResolvePhase>,
  /// Explosions that went off.
  pub(crate) explosions: TickChannel<Explosion, ResolvePhase>,
  /// Sounds of the explosions.
  pub(crate) explosion_cues: TickChannel<SoundCue, ResolvePhase>,
  /// Hits that a script refused, so that no creature took them.
  pub(crate) refused_hits: TickChannel<RefusedHit, ResolvePhase>,
  /// All hits that creatures take this tick: crashes, creatures' strikes, strikes with weapons, bullets, fragments,
  /// blasts and those asked for.
  pub(crate) hits: TickChannel<Hit, ResolvePhase>,
  /// Items creatures used.
  pub(crate) item_uses: TickChannel<ItemUse, ResolvePhase>,
  /// Sounds of the items used.
  pub(crate) use_cues: TickChannel<SoundCue, ResolvePhase>,
  /// Instant changes by effects to the attributes that health and vitals keep.
  pub(crate) attribute_changes: TickChannel<CreatureAttributeChange, ResolvePhase>,
  /// Effect events on creatures: put on, replaced, removed, run out.
  pub(crate) effect_events: TickChannel<EffectEvent, ResolvePhase>,
  /// Removals of the effects of creatures that died or left the online world. No phase writes them but the hand-off
  /// of the registry's lifecycle, which also follows each command, before the tick opens.
  pub(crate) ended_effects: Vec<EffectEvent>,
  /// Health taken by each hit.
  pub(crate) damages: TickChannel<CreatureDamage, ResolvePhase>,
  /// Creatures that died this tick.
  pub(crate) deaths: TickChannel<CreatureDeath, ResolvePhase>,
  /// Sounds of the materials met by movers' steps, jumps and landings.
  pub(crate) contact_cues: TickChannel<SoundCue, SimulatePhase>,
  /// A-Life's changes to objects, after its hooks ran.
  pub(crate) alife_events: TickChannel<AlifeEvent, SimulatePhase>,
  /// Creatures entering and exiting volumes.
  pub(crate) volume_events: TickChannel<VolumeEvent, SimulatePhase>,
}

impl GameChannels {
  /// Returns whether every channel that a phase writes is empty, as they are when a tick opens.
  pub(crate) fn is_empty(&self) -> bool {
    let Self {
      decisions,
      creature_strikes,
      searches,
      movement_events,
      exertions,
      weapon_events,
      shots,
      launches,
      strikes,
      cues,
      bullet_hits,
      strike_hits,
      blast_hits,
      refused_hits,
      explosions,
      explosion_cues,
      item_uses,
      use_cues,
      attribute_changes,
      effect_events,
      ended_effects: _,
      hits,
      damages,
      deaths,
      contact_cues,
      alife_events,
      volume_events,
    } = self;

    decisions.is_empty()
      && creature_strikes.is_empty()
      && searches.is_empty()
      && movement_events.is_empty()
      && exertions.is_empty()
      && weapon_events.is_empty()
      && shots.is_empty()
      && launches.is_empty()
      && strikes.is_empty()
      && cues.is_empty()
      && bullet_hits.is_empty()
      && strike_hits.is_empty()
      && blast_hits.is_empty()
      && refused_hits.is_empty()
      && explosions.is_empty()
      && explosion_cues.is_empty()
      && item_uses.is_empty()
      && use_cues.is_empty()
      && attribute_changes.is_empty()
      && effect_events.is_empty()
      && hits.is_empty()
      && damages.is_empty()
      && deaths.is_empty()
      && contact_cues.is_empty()
      && alife_events.is_empty()
      && volume_events.is_empty()
  }
}
