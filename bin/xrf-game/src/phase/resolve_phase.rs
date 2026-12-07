use xrf_error::XrfResult;
use xrf_game_ballistics::{Ballistics, BallisticsContext};
use xrf_game_combat::Hit;
use xrf_game_health::{Health, HealthContext};
use xrf_game_loop::LoopTime;
use xrf_game_movement::MovementEvent;

use crate::hit::game_bullet_targets::GameBulletTargets;
use crate::hit::game_creature_equipment::GameCreatureEquipment;
use crate::phase::resolve_system::ResolveSystem;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;

/// The resolve phase as the writer of its channels: only its step holds one, so no other phase writes them.
#[derive(Debug)]
pub struct ResolvePhase {
  _private: (),
}

impl GameState {
  /// Steps resolve `system`: bullets fly, the tick's shots included, and meet faces and bodies; or the tick's hits,
  /// bullets on bodies and the player's crash, pass their targets' before-hit guards and take health, telling what
  /// each took and each death, and firing the hit and death callbacks.
  pub(crate) fn step_resolve(&mut self, system: ResolveSystem, time: &LoopTime, events: &[GameEvent]) -> XrfResult<()> {
    let phase: ResolvePhase = ResolvePhase { _private: () };

    match system {
      ResolveSystem::Ballistics => {
        xrf_profiler::scope!("ballistics");

        Ballistics::step(
          time,
          BallisticsContext {
            config: &self.static_data.ballistics,
            materials: &self.static_data.bullet_materials,
            bullets: &mut self.world.stores.bullets,
            random: &mut self.world.random,
            shots: self.channels.shots.get(),
            physics: &self.level.physics,
            targets: &GameBulletTargets {
              bodies: &self.bodies,
              hit_boxes: &self.static_data.hit_boxes,
              motions: &self.creature_motions,
              objects: &self.world.objects,
              time: *time,
            },
            hits: self.channels.bullet_hits.write(&phase),
          },
        )?;
      }
      ResolveSystem::Health => {
        xrf_profiler::scope!("health");

        // The crash first, as the player moved before anything fired.
        let crashes = events.iter().filter_map(|event| match event {
          GameEvent::Movement(MovementEvent::Landing(landing)) => landing.crash.map(|crash| self.get_crash_hit(crash)),
          _ => None,
        });
        let bullets = self
          .channels
          .bullet_hits
          .get()
          .iter()
          .filter_map(|hit| self.get_creature_hit(hit));
        let hits: Vec<Hit> = crashes.chain(bullets).collect();
        let hits: Vec<Hit> = self.guard_hits(hits, time.tick);

        self.channels.hits.write(&phase).extend(hits);
        Health::step(
          time,
          HealthContext {
            configs: &self.static_data.health,
            visuals: &self.static_data.health_visuals,
            stores: &mut self.world.stores.health,
            hits: self.channels.hits.get(),
            objects: &mut self.world.objects,
            equipment: &GameCreatureEquipment {
              inventory: &self.inventory,
            },
            hooks: &self.hooks.health,
            damages: self.channels.damages.write(&phase),
            deaths: self.channels.deaths.write(&phase),
            random: &mut self.world.random,
            game_step: time.step.mul_f32(self.progress.time.get_clock().factor),
          },
        );
        self.fire_health_callbacks(time.tick);
      }
    }

    Ok(())
  }
}
