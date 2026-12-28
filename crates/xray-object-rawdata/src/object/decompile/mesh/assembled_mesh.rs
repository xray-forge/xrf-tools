use xray_editable_object::{EditableMesh, EditableSurface};

/// Decompiled mesh with the surfaces of its faces.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AssembledMesh {
  pub(crate) mesh: EditableMesh,
  pub(crate) surfaces: Vec<EditableSurface>,
}
