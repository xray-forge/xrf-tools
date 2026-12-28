use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectRegistry;
use xrf_game_world::{Online, Persistent, Store};
use xrf_navigation_mesh::NavigationMesh;
use xrf_physics::PhysicsWorld;

use crate::character_body::CharacterBody;
use crate::knockdown::knockdown_bodies::KnockdownBodies;
use crate::knockdown::state::knockdown::Knockdown;
use crate::movement_config::MovementConfig;
use crate::mover::Mover;

/// Inputs of the knockdown rules: the rows, movers and records of the bodies, the physics world they fall through and
/// the navigation mesh they get up onto.
pub struct KnockdownContext<'a> {
  pub time: LoopTime,
  pub config: &'a MovementConfig,
  pub knockdowns: &'a mut Store<Knockdown, Persistent>,
  pub movers: &'a mut Store<Mover, Online>,
  /// Bodies of creatures moved by keys, whose eyes fall with them.
  pub bodies: &'a mut Store<CharacterBody, Online>,
  pub objects: &'a mut ObjectRegistry,
  pub physics: &'a mut PhysicsWorld,
  pub ragdolls: &'a dyn KnockdownBodies,
  /// Navigation mesh of the level; `None` for a level without one.
  pub navigation_mesh: Option<&'a NavigationMesh>,
}
