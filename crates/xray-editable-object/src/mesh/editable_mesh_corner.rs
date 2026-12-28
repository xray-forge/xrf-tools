use xrf_math::Vector3d;

use crate::mesh::vmap::editable_vmap_entry::EditableVMapEntry;

/// Face corner of a mesh as an export reads it: position, normal, and vertex map entries in stored order.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableMeshCorner<'a> {
  pub position: Vector3d,
  pub normal: Vector3d,
  pub entries: Vec<EditableVMapEntry<'a>>,
}
