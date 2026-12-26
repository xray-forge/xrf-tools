//! Level Editor scenes as documents, each piece a session part with its own query.
//!
//! - `document` reads a `.level` and its tools' part files, and `description` is their summary for the page.
//! - `objects` and `binary` hold the tools' typed objects and counts, and `finding` what the editor would skip or
//!   refuse.
//! - `draw`, `spawn` and `helpers` place the scene objects, the spawn points' models and the helpers of the rest.
//! - `render` draws the scene in the native renderer.

mod binary;
mod description;
mod document;
mod draw;
mod finding;
mod helpers;
mod objects;
mod render;
mod spawn;

pub(crate) use binary::{SceneBinaryToolDescription, SceneBinaryToolsDescription, SceneBinaryToolsPart};
pub(crate) use description::{
  SceneBuildParamsDescription, SceneCameraDescription, ScenePartFileDescription, SceneToolDescription, SceneToolFormat,
  SelectedSceneDescription,
};
pub use document::SelectedScenes;
pub(crate) use document::{OpenedScene, SceneGameData, SceneOpenRequest, SceneSource, SceneToolKind, SelectedScene};
pub(crate) use draw::{
  SceneDraw, SceneDrawDescription, SceneDrawFinding, SceneDrawFindingKind, SceneDrawPart, SceneDrawnObject,
  SceneDrawnObjects, SceneDrawnObjectsPart,
};
pub(crate) use finding::{SceneFinding, SceneFindingKind};
pub(crate) use helpers::{
  SCENE_HELPER_TOOLS, SceneHelpedObject, SceneHelperLook, SceneHelperToolCount, SceneHelperToolEntry, SceneHelpers,
  SceneHelpersDescription, SceneHelpersPart,
};
pub(crate) use objects::{
  SceneLightType, SceneObjectDescription, SceneObjectId, SceneObjectOutline, SceneObjectProperties,
  SceneObjectToolDescription, SceneObjectToolOutline, SceneObjectTransform, SceneObjectsDescription,
  SceneObjectsOutline, SceneObjectsPart, SceneSectorItem, SceneShape, SceneShapeElement, SceneShapeUsage,
  SceneSpawnField, SceneSpawnKind, SceneToolObject, SceneWayLink, SceneWayPoint, SceneWayType,
};
pub use render::ShownScenes;
pub(crate) use render::{
  SceneObjectCompiler, SceneObjectModels, SceneObjectParts, SceneObjectSphere, SceneOccluderLook, SceneRenderId,
  SceneRenderParts, SceneRenderSource, SceneRenderSpace, SceneRenderSubscriber, SceneSurfaceKind, SceneSurfaceKinds,
};
pub(crate) use spawn::{
  SceneSpawnModel, SceneSpawnModelDescription, SceneSpawnModels, SceneSpawnModelsPart, SceneSpawnVisualsPart,
};
