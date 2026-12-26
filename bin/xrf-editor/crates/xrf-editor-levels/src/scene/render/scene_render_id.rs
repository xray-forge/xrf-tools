use crate::scene::{SceneObjectId, SceneSurfaceKind, SceneToolKind};

/// Number of low bits of a scene render id that hold the object's index in its tool; the bits above hold the tool's
/// position in the editor's order.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const SCENE_RENDER_INDEX_BITS: u32 = 24;

/// Bit of a scene render id, above the tool bits, that marks the model of an object's collision surfaces.
///
/// The renderer holds one model per spawn object, so each model needs an id.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const SCENE_RENDER_COLLISION_BIT: u32 = 1 << (u32::BITS - 1);

/// Bit of a scene render id, above the tool bits, that marks the model of an object's editor-only surfaces.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const SCENE_RENDER_EDITOR_BIT: u32 = 1 << (u32::BITS - 2);

/// Bits above the tool's position, each marking one of an object's additional models.
const SCENE_RENDER_PART_BITS: u32 = SCENE_RENDER_COLLISION_BIT | SCENE_RENDER_EDITOR_BIT;

/// Every tool in the editor's order, indexed by the tool bits of a scene render id.
///
/// Only the page reads it; the backend takes a tool's position from its variant.
#[cfg(feature = "typescript-bindings")]
#[xrf_ipc::constant]
pub(crate) const SCENE_RENDER_TOOLS: &[SceneToolKind] = &SceneToolKind::ALL;

/// Id of a scene object in the renderer, shared by its models, lighting, hiding, selection, helper and picks.
///
/// - The low [`SCENE_RENDER_INDEX_BITS`] hold the object's index in its tool.
/// - The six bits above hold the tool's position in `SceneToolKind::ALL`.
/// - The top two mark the models of its collision ([`SCENE_RENDER_COLLISION_BIT`]) and editor-only
///   ([`SCENE_RENDER_EDITOR_BIT`]) surfaces.
///
/// Ids sort by tool, then by index. An object past [`Self::MAX_INDEX`] is not drawn. The page reads and writes the same
/// layout in `scene-render-id.ts`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct SceneRenderId(pub u32);

impl SceneRenderId {
  /// Highest object index an id can hold.
  pub(crate) const MAX_INDEX: u32 = (1 << SCENE_RENDER_INDEX_BITS) - 1;

  /// Returns the id of `object`, or `None` for an index past [`Self::MAX_INDEX`].
  pub(crate) fn of(object: &SceneObjectId) -> Option<Self> {
    (object.index <= Self::MAX_INDEX)
      .then(|| Self((object.tool.get_ordinal() << SCENE_RENDER_INDEX_BITS) | object.index))
  }

  /// Returns the id of the model of this object's `kind` surfaces: this id with the kind's bit set.
  pub(crate) const fn get_part(self, kind: SceneSurfaceKind) -> Self {
    Self(self.0 | kind.get_render_bit())
  }

  /// Returns the scene object this id names, ignoring the model bits, or `None` when no tool has its tool position.
  ///
  /// Only tests call it, to prove it matches the page's `toSceneRenderObject`.
  #[cfg(test)]
  pub(crate) fn get_object(self) -> Option<SceneObjectId> {
    let id: u32 = self.0 & !SCENE_RENDER_PART_BITS;

    Some(SceneObjectId {
      tool: *SceneToolKind::ALL.get((id >> SCENE_RENDER_INDEX_BITS) as usize)?,
      index: id & Self::MAX_INDEX,
    })
  }
}

// Every tool's position must fit in the bits between the index and the model bits.
const SCENE_RENDER_TOOL_BITS: u32 = u32::BITS - SCENE_RENDER_PART_BITS.count_ones() - SCENE_RENDER_INDEX_BITS;
const _: () = assert!(SceneToolKind::ALL.len() <= 1 << SCENE_RENDER_TOOL_BITS);
const _: () = assert!(SCENE_RENDER_PART_BITS.leading_ones() == SCENE_RENDER_PART_BITS.count_ones());
