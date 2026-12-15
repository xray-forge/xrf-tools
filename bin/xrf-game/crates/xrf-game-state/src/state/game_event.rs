use xrf_game_alife::AlifeEvent;
use xrf_game_ballistics::BulletHit;
use xrf_game_contract::{Shot, SoundCue};
use xrf_game_effects::EffectEvent;
use xrf_game_health::{CreatureDamage, CreatureDeath};
use xrf_game_inventory::{HolderSearch, ItemUse};
use xrf_game_movement::MoverEvent;
use xrf_game_weapons::WeaponEvent;

/// One-off event the game state tells presentation, in the order its systems told it, routed by system.
#[derive(Clone, Debug, PartialEq)]
pub enum GameEvent {
  /// A holder a creature's use key met, for its searcher to search: the player's opens the search window.
  Search(HolderSearch),
  /// A mover's step, jump or landing.
  Movement(MoverEvent),
  /// What a holder's firearm did: drawn, fired, jammed, reloaded, its mode switched.
  Weapon(WeaponEvent),
  /// A round a holder's firearm fired, whose bullets ballistics flies along its aim.
  Shot(Shot),
  /// A bullet meeting a level face or a body's bone.
  Bullet(BulletHit),
  /// What became of an effect on a creature: put on, replaced, run out.
  Effect(EffectEvent),
  /// An item a creature used, spent or not.
  Use(ItemUse),
  /// The health a hit took from a creature.
  Damage(CreatureDamage),
  /// A creature the tick took from alive to dead.
  Death(CreatureDeath),
  /// A sound the loop chose, which presentation only plays.
  Sound(SoundCue),
  Alife(AlifeEvent),
}
