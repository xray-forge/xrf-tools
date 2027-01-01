use xrf_game_loop::LoopSpan;

use crate::phase::act_system::ActSystem;
use crate::phase::resolve_system::ResolveSystem;
use crate::phase::simulate_system::SimulateSystem;
use crate::phase::think_system::ThinkSystem;

/// Phase of a tick, in the loop's step order; most hold several systems. Each phase passes its results to later ones
/// through the tick's channels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameSystem {
  /// Opens the tick with empty channels, so a tick reads only its own results.
  Intake,
  /// Controllers decide what their creatures' bodies and weapons do this tick.
  Think(ThinkSystem),
  /// Bodies and hands act: creatures use what they look at, everyone moves, holders fire.
  Act(ActSystem),
  /// Results of the acts apply: bullets fly and hit, and hits take health.
  Resolve(ResolveSystem),
  /// The rest of the world advances: sounds, physics, time, A-Life, motions and bodies.
  Simulate(SimulateSystem),
  /// Binders of bound objects update, on the loop thread in id order.
  ScriptUpdate,
  /// Rules of the world run on what the tick brought.
  Logic,
  /// Creatures remember who struck them and whom they heard this tick, before Publish empties the channels.
  Perceive,
  /// The tick's channels become events and are left empty, and the clock moves on to the next tick.
  Publish,
}

impl GameSystem {
  /// Returns the span that times this system, whose name is also its profiler zone.
  pub(crate) const fn get_span(self) -> LoopSpan {
    LoopSpan::new(match self {
      Self::Intake => "intake",
      Self::Think(ThinkSystem::Patrol) => "patrol",
      Self::Think(ThinkSystem::Formation) => "formation",
      Self::Think(ThinkSystem::Crowd) => "crowd",
      Self::Think(ThinkSystem::GiveWay) => "give way",
      Self::Think(ThinkSystem::Attack) => "attack",
      Self::Think(ThinkSystem::Decide) => "decide",
      Self::Think(ThinkSystem::Path) => "path",
      Self::Think(ThinkSystem::Intent) => "intent",
      Self::Act(ActSystem::Interact) => "interact",
      Self::Act(ActSystem::Obstacles) => "obstacles",
      Self::Act(ActSystem::RigidBodies) => "rigid bodies",
      Self::Act(ActSystem::Knockdowns) => "knockdowns",
      Self::Act(ActSystem::Movement) => "movement",
      Self::Act(ActSystem::Equip) => "equip",
      Self::Act(ActSystem::Weapons) => "weapons",
      Self::Resolve(ResolveSystem::Projectiles) => "projectiles",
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
      Self::Simulate(SimulateSystem::Volumes) => "volumes",
      Self::ScriptUpdate => "script update",
      Self::Logic => "logic",
      Self::Perceive => "perceive",
      Self::Publish => "publish",
    })
  }
}
