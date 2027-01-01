use xrf_collections::OrderedMap;
use xrf_error::XrfResult;
use xrf_game_attributes::{AttributeSource, AttributeSources};
use xrf_game_ballistics::{Ballistics, BallisticsContext, BlastTarget, ExplosionContext, Explosions};
use xrf_game_behaviour::{StaggerContext, Staggers};
use xrf_game_contract::Hit;
use xrf_game_health::{Health, HealthContext, HealthOverrides};
use xrf_game_inventory::Inventory;
use xrf_game_loop::LoopTime;
use xrf_game_movement::{MovementEvent, MovementMode};
use xrf_game_objects::ObjectId;
use xrf_game_script::AnsweredHits;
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

/// Writer token of the resolve phase's channels: only this phase's step holds one, so no other phase writes them.
#[derive(Debug)]
pub(crate) struct ResolvePhase {
  _private: (),
}

impl GameState {
  /// Steps resolve `system`, as [`ResolveSystem`] describes each. Health first asks the scripts about each hit. After
  /// it, the dead leave their squads, and then the scripts are told of the hits, those refused too, and the deaths.
  pub(crate) fn step_resolve(&mut self, system: ResolveSystem, time: &LoopTime) -> XrfResult<()> {
    let phase: ResolvePhase = ResolvePhase { _private: () };

    match system {
      ResolveSystem::Projectiles => {
        self.launch_projectiles(time.tick)?;
        self.step_projectiles(time)?;
      }
      ResolveSystem::Ballistics => {
        let blast_targets: Vec<BlastTarget> = self.find_blast_targets();

        // Before the bullets fly, so that fragments leave at once.
        Explosions::step(
          time,
          &mut ExplosionContext {
            definitions: &self.static_data.explosions,
            damage_types: self.static_data.damage_types.get_names(),
            materials: &self.static_data.bullet_materials,
            explosions: &mut self.world.stores.explosions,
            random: &mut self.world.random,
            physics: &self.level.physics,
            targets: &blast_targets,
            hits: self.channels.blast_hits.write(&phase),
            bullets: &mut self.world.stores.bullets,
            cues: self.channels.explosion_cues.write(&phase),
            exploded: self.channels.explosions.write(&phase),
          },
        )?;
        self.world.stores.detonate_projectiles(
          &self.static_data,
          &self.world.objects,
          self.channels.blast_hits.write(&phase),
          time.tick,
        );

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

        let strike_hits: Vec<Hit> = self.find_strike_hits(time)?;

        self.channels.strike_hits.write(&phase).extend(strike_hits);
      }
      ResolveSystem::Effects => self.step_effects(&phase, time),
      ResolveSystem::Uses => self.step_uses(&phase, time),
      ResolveSystem::Health => {
        let asked: Vec<Hit> = self.take_asked_hits(time.tick);
        // Crashes first, then strikes, since movement and strikes come before firing.
        let crashes = self
          .channels
          .movement_events
          .get()
          .iter()
          .filter_map(|told| match told.event {
            MovementEvent::Landing(landing) => self.find_crash_hit(told.mover, landing.crash?),
            MovementEvent::Step(_) | MovementEvent::Jump(_) => None,
          });
        let bullets = self
          .channels
          .bullet_hits
          .get()
          .iter()
          .filter_map(|hit| self.find_creature_hit(hit));
        let hits: Vec<Hit> = crashes
          .chain(self.channels.creature_strikes.get().iter().cloned())
          .chain(self.channels.strike_hits.get().iter().cloned())
          .chain(bullets)
          .chain(self.channels.blast_hits.get().iter().cloned())
          .chain(asked)
          .collect();
        let AnsweredHits { kept, refused } = self.ask_before_hits(hits, time.tick);

        self.channels.hits.write(&phase).extend(kept);
        self.channels.refused_hits.write(&phase).extend(refused);

        let inventory: Inventory<'_> = self.static_data.get_inventory(&self.world.stores.inventory);
        let worn: [&dyn AttributeSource; 1] = [&inventory];
        let sources: AttributeSources<'_> = AttributeSources::new(&self.static_data.attributes, &worn);
        let overrides: HealthOverrides<'_> = self.difficulty.get_health_overrides(self.world.player);

        Health::step(
          time,
          HealthContext {
            configs: &self.static_data.health,
            overrides: Some(overrides),
            stores: &mut self.world.stores.health,
            sources,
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
        self.step_squad_deaths(time.tick);
        self.fire_health_handlers(time.tick);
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
          .filter(|damage| damage.harm.power_lost > 0.0)
          .map(|damage| StaminaLoss {
            creature: damage.hit.target,
            amount: damage.harm.power_lost,
          })
          .collect();

        let inventory: Inventory<'_> = self.static_data.get_inventory(&self.world.stores.inventory);

        Vitals::step(VitalsContext {
          config: &self.static_data.stamina,
          metabolism: &self.static_data.metabolism,
          sources: AttributeSources::new(&self.static_data.attributes, &[&inventory]),
          objects: &self.world.objects,
          attributes: &mut self.world.stores.attributes,
          stamina: &mut self.world.stores.stamina,
          exertions: self.channels.exertions.get(),
          losses: &losses,
          changes: self.channels.attribute_changes.get(),
          game_step: time.step.mul_f32(self.progress.time.get_clock().factor),
          tick: time.tick,
        });
        // Last, because a limp depends on both health and stamina.
        self.step_limp(time.tick);
      }
    }

    Ok(())
  }

  /// Applies the wear of the tick's hits to creatures left standing, and staggers those worn enough or requested to.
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
