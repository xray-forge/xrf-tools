use xrf_game_alife::AlifeEvent;
use xrf_game_ballistics::{BulletHit, Explosion};
use xrf_game_contract::{Shot, SoundCue};
use xrf_game_effects::EffectEvent;
use xrf_game_health::{CreatureDamage, CreatureDeath};
use xrf_game_inventory::{HolderSearch, ItemUse};
use xrf_game_movement::MoverEvent;
use xrf_game_weapons::WeaponEvent;

/// One-off event for presentation, in the order the systems reported it.
#[derive(Clone, Debug, PartialEq)]
pub enum GameEvent {
  /// Holder a creature's use key reached; for the player this opens the search window.
  Search(HolderSearch),
  /// Step, jump or landing of a mover.
  Movement(MoverEvent),
  /// Weapon event of a holder: drawn, fired, jammed, reloaded, mode switched, readied for a throw.
  Weapon(WeaponEvent),
  /// Round fired by a holder's firearm; ballistics simulates its bullets.
  Shot(Shot),
  /// Explosion that went off.
  Explosion(Explosion),
  /// Bullet hit on a level face or a body's bone.
  Bullet(BulletHit),
  /// Effect put on, replaced, run out or removed on a creature.
  Effect(EffectEvent),
  /// Item a creature used, whether or not it was spent.
  Use(ItemUse),
  /// Health a hit took from a creature.
  Damage(CreatureDamage),
  /// Creature that died this tick.
  Death(CreatureDeath),
  /// Sound chosen by the loop; presentation only plays it.
  Sound(SoundCue),
  Alife(AlifeEvent),
}
