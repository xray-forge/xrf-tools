use xrf_game_loop::LoopSpan;

use crate::phase::act_system::ActSystem;
use crate::phase::resolve_system::ResolveSystem;
use crate::phase::simulate_system::SimulateSystem;
use crate::phase::think_system::ThinkSystem;

/// Part of a tick the game state steps, in the loop's step order: fixed phases, each a few systems, every phase handing
/// later ones what it decided through the tick's channels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameSystem {
  /// Opens the tick on the empty channels the last tick's Publish left, so a tick reads only what its own phases wrote.
  Intake,
  /// Creatures' controllers decide what they ask of their bodies and weapons this tick.
  Think(ThinkSystem),
  /// Bodies and hands do what was asked: creatures use what they look at, everyone moves, holders fire.
  Act(ActSystem),
  /// What the acts did lands: bullets fly and meet bodies, hits take health.
  Resolve(ResolveSystem),
  /// The rest of the world runs on: sounds, physics, time, A-Life, motions and bodies.
  Simulate(SimulateSystem),
  /// Bound objects' binders update, on the loop thread in id order.
  ScriptUpdate,
  /// Creatures remember who struck them and whom they heard this tick, before Publish empties the channels telling it.
  Perceive,
  /// Hands the tick's channels out as events, leaving every channel empty.
  Publish,
}

impl GameSystem {
  /// Returns the span the loop times this system as and the profiler zone it opens around its step, the one place
  /// each name is written.
  pub(crate) const fn get_span(self) -> LoopSpan {
    LoopSpan::new(match self {
      Self::Intake => "intake",
      Self::Think(ThinkSystem::Patrol) => "patrol",
      Self::Think(ThinkSystem::Formation) => "formation",
      Self::Think(ThinkSystem::Crowd) => "crowd",
      Self::Think(ThinkSystem::GiveWay) => "give way",
      Self::Think(ThinkSystem::Attack) => "attack",
      Self::Think(ThinkSystem::Path) => "path",
      Self::Think(ThinkSystem::Intent) => "intent",
      Self::Act(ActSystem::Interact) => "interact",
      Self::Act(ActSystem::Obstacles) => "obstacles",
      Self::Act(ActSystem::Knockdowns) => "knockdowns",
      Self::Act(ActSystem::Movement) => "movement",
      Self::Act(ActSystem::Weapons) => "weapons",
      Self::Resolve(ResolveSystem::Ballistics) => "ballistics",
      Self::Resolve(ResolveSystem::Effects) => "effects",
      Self::Resolve(ResolveSystem::Uses) => "uses",
      Self::Resolve(ResolveSystem::Health) => "health",
      Self::Resolve(ResolveSystem::Knockback) => "knockback",
      Self::Resolve(ResolveSystem::Stagger) => "stagger",
      Self::Resolve(ResolveSystem::Death) => "death",
      Self::Resolve(ResolveSystem::Vitals) => "vitals",
      Self::Simulate(SimulateSystem::Sound) => "sound",
      Self::Simulate(SimulateSystem::Physics) => "physics step",
      Self::Simulate(SimulateSystem::Time) => "game time",
      Self::Simulate(SimulateSystem::Alife) => "alife",
      Self::Simulate(SimulateSystem::ReadAhead) => "read ahead",
      Self::Simulate(SimulateSystem::Animation) => "animation",
      Self::Simulate(SimulateSystem::Body) => "body",
      Self::ScriptUpdate => "script update",
      Self::Perceive => "perceive",
      Self::Publish => "publish",
    })
  }
}
