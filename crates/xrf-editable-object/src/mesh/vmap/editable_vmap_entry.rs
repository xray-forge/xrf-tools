use crate::mesh::vmap::editable_vmap::EditableVMap;

/// One entry a face corner's vertex map reference names: the map, and the values it holds for the corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EditableVMapEntry<'a> {
  pub vmap: &'a EditableVMap,
  /// As many values as the map's dimension.
  pub values: &'a [f32],
}
