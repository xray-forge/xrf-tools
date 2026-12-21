use xrf_renderer_contract::{RenderLevelPart, RenderModelFailure, RenderSceneUpdate};

use crate::feature::scene::ai_map::ai_map_level::AiMapLevel;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::level::page::helpers::level_helpers::LevelHelpers;
use crate::scene::level::particles::placed::particle_emitter_proxy::ParticleEmitterProxy;
use crate::scene::level::particles::placed::particle_stop::ParticleStop;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;

impl LevelScene {
  /// Applies what the world posted this frame, in the order posted, the sectors queued to be taken in.
  pub(super) fn apply(&mut self, context: &mut StaticItemContext<'_>, updates: Vec<RenderSceneUpdate>) {
    for update in updates {
      match update {
        RenderSceneUpdate::ReserveGeometry(size) => {
          match self.statics.geometry.reserve(context.device, context.queue, &size) {
            Ok(()) => log::info!(
              "Native viewport geometry sized for the level: {} baked and {} instanced vertices, {} indices",
              size.baked_vertices,
              size.instance_vertices,
              size.indices
            ),
            Err(error) => {
              log::warn!(
                "Native viewport could not size its geometry for the level, it grows as sectors land: {error}"
              );
            }
          }
        }
        RenderSceneUpdate::AddSector { handle, sector } => {
          self.staging.submit(
            context.textures.get_workers(),
            context.device,
            handle,
            *sector,
            &self.source,
          );
        }
        RenderSceneUpdate::AddModel { handle, model } => {
          if let Err(error) = self.statics.add_model(context, handle, &model) {
            log::warn!("Native viewport could not add a spawned model: {error}");

            self.model_failures.push(RenderModelFailure {
              handle,
              reason: error.to_string(),
            });
          }
        }
        RenderSceneUpdate::RemoveModel(handle) => {
          self.statics.remove_model(handle);
        }
        // The objects of a model refused are told back with it: the world takes them out.
        RenderSceneUpdate::AddObject { model, .. }
          if self.model_failures.iter().any(|failure| failure.handle == model) => {}
        RenderSceneUpdate::AddObject { handle, model, place } => {
          if let Err(error) = self
            .statics
            .add_object(context.device, context.queue, handle, model, &place)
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
          RenderLevelPart::Lights(lights) => self.lights.add_lights(lights, context.textures, context.source),
          RenderLevelPart::Grass(details) => {
            self
              .grass
              .replace(context.device, details, context.textures, context.source);
          }
          RenderLevelPart::Helpers(helpers) => {
            self.helpers = LevelHelpers::new(helpers, self.helpers.version + 1);
          }
          RenderLevelPart::Particles(definitions) => {
            self
              .particles
              .add_definitions(context.device, context.textures, context.source, definitions);
          }
          RenderLevelPart::AiMap(map) => {
            self.ai_map = map.and_then(|map| AiMapLevel::new(context.device, &map));

            if let Some(level) = &self.ai_map {
              log::info!("Native viewport AI map {} nodes", level.get_node_count());
            }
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
        RenderSceneUpdate::SetLight { handle, light } => self.lights.set_placed(handle, light),
        RenderSceneUpdate::RemoveLight(handle) => self.lights.remove_placed(handle),
        RenderSceneUpdate::PoseObject {
          handle,
          current,
          previous,
        } => self.statics.write_pose(handle, &current, &previous),
      }
    }
  }
}
