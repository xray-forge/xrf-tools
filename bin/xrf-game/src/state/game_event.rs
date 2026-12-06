use xrf_game_alife::AlifeEvent;
use xrf_game_ballistics::BulletHit;
use xrf_game_combat::Shot;
use xrf_game_health::CreatureDamage;
use xrf_game_movement::MovementEvent;
use xrf_game_sound::SoundCue;
use xrf_game_weapons::{ViewKick, WeaponEvent};

/// One-off event the game state tells presentation, in the order its systems told it, routed by system.
#[derive(Clone, Debug, PartialEq)]
pub enum GameEvent {
  Movement(MovementEvent),
  /// What the player's firearm did: drawn, fired, jammed, reloaded, its mode switched.
  Weapon(WeaponEvent),
  /// A round the player's firearm fired, whose bullets ballistics flies along its aim.
  Shot(Shot),
  /// How far the player's recoil turned the view, which presentation turns the control rotation by.
  Kick(ViewKick),
  /// A bullet meeting a level face or a body's bone.
  Bullet(BulletHit),
  /// The health a hit took from a creature.
  Damage(CreatureDamage),
  /// A sound the loop chose, which presentation only plays.
  Sound(SoundCue),
  Alife(AlifeEvent),
}
