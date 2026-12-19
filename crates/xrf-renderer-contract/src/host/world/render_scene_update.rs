use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_core::ProxyHandle;
use xrf_visual::{LightDescription, SectorMeasure};

use crate::host::level::part::render_level_part::RenderLevelPart;
use crate::host::level::particles::placed_effect::PlacedEffect;
use crate::host::level::spawn::model::static_model_place::StaticModelPlace;
use crate::host::level::spawn::model::static_object_lighting::StaticObjectLighting;
use crate::host::level::spawn::model::static_object_transform::StaticObjectTransform;
use crate::host::world::handle::render_emitter::RenderEmitter;
use crate::host::world::handle::render_model::RenderModel;
use crate::host::world::handle::render_object::RenderObject;
use crate::host::world::handle::render_placed_light::RenderPlacedLight;
use crate::host::world::handle::render_sector::RenderSector;
use crate::model::static_model::StaticModel;
use crate::model::static_sector::StaticSector;

/// One change the world posts to a level's scene, applied at the start of the frame it arrives with: an add carries
/// the handle the world allocated for it, which its later updates and its remove name; a part replaces the one it is.
pub enum RenderSceneUpdate {
  /// Sizes the scene's geometry once for the sectors it is about to take in, posted before the first of them.
  ReserveSectors(SectorMeasure),
  AddSector {
    handle: ProxyHandle<RenderSector>,
    sector: Box<StaticSector>,
  },
  AddModel {
    handle: ProxyHandle<RenderModel>,
    model: StaticModel,
  },
  /// Takes a model out with every object still standing as it.
  RemoveModel(ProxyHandle<RenderModel>),
  AddObject {
    handle: ProxyHandle<RenderObject>,
    model: ProxyHandle<RenderModel>,
    place: StaticModelPlace,
  },
  RemoveObject(ProxyHandle<RenderObject>),
  /// This frame's transforms of the movable objects that moved. Movable transforms touch no scene cache, so this is not
  /// a content change; static objects are never updated.
  UpdateTransforms(Vec<StaticObjectTransform>),
  /// This frame's lighting of the movable objects whose lighting changed. Lighting moves no shadow, so this is
  /// neither a content change nor a movable one; static objects are never updated.
  UpdateLighting(Vec<StaticObjectLighting>),
  /// A part of the level, once read whole, in place of any read before.
  SetPart(RenderLevelPart),
  /// A particle emitter, where it stands in engine space, which particles run in, and the seed its effects' runs start
  /// from, nothing playing at it yet. A first-person one stands at its true place all the same, its particles drawn
  /// through the first-person lens among the first-person objects, and in no view without that lens.
  AddEmitter {
    handle: ProxyHandle<RenderEmitter>,
    transform: Mat4,
    seed: i32,
    is_first_person: bool,
  },
  /// Takes an emitter out with whatever plays at it.
  RemoveEmitter(ProxyHandle<RenderEmitter>),
  /// Plays an effect at an emitter unless one plays in that slot already.
  PlayEffect {
    handle: ProxyHandle<RenderEmitter>,
    effect: PlacedEffect,
    name: String,
  },
  /// Stops an effect: deferred, its particles live on; otherwise they go with it.
  StopEffect {
    handle: ProxyHandle<RenderEmitter>,
    effect: PlacedEffect,
    is_deferred: bool,
  },
  /// Moves an emitter and every effect at it, their sources taking on its velocity, both in engine space.
  MoveEmitter {
    handle: ProxyHandle<RenderEmitter>,
    transform: Mat4,
    velocity: Vec3,
  },
  /// Moves one effect's sources at a velocity where its emitter stands, as a campfire's wind carries its idle ones.
  CarryEffect {
    handle: ProxyHandle<RenderEmitter>,
    effect: PlacedEffect,
    velocity: Vec3,
  },
  /// Places a light beside the level's own, or replaces the one at its handle: lit as they are, never shadowed.
  SetLight {
    handle: ProxyHandle<RenderPlacedLight>,
    light: LightDescription,
  },
  /// Takes a placed light out.
  RemoveLight(ProxyHandle<RenderPlacedLight>),
  /// A skinned object's bone matrices this frame, three rows a bone, and the last frame's beside them.
  PoseObject {
    handle: ProxyHandle<RenderObject>,
    current: Vec<[Vec4; 3]>,
    previous: Vec<[Vec4; 3]>,
  },
}
