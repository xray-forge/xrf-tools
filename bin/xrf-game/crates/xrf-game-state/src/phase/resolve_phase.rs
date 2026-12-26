use xrf_collections::OrderedMap;
use xrf_error::XrfResult;
use xrf_game_ballistics::{Ballistics, BallisticsContext, BlastContext, Blasts};
use xrf_game_behaviour::{StaggerContext, Staggers};
use xrf_game_body::CreatureBodies;
use xrf_game_contract::Hit;
use xrf_game_effects::{Effects, EffectsContext};
use xrf_game_health::{CreatureVisualConfigs, Health, HealthContext};
use xrf_game_loop::LoopTime;
use xrf_game_movement::{MovementEvent, MovementMode};
use xrf_game_objects::ObjectId;
use xrf_game_vitals::{StaminaLoss, Vitals, VitalsContext};
use xrf_game_world::GameWorld;
use xrf_math::glam::Vec3;

use crate::body::creature_poser::CreaturePoser;
use crate::body::game_knockdowns::GameKnockdowns;
use crate::hit::game_bullet_targets::GameBulletTargets;
use crate::hit::game_creature_equipment::GameCreatureEquipment;
use crate::phase::resolve_system::ResolveSystem;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// The resolve phase as the writer of its channels: only its step holds one, so no other phase writes them.
#[derive(Debug)]
pub(crate) struct ResolvePhase {
  _private: (),
}

impl GameState {
  /// Steps resolve `system`: bullets fly, the tick's shots included, and meet faces and bodies, and blasts go off; or
  /// effects count down and come off, before anything reads the modifiers they put on, as `UpdateBoosters` runs before
  /// the condition updates; or the items creatures use take a use and put their effects on; or the tick's hits, movers'
  /// crashes, creatures' strikes, bullets on bodies and blasts, pass their targets' before-hit guards and take health,
  /// the uses' instant changes give it, telling what each took and each death, and firing the hit and death callbacks;
  /// or those hits shove and knock down who lives and drop the dead; or they stagger those still standing; or the actor
  /// hungers and sobers and stamina spends what movers exerted and what hits cost and gains what items gave, as
  /// `CActorCondition` updates its power after the hits of its frame.
  pub(crate) fn step_resolve(&mut self, system: ResolveSystem, time: &LoopTime) -> XrfResult<()> {
    let phase: ResolvePhase = ResolvePhase { _private: () };

    match system {
      ResolveSystem::Ballistics => {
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
              poser: CreaturePoser {
                bodies: &self.world.stores.bodies,
                motions: &self.world.stores.animation.motions,
                time: *time,
              },
              body_models: self.caches.get_body_models(),
              knockdowns: &self.world.stores.knockdowns,
              fallen_poses: self.caches.get_fallen_poses(),
              objects: &self.world.objects,
            },
            player: Some(self.world.player).filter(|player| self.world.objects.is_alive(*player)),
            hits: self.channels.bullet_hits.write(&phase),
          },
        )?;

        Blasts::step(BlastContext {
          configs: &self.static_data.blasts,
          materials: &self.static_data.bullet_materials,
          physics: &self.level.physics,
          targets: &self.find_blast_targets(),
          blasts: &mut self.world.stores.blasts,
          hits: self.channels.blast_hits.write(&phase),
        })?;
      }
      ResolveSystem::Effects => Effects::step(
        time,
        EffectsContext {
          definitions: &self.static_data.effects,
          registry: &self.static_data.attributes,
          active: &mut self.world.stores.effects,
          attributes: &mut self.world.stores.attributes,
          events: self.channels.effect_events.write(&phase),
          changes: self.channels.attribute_changes.write(&phase),
          tick: time.tick,
        },
      ),
      ResolveSystem::Uses => self.step_uses(&phase, time.tick),
      ResolveSystem::Health => {
        // Crashes first, then what creatures struck, as movers moved and struck before anything fired.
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
        let hits: Vec<Hit> = crashes
          .chain(self.channels.strikes.get().iter().cloned())
          .chain(bullets)
          .chain(self.channels.blast_hits.get().iter().cloned())
          .collect();
        let hits: Vec<Hit> = self.guard_hits(hits, time.tick);

        self.channels.hits.write(&phase).extend(hits);

        // Each target's visual is read before its hit weighs it, so a creature loaded with its body weighs as one
        // given its body in play.
        let bodies: &CreatureBodies = &self.world.stores.bodies;
        let targets = self.channels.hits.get().iter().filter_map(|hit| bodies.get(hit.target));
        let visuals: &CreatureVisualConfigs = self
          .caches
          .get_health_visuals(self.static_data.configs.as_deref(), targets);

        Health::step(
          time,
          HealthContext {
            configs: &self.static_data.health,
            visuals,
            stores: &mut self.world.stores.health,
            registry: &self.static_data.attributes,
            attributes: &mut self.world.stores.attributes,
            hits: self.channels.hits.get(),
            changes: self.channels.attribute_changes.get(),
            objects: &mut self.world.objects,
            equipment: &GameCreatureEquipment::new(&self.static_data, &self.world.stores.inventory),
            hooks: &self.hooks.health,
            damages: self.channels.damages.write(&phase),
            deaths: self.channels.deaths.write(&phase),
            random: &mut self.world.random,
            game_step: time.step.mul_f32(self.progress.time.get_clock().factor),
          },
        );
        self.fire_health_callbacks(time.tick);
      }
      ResolveSystem::Knockback => {
        let asked: OrderedMap<ObjectId, Vec3> = self.world.stores.take_requests(time.tick, |row| {
          row.knockdown?;
          row.knockdown.take()
        });
        let knockdowns: GameKnockdowns<'_> = GameKnockdowns {
          world: &mut self.world,
          level: &mut self.level,
          static_data: &self.static_data,
          time: *time,
        };

        knockdowns.knock_back(self.channels.hits.get(), &asked)?;
      }
      ResolveSystem::Stagger => self.step_staggers(time),
      ResolveSystem::Death => self.step_deaths(time),
      ResolveSystem::Vitals => {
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
          .collect();

        Vitals::step(VitalsContext {
          config: &self.static_data.stamina,
          metabolism: &self.static_data.metabolism,
          registry: &self.static_data.attributes,
          attributes: &mut self.world.stores.attributes,
          stamina: &mut self.world.stores.stamina,
          exertions: self.channels.exertions.get(),
          losses: &losses,
          changes: self.channels.attribute_changes.get(),
          game_step: time.step.mul_f32(self.progress.time.get_clock().factor),
          tick: time.tick,
        });
        // Last, as a limp is of the health and the stamina both.
        self.step_limp(time.tick);
      }
    }

    Ok(())
  }

  /// Wears down those the tick's hits left standing, and has those worn enough or asked to stagger do so.
  fn step_staggers(&mut self, time: &LoopTime) {
    let asked: Vec<ObjectId> = self
      .world
      .stores
      .take_requests(time.tick, |row| {
        row.stagger.then(|| {
          row.stagger = false;
        })
      })
      .into_keys()
      .collect();
    let GameWorld {
      objects,
      random,
      stores: GameStores {
        staggers,
        movers,
        bodies,
        ..
      },
      ..
    } = &mut self.world;

    Staggers::step(
      time,
      StaggerContext {
        definitions: &self.static_data.staggers,
        hits: self.channels.hits.get(),
        asked: &asked,
        staggers,
        objects,
        random,
        is_standing: &|id| {
          movers
            .get(id)
            .is_some_and(|mover| mover.get_mode() == MovementMode::NavWalk)
        },
        find_length: &|id, motion| bodies.get(id)?.model.find_motion_length(motion),
      },
    );
  }
}
