use xrf_math::Vector3d;

use crate::mesh::vmap::editable_vmap_entry::EditableVMapEntry;

/// One face corner of a mesh as an export reads it, before it takes what it needs from the vertex map entries: where it
/// stands, the normal it exports with, and the entries its vertex map reference names, in their stored order.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableMeshCorner<'a> {
  pub position: Vector3d,
  pub normal: Vector3d,
  pub entries: Vec<EditableVMapEntry<'a>>,
}
