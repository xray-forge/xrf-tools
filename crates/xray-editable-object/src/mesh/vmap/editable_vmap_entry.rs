use crate::mesh::vmap::editable_vmap::EditableVMap;

/// Vertex map entry a face corner names: the map and the entry's values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EditableVMapEntry<'a> {
  pub vmap: &'a EditableVMap,
  /// Values of the entry, as many as the map's dimension.
  pub values: &'a [f32],
}
