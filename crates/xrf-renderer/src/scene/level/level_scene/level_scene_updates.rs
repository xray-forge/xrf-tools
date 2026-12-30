use std::sync::Arc;

use xrf_renderer_contract::{RenderLevelPart, RenderModelFailure, RenderSceneUpdate};

use crate::frame::time_slicing::time_slice::TimeSlice;
use crate::scene::level::ai_map::ai_map_level::AiMapLevel;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::level::load::level_posted_sector::LevelPostedSector;
use crate::scene::level::page::helpers::level_helpers::LevelHelpers;
use crate::scene::level::particles::placed::particle_emitter_proxy::ParticleEmitterProxy;
use crate::scene::level::particles::placed::particle_stop::ParticleStop;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::texture::texture_cache::TextureCache;

impl LevelScene {
  /// Queues the frame's updates in the order posted. Sectors and their geometry's growth go to the loader threads at
  /// once, since no other update needs them.
  pub(super) fn post(&mut self, context: &mut StaticItemContext<'_>, updates: Vec<RenderSceneUpdate>) {
    xrf_profiler::scope!("post updates");

    for update in updates {
      if matches!(
        update,
        RenderSceneUpdate::AddSector { .. } | RenderSceneUpdate::ReserveGeometry(_)
      ) {
        self.apply(context, update);
      } else {
        self.updates.push(update);
      }
    }
  }

  /// Applies the queued updates in the order posted: all of them in play, and those that fit `slice` while the level
  /// loads.
  pub(super) fn apply_updates(&mut self, context: &mut StaticItemContext<'_>, slice: &TimeSlice) {
    xrf_profiler::scope!("apply updates");

    let is_loading: bool = self.is_loading();

    while !(is_loading && slice.is_over()) {
      let Some(update) = self.updates.pop() else {
        return;
      };

      self.apply(context, update);
    }
  }

  /// Applies one update.
  fn apply(&mut self, context: &mut StaticItemContext<'_>, update: RenderSceneUpdate) {
    match update {
      RenderSceneUpdate::AddSector { handle, sector } => self.staging.submit(
        &self.workers,
        context.textures.get_uploads(),
        LevelPostedSector {
          handle,
          sector: *sector,
          source: Arc::clone(&self.source),
          is_traced: self.trace.is_some(),
        },
      ),
      RenderSceneUpdate::ReserveGeometry(size) => {
        xrf_profiler::scope!("reserve geometry");

        match self.statics.geometry.plan_reserve(&context.device.limits(), &size) {
          Ok(plans) => {
            log::info!(
              "Native viewport geometry sized for the level: {} baked and {} instanced vertices, {} indices",
              size.baked_vertices,
              size.instance_vertices,
              size.indices
            );
            self
              .geometry
              .submit(&self.workers, context.textures.get_uploads(), plans);
          }
          Err(error) => {
            log::warn!("Native viewport could not size its geometry for the level, it grows as sectors land: {error}");
          }
        }
      }
      RenderSceneUpdate::AddModel { handle, model } => {
        xrf_profiler::scope!("add model");

        match self.statics.add_model(context, handle, &model) {
          Ok(()) => self.unsettled_models.push(handle),
          Err(error) => {
            log::warn!("Native viewport could not add a spawned model: {error}");

            self.model_failures.push(RenderModelFailure {
              handle,
              reason: error.to_string(),
            });
          }
        }
      }
      RenderSceneUpdate::RemoveModel(handle) => {
        self.statics.remove_model(handle);
        self.unsettled_models.retain(|unsettled| *unsettled != handle);
      }
      // A refused model is reported with its objects, so the world removes them.
      RenderSceneUpdate::AddObject { model, .. }
        if self.model_failures.iter().any(|failure| failure.handle == model) => {}
      RenderSceneUpdate::AddObject { handle, model, place } => {
        xrf_profiler::scope!("add object");

        if let Err(error) = self
          .statics
          .add_object(context.device, context.encoder, handle, model, &place)
        {
          log::warn!(
            "Native viewport could not stand spawned object {}: {error}",
            place.object
          );
        }
      }
      RenderSceneUpdate::RemoveObject(handle) => {
        self.statics.remove_object(handle);
      }
      RenderSceneUpdate::UpdateTransforms(updates) => self.statics.update_transforms(&updates),
      RenderSceneUpdate::UpdateLighting(updates) => self.statics.update_lighting(&updates),
      RenderSceneUpdate::SetPart(part) => match part {
        RenderLevelPart::Lights(lights) => {
          xrf_profiler::scope!("add lights");

          self.lights.add_lights(lights, context.textures, context.source);
        }
        RenderLevelPart::Grass(details) => {
          xrf_profiler::scope!("replace grass");

          self
            .grass
            .replace(context.device, &self.workers, details, context.textures, context.source);
        }
        RenderLevelPart::Helpers(helpers) => {
          self
            .staged_helpers
            .stage(&self.workers, "helpers", move || LevelHelpers::new(helpers));
        }
        RenderLevelPart::Particles(definitions) => {
          xrf_profiler::scope!("add particle definitions");

          self
            .particles
            .add_definitions(context.device, context.textures, context.source, definitions);
        }
        RenderLevelPart::AiMap(map) => {
          let device: wgpu::Device = context.device.clone();

          self.staged_ai_map.stage(&self.workers, "AI map", move || {
            map.and_then(|map| AiMapLevel::new(&device, &map))
          });
        }
      },
      RenderSceneUpdate::AddEmitter {
        handle,
        transform,
        seed,
        is_first_person,
      } => self
        .particles
        .add_emitter(handle, ParticleEmitterProxy::new(transform, seed, is_first_person)),
      RenderSceneUpdate::RemoveEmitter(handle) => self.particles.remove_emitter(handle),
      RenderSceneUpdate::PlayEffect { handle, effect, name } => {
        self.particles.play(handle, effect, &name, self.engine_time);
      }
      RenderSceneUpdate::StopEffect {
        handle,
        effect,
        is_deferred,
      } => self.particles.stop(handle, effect, ParticleStop::of(is_deferred)),
      RenderSceneUpdate::MoveEmitter {
        handle,
        transform,
        velocity,
      } => self.particles.move_emitter(handle, transform, velocity),
      RenderSceneUpdate::CarryEffect {
        handle,
        effect,
        velocity,
      } => self.particles.carry(handle, effect, velocity),
      RenderSceneUpdate::SetLight { handle, light } => {
        self.lights.set_placed(handle, light, context.textures, context.source);
      }
      RenderSceneUpdate::RemoveLight(handle) => self.lights.remove_placed(handle),
      RenderSceneUpdate::PoseObject {
        handle,
        current,
        previous,
      } => self.statics.write_pose(handle, &current, &previous),
    }
  }

  /// Moves the models whose every texture was uploaded or failed to the feedback for the world.
  pub(super) fn settle_models(&mut self, textures: &TextureCache) {
    let Self {
      statics,
      unsettled_models,
      settled_models,
      ..
    } = self;

    unsettled_models.retain(|handle| {
      let is_settled: bool = textures.is_settled(statics.list_model_texture_slots(*handle));

      if is_settled {
        settled_models.push(*handle);
      }

      !is_settled
    });
  }

  /// Takes the posted parts the loader threads have built: the grass, the AI map and the helpers.
  pub(super) fn take_staged_parts(&mut self) {
    self.grass.take_staged();

    if let Some(ai_map) = self.staged_ai_map.take() {
      self.ai_map = ai_map;

      if let Some(level) = &self.ai_map {
        log::info!("Native viewport AI map {} nodes", level.get_node_count());
      }
    }

    if let Some(helpers) = self.staged_helpers.take() {
      let version: u64 = self.helpers.version + 1;

      self.helpers = helpers;
      self.helpers.version = version;
    }
  }
}
