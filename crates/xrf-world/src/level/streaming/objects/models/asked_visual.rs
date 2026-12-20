use crate::host::object::world_object_model::WorldObjectModel;

/// Requested visual: name, pose, and its untextured flat colour, numbered in request order.
#[derive(Clone, Debug)]
pub(crate) struct AskedVisual {
  pub name: WorldObjectModel,
  pub color: u16,
}
