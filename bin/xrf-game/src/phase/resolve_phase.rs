use xrf_error::XrfResult;
use xrf_game_ballistics::{Ballistics, BallisticsContext};
use xrf_game_combat::Hit;
use xrf_game_effects::{Effects, EffectsContext};
use xrf_game_health::{CreatureMedicine, Health, HealthContext};
use xrf_game_inventory::Inventory;
use xrf_game_loop::LoopTime;
use xrf_game_movement::MovementEvent;
use xrf_game_vitals::{StaminaLoss, Vitals, VitalsContext};

use crate::hit::game_bullet_targets::GameBulletTargets;
use crate::hit::game_creature_equipment::GameCreatureEquipment;
use crate::phase::resolve_system::ResolveSystem;
use crate::state::game_state::GameState;

/// The resolve phase as the writer of its channels: only its step holds one, so no other phase writes them.
#[derive(Debug)]
pub struct ResolvePhase {
  _private: (),
}

impl GameState {
  /// Steps resolve `system`: bullets fly, the tick's shots included, and meet faces and bodies; or effects count down
  /// and come off, before anything reads the modifiers they put on, as `UpdateBoosters` runs before the condition
  /// updates; or the items creatures use take a use and put their effects on; or the tick's hits, bullets on bodies and
  /// movers' crashes, pass their targets' before-hit guards and take health, the medicines of the uses give it, telling
  /// what each took and each death, and firing the hit and death callbacks; or the actor hungers and sobers and stamina
  /// spends what movers exerted and what hits cost and gains what medicines gave, as `CActorCondition` updates its power after the
  /// hits of its frame.
  pub(crate) fn step_resolve(&mut self, system: ResolveSystem, time: &LoopTime) -> XrfResult<()> {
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
              bodies: &self.world.stores.bodies,
              hit_boxes: &self.static_data.hit_boxes,
              motions: &self.world.stores.animation.motions,
              objects: &self.world.objects,
              time: *time,
            },
            hits: self.channels.bullet_hits.write(&phase),
          },
        )?;
      }
      ResolveSystem::Effects => {
        xrf_profiler::scope!("effects");

        Effects::step(
          time,
          EffectsContext {
            definitions: &self.static_data.effects,
            registry: &self.static_data.attributes,
            active: &mut self.world.stores.effects,
            attributes: &mut self.world.stores.attributes,
            events: self.channels.effect_events.write(&phase),
            tick: time.tick,
          },
        );
      }
      ResolveSystem::Uses => {
        xrf_profiler::scope!("uses");

        self.step_uses(&phase, time.tick);
      }
      ResolveSystem::Health => {
        xrf_profiler::scope!("health");

        // Crashes first, as movers moved before anything fired.
        let crashes = self
          .channels
          .movement_events
          .get()
          .iter()
          .filter_map(|told| match told.event {
            MovementEvent::Landing(landing) => landing.crash.map(|crash| Self::get_crash_hit(told.mover, crash)),
            MovementEvent::Step(_) | MovementEvent::Jump(_) => None,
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
        let medicines: Vec<CreatureMedicine> = self
          .channels
          .medicines
          .get()
          .iter()
          .map(|medicine| CreatureMedicine {
            creature: medicine.creature,
            health: medicine.health,
            wounds: medicine.wounds,
          })
          .collect();

        Health::step(
          time,
          HealthContext {
            configs: &self.static_data.health,
            visuals: &self.static_data.health_visuals,
            stores: &mut self.world.stores.health,
            registry: &self.static_data.attributes,
            attributes: &mut self.world.stores.attributes,
            hits: self.channels.hits.get(),
            medicines: &medicines,
            objects: &mut self.world.objects,
            equipment: &GameCreatureEquipment {
              inventory: Inventory {
                config: &self.static_data.inventory,
                items: &self.static_data.items,
                stores: &self.world.stores.inventory,
              },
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
      ResolveSystem::Vitals => {
        xrf_profiler::scope!("vitals");

        let losses: Vec<StaminaLoss> = self
          .channels
          .damages
          .get()
          .iter()
          .filter(|damage| damage.power_lost > 0.0)
          .map(|damage| StaminaLoss {
            creature: damage.hit.target,
            amount: damage.power_lost,
          })
          // A medicine's power is `ChangePower` on the same delta a hit's loss is.
          .chain(
            self
              .channels
              .medicines
              .get()
              .iter()
              .filter(|medicine| medicine.power != 0.0)
              .map(|medicine| StaminaLoss {
                creature: medicine.creature,
                amount: -medicine.power,
              }),
          )
          .collect();

        Vitals::step(VitalsContext {
          config: &self.static_data.stamina,
          metabolism: &self.static_data.metabolism,
          registry: &self.static_data.attributes,
          attributes: &mut self.world.stores.attributes,
          stamina: &mut self.world.stores.stamina,
          exertions: self.channels.exertions.get(),
          losses: &losses,
          game_step: time.step.mul_f32(self.progress.time.get_clock().factor),
          tick: time.tick,
        });
      }
    }

    Ok(())
  }
}
