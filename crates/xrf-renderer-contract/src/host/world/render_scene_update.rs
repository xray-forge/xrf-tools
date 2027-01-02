use xrf_math::glam::{Vec2, Vec4};
use xrf_renderer_core::ProxyHandle;

use crate::host::level::ai_map::render_level_ai_map::RenderLevelAiMap;
use crate::host::level::grass::render_scene_grass::RenderSceneGrass;
use crate::host::level::helpers::render_level_helpers::RenderLevelHelpers;
use crate::host::level::particles::render_scene_particles::RenderSceneParticles;
use crate::host::world::handle::render_model::RenderModel;
use crate::host::world::handle::render_object::RenderObject;
use crate::host::world::handle::render_placed_light::RenderPlacedLight;
use crate::host::world::handle::render_sector::RenderSector;
use crate::lighting::lamp::render_light::RenderLight;
use crate::model::object::static_model_place::StaticModelPlace;
use crate::model::object::static_object_lighting::StaticObjectLighting;
use crate::model::object::static_object_transform::StaticObjectTransform;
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
  /// Sets the grass, or removes it with `None`.
  SetGrass(Option<RenderSceneGrass>),
  /// Sets the particles, which the world goes on placing and stopping in the simulation it keeps.
  SetParticles(RenderSceneParticles),
  /// Sets the places that stay dry in the rain, as around a fire, in `x` and `z`; puddles keep clear of them.
  SetDrySpots(Vec<Vec2>),
  /// Sets the helpers of the level's objects.
  SetHelpers(RenderLevelHelpers),
  /// Sets the AI map of the debug views, or removes it with `None`.
  SetAiMap(Option<RenderLevelAiMap>),
  /// Places a light, or replaces the one at the handle. One that casts shadows keeps its largest range, its cone and its
  /// shadow's near plane at its handle, since its shadow is drawn again only as it moves or turns.
  SetLight {
    handle: ProxyHandle<RenderPlacedLight>,
    light: RenderLight,
  },
  /// Removes a light.
  RemoveLight(ProxyHandle<RenderPlacedLight>),
  /// Poses a skinned object by its bone matrices of this frame and the last, three rows a bone.
  PoseObject {
    handle: ProxyHandle<RenderObject>,
    current: Vec<[Vec4; 3]>,
    previous: Vec<[Vec4; 3]>,
  },
}
