use crate::phase::act_system::ActSystem;
use crate::phase::resolve_system::ResolveSystem;
use crate::phase::simulate_system::SimulateSystem;

/// Part of a tick the game state steps, in the loop's step order: fixed phases, each a few systems, every phase handing
/// later ones what it decided through the tick's channels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameSystem {
  /// Opens the tick on the empty channels the last tick's Publish left, so a tick reads only what its own phases wrote.
  Intake,
  /// Creatures' controllers decide what they ask of their bodies and weapons this tick.
  Think,
  /// Bodies and hands do what was asked: the player moves, holders fire.
  Act(ActSystem),
  /// What the acts did lands: bullets fly and meet bodies, hits take health.
  Resolve(ResolveSystem),
  /// The rest of the world runs on: sounds, creatures' movement layers, physics, time, A-Life, motions and bodies.
  Simulate(SimulateSystem),
  /// Bound objects' binders update, on the loop thread in id order.
  ScriptUpdate,
  /// Hands the tick's channels out as events, leaving every channel empty.
  Publish,
}
