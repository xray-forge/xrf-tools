use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectRegistry;
use xrf_game_world::{Online, Persistent, Store};
use xrf_physics::PhysicsWorld;

use crate::character_body::CharacterBody;
use crate::floor::nav_floor::NavFloor;
use crate::knockdown::knockdown_bodies::KnockdownBodies;
use crate::knockdown::state::knockdown::Knockdown;
use crate::movement_config::MovementConfig;
use crate::mover::Mover;

/// What bodies are knocked down in: their rows, movers and records, the physics world they fall through and the AI map
/// they get up onto.
pub struct KnockdownContext<'a> {
  pub time: LoopTime,
  pub config: &'a MovementConfig,
  pub knockdowns: &'a mut Store<Knockdown, Persistent>,
  pub movers: &'a mut Store<Mover, Online>,
  /// The bodies of those moved by keys, whose eyes fall with them.
  pub bodies: &'a mut Store<CharacterBody, Online>,
  pub objects: &'a mut ObjectRegistry,
  pub physics: &'a mut PhysicsWorld,
  pub ragdolls: &'a dyn KnockdownBodies,
  /// The level's AI map; `None` for a level without one.
  pub floor: Option<&'a dyn NavFloor>,
}
