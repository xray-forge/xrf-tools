use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_core::ProxyHandle;
use xrf_visual::LightDescription;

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
use crate::model::sector::static_sector::StaticSector;
use crate::model::sector::static_sector_size::StaticSectorSize;
use crate::model::static_model::StaticModel;

/// Change the world posts to a level's scene, applied at the start of the frame it arrives with.
///
/// An add carries the handle that the world allocated, which later updates and the remove use.
pub enum RenderSceneUpdate {
  /// Sizes the scene's geometry once for the coming sectors; posted before the first of them.
  ReserveGeometry(StaticSectorSize),
  AddSector {
    handle: ProxyHandle<RenderSector>,
    sector: Box<StaticSector>,
  },
  AddModel {
    handle: ProxyHandle<RenderModel>,
    model: StaticModel,
  },
  /// Removes a model and every object that uses it.
  RemoveModel(ProxyHandle<RenderModel>),
  AddObject {
    handle: ProxyHandle<RenderObject>,
    model: ProxyHandle<RenderModel>,
    place: StaticModelPlace,
  },
  RemoveObject(ProxyHandle<RenderObject>),
  /// Moves the movable objects whose transforms changed this frame, without touching any scene cache.
  ///
  /// Static objects are never updated.
  UpdateTransforms(Vec<StaticObjectTransform>),
  /// Updates the lighting of the movable objects for which it changed this frame, which redraws no shadow.
  ///
  /// Static objects are never updated.
  UpdateLighting(Vec<StaticObjectLighting>),
  /// Sets a completely read part of the level, replacing the one before.
  SetPart(RenderLevelPart),
  /// Adds a particle emitter at `transform` in engine space, with nothing playing; `seed` starts the runs of its
  /// effects.
  ///
  /// A first-person emitter also stands at its true place, but its particles are drawn through the first-person lens,
  /// and not at all in a view without one.
  AddEmitter {
    handle: ProxyHandle<RenderEmitter>,
    transform: Mat4,
    seed: i32,
    is_first_person: bool,
  },
  /// Removes an emitter and everything it plays.
  RemoveEmitter(ProxyHandle<RenderEmitter>),
  /// Plays an effect at an emitter unless its slot is already playing.
  PlayEffect {
    handle: ProxyHandle<RenderEmitter>,
    effect: PlacedEffect,
    name: String,
  },
  /// Stops an effect; with `is_deferred` its living particles stay, otherwise they vanish.
  StopEffect {
    handle: ProxyHandle<RenderEmitter>,
    effect: PlacedEffect,
    is_deferred: bool,
  },
  /// Moves an emitter with its effects and gives their sources `velocity`, both in engine space.
  MoveEmitter {
    handle: ProxyHandle<RenderEmitter>,
    transform: Mat4,
    velocity: Vec3,
  },
  /// Moves the sources of one effect at a velocity while the emitter stands still, as wind does with a campfire's
  /// flames.
  CarryEffect {
    handle: ProxyHandle<RenderEmitter>,
    effect: PlacedEffect,
    velocity: Vec3,
  },
  /// Places a light beside the level's own, or replaces the one at the handle. One that casts shadows keeps its kind,
  /// range and near plane at its handle, since its shadow is drawn again only as it moves or turns.
  SetLight {
    handle: ProxyHandle<RenderPlacedLight>,
    light: LightDescription,
  },
  /// Removes a placed light.
  RemoveLight(ProxyHandle<RenderPlacedLight>),
  /// Poses a skinned object by its bone matrices of this frame and the last, three rows a bone.
  PoseObject {
    handle: ProxyHandle<RenderObject>,
    current: Vec<[Vec4; 3]>,
    previous: Vec<[Vec4; 3]>,
  },
}
