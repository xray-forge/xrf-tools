use crate::host::object::world_object_model::WorldObjectModel;

/// Requested visual: its name, pose, and flat colour for drawing without textures, numbered in request order.
#[derive(Clone, Debug)]
pub(crate) struct AskedVisual {
  pub name: WorldObjectModel,
  pub color: u16,
}
