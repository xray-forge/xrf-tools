//! Shadow materials: whether each face of the ray model passes a light ray, blocks it, or dims it by its texture's
//! alpha.

pub(crate) mod shadow_casting;
pub(crate) mod shadow_casting_counts;
pub(crate) mod shadow_face;
pub(crate) mod shadow_materials;
pub(crate) mod shadow_materials_request;
pub(crate) mod shadow_texture;
