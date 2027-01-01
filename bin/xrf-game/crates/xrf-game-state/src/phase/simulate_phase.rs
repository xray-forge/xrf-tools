use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::{Alife, AlifeContext};
use xrf_game_animation::{AnimationStores, CreatureMotions, CreatureMotionsContext};
use xrf_game_body::CreatureBodiesContext;
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_movement::{MovementEvent, Mover};
use xrf_game_objects::ObjectId;
use xrf_game_sound::{MaterialContact, MaterialContactKind, MaterialSounds, MaterialSoundsContext};
use xrf_game_volumes::{Volumes, VolumesContext};
use xrf_game_world::GameWorld;
use xrf_job::parallel::ThreadPool;
use xrf_math::glam::Vec3;

use crate::body::creature_poser::CreaturePoser;
use crate::phase::simulate_system::SimulateSystem;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// Writer token of the simulate phase's channels: only this phase's step holds one, so no other phase writes them.
#[derive(Debug)]
pub(crate) struct SimulatePhase {
  _private: (),
}

impl GameState {
  /// Steps simulate `system`, as [`SimulateSystem`] describes each. A-Life's events are reported after its own hooks
  /// ran.
  pub(crate) fn step_simulate(&mut self, system: SimulateSystem, time: &LoopTime) -> XrfResult<()> {
    let phase: SimulatePhase = SimulatePhase { _private: () };

    match system {
      SimulateSystem::Sound => {
        let contacts: Vec<MaterialContact> = self
          .channels
          .movement_events
          .get()
          .iter()
          .map(|told| Self::get_contact(told.mover, &told.event))
          .collect();
        let GameWorld { random, stores, .. } = &mut self.world;

        MaterialSounds::step(
          time,
          MaterialSoundsContext {
            table: &self.static_data.sound_table,
            config: &self.static_data.material_sounds,
            last_steps: &mut stores.last_steps,
            random,
            contacts: &contacts,
            hooks: &self.hooks.sound,
            cues: self.channels.contact_cues.write(&phase),
          },
        );
      }
      SimulateSystem::Physics => self.level.physics.step(time.step.as_secs_f32())?,
      SimulateSystem::Time => self.progress.time.step(time, ())?,
      SimulateSystem::Alife => {
        let GameWorld {
          objects,
          player,
          stores,
          ..
        } = &mut self.world;
        let actor: Vec3 = objects
          .get_records()
          .get(*player)
          .ok_or_else(|| XrfError::internal(format!("the game holds no record of its player {player}")))?
          .position;

        Alife::step(
          time,
          AlifeContext {
            settings: &self.static_data.alife,
            state: &mut stores.alife,
            objects,
            hooks: &self.hooks.alife,
            level: self.level.graph_level,
            actor,
            events: self.channels.alife_events.write(&phase),
          },
        )?;
      }
      SimulateSystem::Animation => {
        // Taken out of the stores, because the motions also read movers, falls and staggers from them.
        let mut animation: AnimationStores = std::mem::take(&mut self.world.stores.animation);

        CreatureMotions::step(
          time,
          CreatureMotionsContext {
            config: &self.static_data.animation,
            stores: &mut animation,
            objects: &self.world.objects,
            find_lead: &|id| self.world.stores.find_motion_lead(id, time),
            find_speed: &|id| {
              let mover: Option<&Mover> = self.world.stores.movers.get(id);

              mover.map_or(0.0, |mover| mover.get_velocity().with_y(0.0).length())
            },
            seed: self.world.random.get_seed(),
          },
        );
        self.world.stores.animation = animation;
      }
      SimulateSystem::ReadAhead => self.read_ahead(time.tick),
      SimulateSystem::Body => {
        let GameWorld { objects, stores, .. } = &mut self.world;
        let GameStores { bodies, .. } = stores;

        {
          xrf_profiler::scope!("step bodies");

          // A body's clips are in many files, read in parallel only on a pool.
          let pool: Option<&Arc<ThreadPool>> = self.pool.as_ref().filter(|_| bodies.needs_bodies(objects));
          let context: CreatureBodiesContext<'_> = CreatureBodiesContext {
            objects,
            models: self.caches.body_models_mut(),
          };

          match pool {
            Some(pool) => pool.install(|| bodies.step(time, context)),
            None => bodies.step(time, context),
          }?;
        }

        // Last, because lying bodies are posed by their falls and the motions just stepped.
        let GameStores {
          bodies,
          animation,
          knockdowns,
          ..
        } = &self.world.stores;

        self.caches.fallen_poses_mut().refresh(
          CreaturePoser {
            bodies,
            motions: &animation.motions,
            time: *time,
          },
          &self.world.objects,
          knockdowns,
        );
      }
      SimulateSystem::Volumes => {
        let GameWorld { objects, stores, .. } = &mut self.world;

        Volumes::step(VolumesContext {
          index: &mut self.level.volumes,
          occupants: &mut stores.volumes,
          objects,
          creatures: &mut stores.movers.iter().map(|(id, _)| id),
          events: self.channels.volume_events.write(&phase),
        });
      }
    }

    Ok(())
  }

  /// Returns the material contact of the movement `event` of `mover`, which chooses its sound.
  fn get_contact(mover: ObjectId, event: &MovementEvent) -> MaterialContact {
    let (kind, feet, material): (MaterialContactKind, Vec3, Option<u16>) = match *event {
      MovementEvent::Step(step) => (
        MaterialContactKind::Step {
          power: step.pace.get_step_power(),
        },
        step.feet,
        Some(step.material),
      ),
      MovementEvent::Jump(jump) => (MaterialContactKind::Jump, jump.feet, jump.material),
      MovementEvent::Landing(landing) => (
        MaterialContactKind::Landing { speed: landing.speed },
        landing.feet,
        landing.material,
      ),
    };

    MaterialContact {
      object: mover,
      kind,
      material,
      feet,
    }
  }
}
