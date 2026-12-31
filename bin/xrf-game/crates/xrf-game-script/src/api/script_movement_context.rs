use xrf_game_contract::CreatureIntent;
use xrf_game_movement::{CharacterBody, Mover};
use xrf_game_world::{Online, Store};

/// Parts of the game lent to scripts for how creatures stand and move.
pub struct ScriptMovementContext<'w> {
  /// Intents of creatures, which tell where each faces.
  pub intents: &'w Store<CreatureIntent, Online>,
  /// Bodies of creatures, the player's with its camera.
  pub character_bodies: &'w Store<CharacterBody, Online>,
  /// Movers of creatures, which tell their velocities.
  pub movers: &'w Store<Mover, Online>,
}
