use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::{Alife, AlifeContext, AlifeEvent};
use xrf_game_animation::{CreatureMotions, CreatureMotionsContext};
use xrf_game_body::CreatureBodiesContext;
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_navigation::{
  FormationContext, FormationSlots, Locomotion, LocomotionContext, Navigation, NavigationContext, PatrolContext,
  PatrolRoutes,
};
use xrf_game_sound::{MaterialContact, MaterialSounds, MaterialSoundsContext, SoundCue};
use xrf_game_world::GameWorld;
use xrf_math::glam::Vec3;

use crate::hit::game_health_visuals::GameHealthVisuals;
use crate::phase::simulate_system::SimulateSystem;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Steps simulate `system` with the context built from its fields. Events go to `events`, A-Life's after its own
  /// hooks heard them.
  pub(crate) fn step_simulate(
    &mut self,
    system: SimulateSystem,
    time: &LoopTime,
    events: &mut Vec<GameEvent>,
  ) -> XrfResult<()> {
    match system {
      SimulateSystem::Sound => {
        xrf_profiler::scope!("sound");

        let contacts: Vec<MaterialContact> = self
          .channels
          .movement_events
          .get()
          .iter()
          .map(|told| Self::get_contact(told.mover, &told.event))
          .collect();
        let mut cues: Vec<SoundCue> = Vec::new();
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
            cues: &mut cues,
          },
        );
        events.extend(cues.into_iter().map(GameEvent::Sound));
      }
      SimulateSystem::Patrol => {
        xrf_profiler::scope!("patrol");

        PatrolRoutes::step(
          time,
          PatrolContext {
            config: &self.static_data.navigation,
            stores: &mut self.world.stores.navigation,
            seed: self.world.random.get_seed(),
          },
        );
      }
      SimulateSystem::Formation => {
        xrf_profiler::scope!("formation");

        FormationSlots::step(
          time,
          FormationContext {
            config: &self.static_data.navigation,
            stores: &mut self.world.stores.navigation,
            objects: &self.world.objects,
          },
        );
      }
      SimulateSystem::Navigation => {
        xrf_profiler::scope!("navigation");

        Navigation::step(
          time,
          NavigationContext {
            stores: &mut self.world.stores.navigation,
            objects: &self.world.objects,
          },
        );
      }
      SimulateSystem::Locomotion => {
        xrf_profiler::scope!("locomotion");

        let GameWorld { objects, stores, .. } = &mut self.world;

        Locomotion::step(
          time,
          LocomotionContext {
            config: &self.static_data.navigation,
            stores: &stores.navigation,
            objects,
            navigation_grid: self.level.navigation_grid.as_ref(),
          },
        );
      }
      SimulateSystem::Physics => {
        xrf_profiler::scope!("physics step");

        self.level.physics.step(time.step.as_secs_f32())?;
      }
      SimulateSystem::Time => {
        xrf_profiler::scope!("game time");

        self.progress.time.step(time, ())?;
      }
      SimulateSystem::Alife => {
        xrf_profiler::scope!("alife");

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
        let mut alife_events: Vec<AlifeEvent> = Vec::new();

        Alife::step(
          time,
          AlifeContext {
            config: &self.static_data.alife,
            state: &mut stores.alife,
            objects,
            hooks: &self.hooks.alife,
            level: self.level.graph_level,
            actor,
            events: &mut alife_events,
          },
        )?;
        events.extend(alife_events.into_iter().map(GameEvent::Alife));
      }
      SimulateSystem::Animation => {
        xrf_profiler::scope!("animation");

        CreatureMotions::step(
          time,
          CreatureMotionsContext {
            config: &self.static_data.animation,
            stores: &mut self.world.stores.animation,
            objects: &self.world.objects,
            seed: self.world.random.get_seed(),
          },
        );
      }
      SimulateSystem::ReadAhead => {
        xrf_profiler::scope!("read ahead");

        self.read_ahead(time.tick);
      }
      SimulateSystem::Body => {
        xrf_profiler::scope!("body");

        let GameWorld { objects, stores, .. } = &mut self.world;
        let GameStores { bodies, .. } = stores;

        bodies.step(
          time,
          CreatureBodiesContext {
            objects,
            hit_boxes: &mut self.static_data.hit_boxes,
          },
        )?;

        if let Some(configs) = &self.static_data.configs {
          GameHealthVisuals { configs }.read_new((bodies, time.tick), &mut self.static_data.health_visuals);
        }
      }
    }

    Ok(())
  }
}
