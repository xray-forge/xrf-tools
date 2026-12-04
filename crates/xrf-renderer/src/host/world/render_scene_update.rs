use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_core::ProxyHandle;
use xrf_visual::{LightDescription, SectorPackage};

use crate::host::level::part::render_level_part::RenderLevelPart;
use crate::host::level::particles::placed_effect::PlacedEffect;
use crate::host::level::spawn::model::static_model_place::StaticModelPlace;
use crate::host::level::spawn::model::static_object_lighting::StaticObjectLighting;
use crate::host::level::spawn::model::static_object_transform::StaticObjectTransform;
use crate::scene::level::lights::placed_light_proxy::PlacedLightProxy;
use crate::scene::level::particles::placed::particle_emitter_proxy::ParticleEmitterProxy;
use crate::scene::static_scene::item::model::static_model::StaticModel;
use crate::scene::static_scene::item::model::static_model_proxy::StaticModelProxy;
use crate::scene::static_scene::item::object::static_object_proxy::StaticObjectProxy;
use crate::scene::static_scene::item::static_sector_proxy::StaticSectorProxy;

/// One change the world posts to a level's scene, applied at the start of the frame it arrives with: an add carries
/// the handle the world allocated for it, which its later updates and its remove name; a part replaces the one it is.
pub enum RenderSceneUpdate {
  AddSector {
    handle: ProxyHandle<StaticSectorProxy>,
    package: SectorPackage,
  },
  AddModel {
    handle: ProxyHandle<StaticModelProxy>,
    model: StaticModel,
  },
  /// Takes a model out with every object still standing as it.
  RemoveModel(ProxyHandle<StaticModelProxy>),
  AddObject {
    handle: ProxyHandle<StaticObjectProxy>,
    model: ProxyHandle<StaticModelProxy>,
    place: StaticModelPlace,
  },
  RemoveObject(ProxyHandle<StaticObjectProxy>),
  /// This frame's transforms of the movable objects that moved. Movable transforms touch no scene cache, so this is not
  /// a content change; static objects are never updated.
  UpdateTransforms(Vec<StaticObjectTransform>),
  /// This frame's lighting of the movable objects whose lighting changed. Lighting moves no shadow, so this is
  /// neither a content change nor a movable one; static objects are never updated.
  UpdateLighting(Vec<StaticObjectLighting>),
  /// A part of the level, once read whole, in place of any read before.
  SetPart(RenderLevelPart),
  /// A particle emitter, where it stands in engine space, which particles run in, and the seed its effects' runs start
  /// from, nothing playing at it yet.
  AddEmitter {
    handle: ProxyHandle<ParticleEmitterProxy>,
    transform: Mat4,
    seed: i32,
  },
  /// Takes an emitter out with whatever plays at it.
  RemoveEmitter(ProxyHandle<ParticleEmitterProxy>),
  /// Plays an effect at an emitter unless one plays in that slot already.
  PlayEffect {
    handle: ProxyHandle<ParticleEmitterProxy>,
    effect: PlacedEffect,
    name: String,
  },
  /// Stops an effect: deferred, its particles live on; otherwise they go with it.
  StopEffect {
    handle: ProxyHandle<ParticleEmitterProxy>,
    effect: PlacedEffect,
    is_deferred: bool,
  },
  /// Moves an emitter and every effect at it, their sources taking on its velocity, both in engine space.
  MoveEmitter {
    handle: ProxyHandle<ParticleEmitterProxy>,
    transform: Mat4,
    velocity: Vec3,
  },
  /// Moves one effect's sources at a velocity where its emitter stands, as a campfire's wind carries its idle ones.
  CarryEffect {
    handle: ProxyHandle<ParticleEmitterProxy>,
    effect: PlacedEffect,
    velocity: Vec3,
  },
  /// Places a light beside the level's own, or replaces the one at its handle: lit as they are, never shadowed.
  SetLight {
    handle: ProxyHandle<PlacedLightProxy>,
    light: LightDescription,
  },
  /// Takes a placed light out.
  RemoveLight(ProxyHandle<PlacedLightProxy>),
  /// A skinned object's bone matrices this frame, three rows a bone, and the last frame's beside them.
  PoseObject {
    handle: ProxyHandle<StaticObjectProxy>,
    current: Vec<[Vec4; 3]>,
    previous: Vec<[Vec4; 3]>,
  },
}
