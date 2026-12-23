use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::{Alife, AlifeContext};
use xrf_game_animation::{AnimationStores, CreatureMotions, CreatureMotionsContext};
use xrf_game_body::CreatureBodiesContext;
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_movement::Mover;
use xrf_game_sound::{MaterialContact, MaterialSounds, MaterialSoundsContext};
use xrf_game_world::GameWorld;
use xrf_math::glam::Vec3;

use crate::body::creature_poser::CreaturePoser;
use crate::phase::simulate_system::SimulateSystem;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// The simulate phase as the writer of its channels: only its step holds one, so no other phase writes them.
#[derive(Debug)]
pub(crate) struct SimulatePhase {
  _private: (),
}

impl GameState {
  /// Steps simulate `system` with the context built from its fields. A-Life's events are handed on after its own hooks
  /// heard them.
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
        // Lent out of the stores, whose movers, falls and staggers lead the motions.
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

        bodies.step(
          time,
          CreatureBodiesContext {
            objects,
            models: self.caches.body_models_mut(),
          },
        )?;

        // The visuals of the bodies given this tick, read ahead of their first hit, which then finds them read.
        let given = bodies.get_bodies().iter_changed_since(time.tick).map(|(_, body)| body);

        self
          .caches
          .get_health_visuals(self.static_data.configs.as_deref(), given);

        // Last, as those off their feet lie by their falls and the motions held.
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
    }

    Ok(())
  }
}
